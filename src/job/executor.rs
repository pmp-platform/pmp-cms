use std::collections::HashMap;
use std::fmt;
use std::sync::Arc;
use std::time::Duration;

use tokio::time::sleep;
use tracing::{debug, error, info, warn};

use super::handler::{
    BackupHandler, ContentSchedulerHandler, RestoreHandler, ViewSchedulerHandler,
};
use super::queue::JobQueue;
use super::traits::JobHandler;
use crate::domain::JobType;
use crate::storage::StorageResolver;

/// Options for the job executor
pub struct ExecutorOptions {
    /// Number of jobs to process per batch
    pub batch_size: usize,
    /// Poll interval in seconds (for daemon mode)
    pub poll_interval: u64,
    /// Only process specific job types
    pub job_types: Option<Vec<JobType>>,
    /// Only process jobs for this tenant (by external_id)
    pub tenant_external_id: Option<String>,
}

impl Default for ExecutorOptions {
    fn default() -> Self {
        Self {
            batch_size: 10,
            poll_interval: 5,
            job_types: None,
            tenant_external_id: None,
        }
    }
}

/// Statistics from a job executor run
#[derive(Default)]
pub struct ExecutorStats {
    pub jobs_processed: usize,
    pub jobs_completed: usize,
    pub jobs_failed: usize,
    pub jobs_skipped: usize,
}

impl fmt::Display for ExecutorStats {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Job Executor Statistics:")?;
        writeln!(f, "  Jobs processed: {}", self.jobs_processed)?;
        writeln!(f, "  Jobs completed: {}", self.jobs_completed)?;
        writeln!(f, "  Jobs failed: {}", self.jobs_failed)?;
        writeln!(f, "  Jobs skipped: {}", self.jobs_skipped)?;
        Ok(())
    }
}

/// Job executor that processes jobs from the queue
pub struct JobExecutor<'a> {
    queue: JobQueue<'a>,
    handlers: HashMap<String, Arc<dyn JobHandler>>,
    options: ExecutorOptions,
    storage: &'a StorageResolver,
}

impl<'a> JobExecutor<'a> {
    pub fn new(storage: &'a StorageResolver, options: ExecutorOptions) -> Self {
        let queue = JobQueue::new(storage);
        let mut executor = Self {
            queue,
            handlers: HashMap::new(),
            options,
            storage,
        };

        // Register default handlers
        executor.register_default_handlers();

        executor
    }

    /// Register the default job handlers
    fn register_default_handlers(&mut self) {
        let registry = self.storage.registry().clone();

        // Backup handler
        let backup_handler = BackupHandler::new(StorageResolver::new(registry.clone()));
        self.register_handler(Arc::new(backup_handler));

        // Restore handler
        let restore_handler = RestoreHandler::new(StorageResolver::new(registry.clone()));
        self.register_handler(Arc::new(restore_handler));

        // Content scheduler handler
        let scheduler_handler = ContentSchedulerHandler::new(StorageResolver::new(registry.clone()));
        self.register_handler(Arc::new(scheduler_handler));

        // View scheduler handler
        let view_scheduler_handler = ViewSchedulerHandler::new(StorageResolver::new(registry));
        self.register_handler(Arc::new(view_scheduler_handler));
    }

    /// Register a custom job handler
    pub fn register_handler(&mut self, handler: Arc<dyn JobHandler>) {
        let job_type = handler.job_type().to_string();
        self.handlers.insert(job_type, handler);
    }

    /// Run once - process a batch of pending jobs and exit
    pub async fn run_once(&self) -> Result<ExecutorStats, String> {
        let mut stats = ExecutorStats::default();

        info!("Starting job executor (single run)");

        // Get the job types filter
        let job_types = self.options.job_types.as_ref().map(|v| v.as_slice());

        // Dequeue a batch of jobs
        let jobs = self.queue.dequeue_batch(self.options.batch_size, job_types).await?;

        if jobs.is_empty() {
            info!("No pending jobs found");
            return Ok(stats);
        }

        info!("Found {} pending job(s)", jobs.len());

        for job in jobs {
            stats.jobs_processed += 1;

            // Filter by tenant if specified
            if let Some(ref tenant_ext_id) = self.options.tenant_external_id {
                let tenant_match = self.check_tenant_match(job.tenant_id, tenant_ext_id).await;

                if !tenant_match {
                    debug!("Skipping job {} - tenant mismatch", job.id);
                    stats.jobs_skipped += 1;
                    continue;
                }
            }

            // Find the handler for this job type
            let job_type_key = job.job_type.to_string();
            let handler = match self.handlers.get(&job_type_key) {
                Some(h) => h,
                None => {
                    warn!("No handler registered for job type: {}", job_type_key);
                    stats.jobs_skipped += 1;
                    continue;
                }
            };

            // Mark job as started
            match self.queue.mark_started(job.id).await {
                Ok(_) => {}
                Err(e) => {
                    error!("Failed to mark job {} as started: {}", job.id, e);
                    stats.jobs_failed += 1;
                    continue;
                }
            }

            // Execute the job
            info!("Executing job {} (type: {})", job.id, job.job_type);

            match handler.execute(&job).await {
                Ok(result) => {
                    if let Err(e) = self.queue.mark_completed(job.id, result).await {
                        error!("Failed to mark job {} as completed: {}", job.id, e);
                    }

                    stats.jobs_completed += 1;
                    info!("Job {} completed successfully", job.id);
                }
                Err(e) => {
                    error!("Job {} failed: {}", job.id, e);

                    if let Err(mark_err) = self.queue.mark_failed(job.id, &e).await {
                        error!("Failed to mark job {} as failed: {}", job.id, mark_err);
                    }

                    stats.jobs_failed += 1;
                }
            }
        }

        info!("{}", stats);

        Ok(stats)
    }

    /// Run as a daemon - continuously poll for and process jobs
    pub async fn run(&self) -> Result<(), String> {
        info!(
            "Starting job executor daemon (poll interval: {}s)",
            self.options.poll_interval
        );

        loop {
            match self.run_once().await {
                Ok(_) => {}
                Err(e) => {
                    error!("Error in job executor: {}", e);
                }
            }

            // Wait before next poll
            sleep(Duration::from_secs(self.options.poll_interval)).await;
        }
    }

    /// Check if a job's tenant matches the filter
    async fn check_tenant_match(&self, tenant_id: uuid::Uuid, external_id: &str) -> bool {
        use crate::domain::Tenant;
        use crate::storage::{QueryParams, StorageExt};

        let storage = match self.storage.default_storage() {
            Ok(s) => s,
            Err(_) => return false,
        };

        let params = QueryParams::default();
        let tenants: Vec<Tenant> = match storage.list_typed("tenants", &params).await {
            Ok(t) => t,
            Err(_) => return false,
        };

        tenants
            .into_iter()
            .find(|t| t.id == tenant_id)
            .map(|t| t.external_id == external_id)
            .unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_executor_options_default() {
        let options = ExecutorOptions::default();
        assert_eq!(options.batch_size, 10);
        assert_eq!(options.poll_interval, 5);
        assert!(options.job_types.is_none());
        assert!(options.tenant_external_id.is_none());
    }

    #[test]
    fn test_executor_stats_display() {
        let stats = ExecutorStats {
            jobs_processed: 10,
            jobs_completed: 8,
            jobs_failed: 1,
            jobs_skipped: 1,
        };

        let display = format!("{}", stats);
        assert!(display.contains("Jobs processed: 10"));
        assert!(display.contains("Jobs completed: 8"));
        assert!(display.contains("Jobs failed: 1"));
        assert!(display.contains("Jobs skipped: 1"));
    }
}
