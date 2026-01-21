use serde_json::Value;
use tracing::{debug, warn};
use uuid::Uuid;

use crate::domain::{Job, JobQuery, JobStats, JobStatus, JobType};
use crate::storage::{QueryParams, Storage, StorageExt, StorageResolver};

/// Service for managing the job queue
pub struct JobQueue<'a> {
    storage: &'a StorageResolver,
}

impl<'a> JobQueue<'a> {
    pub fn new(storage: &'a StorageResolver) -> Self {
        Self { storage }
    }

    /// Get the storage backend
    fn storage(&self) -> Result<std::sync::Arc<dyn Storage>, String> {
        self.storage
            .default_storage()
            .map_err(|e| format!("Failed to get storage: {}", e))
    }

    /// Add a new job to the queue
    pub async fn enqueue(&self, job: Job) -> Result<Job, String> {
        let storage = self.storage()?;

        storage
            .create_typed(Job::collection_name(), job.id, &job)
            .await
            .map_err(|e| format!("Failed to enqueue job: {}", e))?;

        debug!("Enqueued job {} of type {}", job.id, job.job_type);
        Ok(job)
    }

    /// Get the next pending job ready for execution (by priority, then created_at)
    pub async fn dequeue(&self, job_types: Option<&[JobType]>) -> Result<Option<Job>, String> {
        let storage = self.storage()?;
        let params = QueryParams::default();

        let all_jobs: Vec<Job> = storage
            .list_typed(Job::collection_name(), &params)
            .await
            .map_err(|e| format!("Failed to list jobs: {}", e))?;

        // Filter for pending jobs that are ready to run
        let mut pending: Vec<Job> = all_jobs
            .into_iter()
            .filter(|j| j.status == JobStatus::Pending && j.is_ready())
            .filter(|j| filter_by_job_types(j, job_types))
            .collect();

        // Sort by priority (desc), then created_at (asc)
        pending.sort_by(|a, b| {
            b.priority
                .cmp(&a.priority)
                .then_with(|| a.created_at.cmp(&b.created_at))
        });

        Ok(pending.into_iter().next())
    }

    /// Get a batch of pending jobs ready for execution
    pub async fn dequeue_batch(
        &self,
        batch_size: usize,
        job_types: Option<&[JobType]>,
    ) -> Result<Vec<Job>, String> {
        let storage = self.storage()?;
        let params = QueryParams::default();

        let all_jobs: Vec<Job> = storage
            .list_typed(Job::collection_name(), &params)
            .await
            .map_err(|e| format!("Failed to list jobs: {}", e))?;

        // Filter for pending jobs that are ready to run
        let mut pending: Vec<Job> = all_jobs
            .into_iter()
            .filter(|j| j.status == JobStatus::Pending && j.is_ready())
            .filter(|j| filter_by_job_types(j, job_types))
            .collect();

        // Sort by priority (desc), then created_at (asc)
        pending.sort_by(|a, b| {
            b.priority
                .cmp(&a.priority)
                .then_with(|| a.created_at.cmp(&b.created_at))
        });

        Ok(pending.into_iter().take(batch_size).collect())
    }

    /// Mark a job as started
    pub async fn mark_started(&self, job_id: Uuid) -> Result<Job, String> {
        let storage = self.storage()?;

        let job_value = storage
            .read(Job::collection_name(), job_id)
            .await
            .map_err(|e| format!("Failed to read job: {}", e))?
            .ok_or_else(|| format!("Job {} not found", job_id))?;

        let mut job: Job = serde_json::from_value(job_value)
            .map_err(|e| format!("Failed to parse job: {}", e))?;

        job.mark_started();

        storage
            .update_typed(Job::collection_name(), job_id, &job)
            .await
            .map_err(|e| format!("Failed to update job: {}", e))?;

        debug!("Marked job {} as started", job_id);
        Ok(job)
    }

    /// Mark a job as completed with result
    pub async fn mark_completed(&self, job_id: Uuid, result: Value) -> Result<Job, String> {
        let storage = self.storage()?;

        let job_value = storage
            .read(Job::collection_name(), job_id)
            .await
            .map_err(|e| format!("Failed to read job: {}", e))?
            .ok_or_else(|| format!("Job {} not found", job_id))?;

        let mut job: Job = serde_json::from_value(job_value)
            .map_err(|e| format!("Failed to parse job: {}", e))?;

        job.mark_completed(result);

        storage
            .update_typed(Job::collection_name(), job_id, &job)
            .await
            .map_err(|e| format!("Failed to update job: {}", e))?;

        debug!("Marked job {} as completed", job_id);
        Ok(job)
    }

    /// Mark a job as failed with error
    pub async fn mark_failed(&self, job_id: Uuid, error: impl Into<String>) -> Result<Job, String> {
        let storage = self.storage()?;
        let error_msg = error.into();

        let job_value = storage
            .read(Job::collection_name(), job_id)
            .await
            .map_err(|e| format!("Failed to read job: {}", e))?
            .ok_or_else(|| format!("Job {} not found", job_id))?;

        let mut job: Job = serde_json::from_value(job_value)
            .map_err(|e| format!("Failed to parse job: {}", e))?;

        job.mark_failed(&error_msg);

        storage
            .update_typed(Job::collection_name(), job_id, &job)
            .await
            .map_err(|e| format!("Failed to update job: {}", e))?;

        warn!("Marked job {} as failed: {}", job_id, error_msg);
        Ok(job)
    }

    /// Cancel a pending job
    pub async fn cancel(&self, job_id: Uuid) -> Result<Job, String> {
        let storage = self.storage()?;

        let job_value = storage
            .read(Job::collection_name(), job_id)
            .await
            .map_err(|e| format!("Failed to read job: {}", e))?
            .ok_or_else(|| format!("Job {} not found", job_id))?;

        let mut job: Job = serde_json::from_value(job_value)
            .map_err(|e| format!("Failed to parse job: {}", e))?;

        if job.status != JobStatus::Pending {
            return Err(format!(
                "Cannot cancel job with status: {}",
                job.status
            ));
        }

        job.mark_cancelled();

        storage
            .update_typed(Job::collection_name(), job_id, &job)
            .await
            .map_err(|e| format!("Failed to update job: {}", e))?;

        debug!("Cancelled job {}", job_id);
        Ok(job)
    }

    /// Retry a failed job
    pub async fn retry(&self, job_id: Uuid) -> Result<Job, String> {
        let storage = self.storage()?;

        let job_value = storage
            .read(Job::collection_name(), job_id)
            .await
            .map_err(|e| format!("Failed to read job: {}", e))?
            .ok_or_else(|| format!("Job {} not found", job_id))?;

        let mut job: Job = serde_json::from_value(job_value)
            .map_err(|e| format!("Failed to parse job: {}", e))?;

        if job.status != JobStatus::Failed {
            return Err(format!(
                "Cannot retry job with status: {}",
                job.status
            ));
        }

        if !job.can_retry() {
            return Err("Job has exceeded max retries".to_string());
        }

        job.reset_for_retry();

        storage
            .update_typed(Job::collection_name(), job_id, &job)
            .await
            .map_err(|e| format!("Failed to update job: {}", e))?;

        debug!("Reset job {} for retry", job_id);
        Ok(job)
    }

    /// Get a job by ID
    pub async fn get(&self, job_id: Uuid) -> Result<Option<Job>, String> {
        let storage = self.storage()?;

        let job_value = storage
            .read(Job::collection_name(), job_id)
            .await
            .map_err(|e| format!("Failed to read job: {}", e))?;

        match job_value {
            Some(v) => {
                let job: Job = serde_json::from_value(v)
                    .map_err(|e| format!("Failed to parse job: {}", e))?;
                Ok(Some(job))
            }
            None => Ok(None),
        }
    }

    /// List jobs with filtering
    pub async fn list(&self, query: &JobQuery) -> Result<Vec<Job>, String> {
        let storage = self.storage()?;
        let params = QueryParams::default();

        let all_jobs: Vec<Job> = storage
            .list_typed(Job::collection_name(), &params)
            .await
            .map_err(|e| format!("Failed to list jobs: {}", e))?;

        let filtered = filter_jobs(all_jobs, query);
        Ok(filtered)
    }

    /// Get job statistics for a tenant
    pub async fn stats(&self, tenant_id: Uuid) -> Result<JobStats, String> {
        let storage = self.storage()?;
        let params = QueryParams::default();

        let all_jobs: Vec<Job> = storage
            .list_typed(Job::collection_name(), &params)
            .await
            .map_err(|e| format!("Failed to list jobs: {}", e))?;

        let tenant_jobs: Vec<Job> = all_jobs
            .into_iter()
            .filter(|j| j.tenant_id == tenant_id)
            .collect();

        let stats = JobStats {
            total: tenant_jobs.len(),
            pending: count_by_status(&tenant_jobs, JobStatus::Pending),
            running: count_by_status(&tenant_jobs, JobStatus::Running),
            completed: count_by_status(&tenant_jobs, JobStatus::Completed),
            failed: count_by_status(&tenant_jobs, JobStatus::Failed),
            cancelled: count_by_status(&tenant_jobs, JobStatus::Cancelled),
        };

        Ok(stats)
    }
}

/// Filter jobs by job types
fn filter_by_job_types(job: &Job, job_types: Option<&[JobType]>) -> bool {
    match job_types {
        Some(types) => types.contains(&job.job_type),
        None => true,
    }
}

/// Filter jobs based on query parameters
fn filter_jobs(jobs: Vec<Job>, query: &JobQuery) -> Vec<Job> {
    let mut filtered: Vec<Job> = jobs
        .into_iter()
        .filter(|j| {
            if let Some(tenant_id) = query.tenant_id {
                if j.tenant_id != tenant_id {
                    return false;
                }
            }

            if let Some(ref job_type) = query.job_type {
                if &j.job_type != job_type {
                    return false;
                }
            }

            if let Some(ref status) = query.status {
                if &j.status != status {
                    return false;
                }
            }

            if let Some(created_by) = query.created_by {
                if j.created_by != Some(created_by) {
                    return false;
                }
            }

            if let Some(from_date) = query.from_date {
                if j.created_at < from_date {
                    return false;
                }
            }

            if let Some(to_date) = query.to_date {
                if j.created_at > to_date {
                    return false;
                }
            }

            true
        })
        .collect();

    // Sort by created_at desc by default
    filtered.sort_by(|a, b| b.created_at.cmp(&a.created_at));

    // Apply pagination
    let offset = query.offset.unwrap_or(0);
    let limit = query.limit.unwrap_or(100);

    filtered.into_iter().skip(offset).take(limit).collect()
}

/// Count jobs by status
fn count_by_status(jobs: &[Job], status: JobStatus) -> usize {
    jobs.iter().filter(|j| j.status == status).count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_filter_by_job_types() {
        let tenant_id = Uuid::new_v4();
        let job = Job::new(tenant_id, "test", JobType::Backup);

        // No filter - should match
        assert!(filter_by_job_types(&job, None));

        // Matching filter
        assert!(filter_by_job_types(&job, Some(&[JobType::Backup])));

        // Non-matching filter
        assert!(!filter_by_job_types(&job, Some(&[JobType::Restore])));

        // Multiple types
        assert!(filter_by_job_types(
            &job,
            Some(&[JobType::Restore, JobType::Backup])
        ));
    }

    #[test]
    fn test_filter_jobs() {
        let tenant_id = Uuid::new_v4();
        let other_tenant = Uuid::new_v4();

        let jobs = vec![
            Job::new(tenant_id, "job1", JobType::Backup),
            Job::new(tenant_id, "job2", JobType::Restore),
            Job::new(other_tenant, "job3", JobType::Backup),
        ];

        // Filter by tenant
        let query = JobQuery::for_tenant(tenant_id);
        let filtered = filter_jobs(jobs.clone(), &query);
        assert_eq!(filtered.len(), 2);

        // Filter by job type
        let query = JobQuery::new().with_job_type(JobType::Backup);
        let filtered = filter_jobs(jobs.clone(), &query);
        assert_eq!(filtered.len(), 2);

        // Filter by tenant and job type
        let query = JobQuery::for_tenant(tenant_id).with_job_type(JobType::Backup);
        let filtered = filter_jobs(jobs.clone(), &query);
        assert_eq!(filtered.len(), 1);
    }

    #[test]
    fn test_count_by_status() {
        let tenant_id = Uuid::new_v4();
        let mut job1 = Job::new(tenant_id, "job1", JobType::Backup);
        let mut job2 = Job::new(tenant_id, "job2", JobType::Backup);
        let job3 = Job::new(tenant_id, "job3", JobType::Backup);

        job1.status = JobStatus::Completed;
        job2.status = JobStatus::Completed;

        let jobs = vec![job1, job2, job3];

        assert_eq!(count_by_status(&jobs, JobStatus::Completed), 2);
        assert_eq!(count_by_status(&jobs, JobStatus::Pending), 1);
        assert_eq!(count_by_status(&jobs, JobStatus::Failed), 0);
    }
}
