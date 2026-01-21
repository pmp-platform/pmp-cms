use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

/// Job types for background processing
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum JobType {
    Backup,
    Restore,
    ContentScheduler,
    ViewScheduler,
    Custom(String),
}

impl std::fmt::Display for JobType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            JobType::Backup => write!(f, "backup"),
            JobType::Restore => write!(f, "restore"),
            JobType::ContentScheduler => write!(f, "content_scheduler"),
            JobType::ViewScheduler => write!(f, "view_scheduler"),
            JobType::Custom(name) => write!(f, "custom:{}", name),
        }
    }
}

impl std::str::FromStr for JobType {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "backup" => Ok(JobType::Backup),
            "restore" => Ok(JobType::Restore),
            "content_scheduler" => Ok(JobType::ContentScheduler),
            "view_scheduler" => Ok(JobType::ViewScheduler),
            other if other.starts_with("custom:") => {
                Ok(JobType::Custom(other.trim_start_matches("custom:").to_string()))
            }
            other => Ok(JobType::Custom(other.to_string())),
        }
    }
}

/// Job execution status
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum JobStatus {
    Pending,
    Running,
    Completed,
    Failed,
    Cancelled,
}

impl std::fmt::Display for JobStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            JobStatus::Pending => write!(f, "pending"),
            JobStatus::Running => write!(f, "running"),
            JobStatus::Completed => write!(f, "completed"),
            JobStatus::Failed => write!(f, "failed"),
            JobStatus::Cancelled => write!(f, "cancelled"),
        }
    }
}

impl std::str::FromStr for JobStatus {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "pending" => Ok(JobStatus::Pending),
            "running" => Ok(JobStatus::Running),
            "completed" => Ok(JobStatus::Completed),
            "failed" => Ok(JobStatus::Failed),
            "cancelled" => Ok(JobStatus::Cancelled),
            other => Err(format!("Unknown job status: {}", other)),
        }
    }
}

/// A background job for async processing
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Job {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub external_id: String,
    pub job_type: JobType,
    pub status: JobStatus,
    pub payload: Value,
    pub result: Option<Value>,
    pub error: Option<String>,
    pub priority: i32,
    pub retries: u32,
    pub max_retries: u32,
    pub created_at: DateTime<Utc>,
    pub started_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
    pub scheduled_at: Option<DateTime<Utc>>,
    pub created_by: Option<Uuid>,
}

impl Job {
    pub fn collection_name() -> &'static str {
        "jobs"
    }

    /// Create a new job
    pub fn new(tenant_id: Uuid, external_id: impl Into<String>, job_type: JobType) -> Self {
        Self {
            id: Uuid::new_v4(),
            tenant_id,
            external_id: external_id.into(),
            job_type,
            status: JobStatus::Pending,
            payload: Value::Object(serde_json::Map::new()),
            result: None,
            error: None,
            priority: 0,
            retries: 0,
            max_retries: 3,
            created_at: Utc::now(),
            started_at: None,
            completed_at: None,
            scheduled_at: None,
            created_by: None,
        }
    }

    /// Set job payload
    pub fn with_payload(mut self, payload: Value) -> Self {
        self.payload = payload;
        self
    }

    /// Set job priority (higher = more important)
    pub fn with_priority(mut self, priority: i32) -> Self {
        self.priority = priority;
        self
    }

    /// Set max retries
    pub fn with_max_retries(mut self, max_retries: u32) -> Self {
        self.max_retries = max_retries;
        self
    }

    /// Set scheduled execution time
    pub fn with_scheduled_at(mut self, scheduled_at: DateTime<Utc>) -> Self {
        self.scheduled_at = Some(scheduled_at);
        self
    }

    /// Set creator user ID
    pub fn with_created_by(mut self, user_id: Uuid) -> Self {
        self.created_by = Some(user_id);
        self
    }

    /// Check if job is ready to run (not scheduled for future)
    pub fn is_ready(&self) -> bool {
        match self.scheduled_at {
            Some(scheduled) => scheduled <= Utc::now(),
            None => true,
        }
    }

    /// Check if job can be retried
    pub fn can_retry(&self) -> bool {
        self.retries < self.max_retries
    }

    /// Mark job as started
    pub fn mark_started(&mut self) {
        self.status = JobStatus::Running;
        self.started_at = Some(Utc::now());
    }

    /// Mark job as completed with result
    pub fn mark_completed(&mut self, result: Value) {
        self.status = JobStatus::Completed;
        self.result = Some(result);
        self.completed_at = Some(Utc::now());
    }

    /// Mark job as failed with error
    pub fn mark_failed(&mut self, error: impl Into<String>) {
        self.status = JobStatus::Failed;
        self.error = Some(error.into());
        self.completed_at = Some(Utc::now());
        self.retries += 1;
    }

    /// Mark job as cancelled
    pub fn mark_cancelled(&mut self) {
        self.status = JobStatus::Cancelled;
        self.completed_at = Some(Utc::now());
    }

    /// Reset job for retry
    pub fn reset_for_retry(&mut self) {
        self.status = JobStatus::Pending;
        self.started_at = None;
        self.completed_at = None;
        self.error = None;
    }
}

/// Parameters for querying jobs
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct JobQuery {
    pub tenant_id: Option<Uuid>,
    pub job_type: Option<JobType>,
    pub status: Option<JobStatus>,
    pub created_by: Option<Uuid>,
    pub from_date: Option<DateTime<Utc>>,
    pub to_date: Option<DateTime<Utc>>,
    pub limit: Option<usize>,
    pub offset: Option<usize>,
}

impl JobQuery {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn for_tenant(tenant_id: Uuid) -> Self {
        Self {
            tenant_id: Some(tenant_id),
            ..Default::default()
        }
    }

    pub fn with_job_type(mut self, job_type: JobType) -> Self {
        self.job_type = Some(job_type);
        self
    }

    pub fn with_status(mut self, status: JobStatus) -> Self {
        self.status = Some(status);
        self
    }

    pub fn with_created_by(mut self, user_id: Uuid) -> Self {
        self.created_by = Some(user_id);
        self
    }

    pub fn with_date_range(mut self, from: DateTime<Utc>, to: DateTime<Utc>) -> Self {
        self.from_date = Some(from);
        self.to_date = Some(to);
        self
    }

    pub fn with_pagination(mut self, limit: usize, offset: usize) -> Self {
        self.limit = Some(limit);
        self.offset = Some(offset);
        self
    }
}

/// Job statistics for a tenant
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobStats {
    pub total: usize,
    pub pending: usize,
    pub running: usize,
    pub completed: usize,
    pub failed: usize,
    pub cancelled: usize,
}

impl Default for JobStats {
    fn default() -> Self {
        Self {
            total: 0,
            pending: 0,
            running: 0,
            completed: 0,
            failed: 0,
            cancelled: 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_job_new() {
        let tenant_id = Uuid::new_v4();
        let job = Job::new(tenant_id, "test-job", JobType::Backup);

        assert_eq!(job.tenant_id, tenant_id);
        assert_eq!(job.external_id, "test-job");
        assert_eq!(job.job_type, JobType::Backup);
        assert_eq!(job.status, JobStatus::Pending);
        assert_eq!(job.priority, 0);
        assert_eq!(job.retries, 0);
        assert_eq!(job.max_retries, 3);
    }

    #[test]
    fn test_job_with_payload() {
        let tenant_id = Uuid::new_v4();
        let payload = serde_json::json!({"format": "zip"});
        let job = Job::new(tenant_id, "backup-job", JobType::Backup).with_payload(payload.clone());

        assert_eq!(job.payload, payload);
    }

    #[test]
    fn test_job_with_priority() {
        let tenant_id = Uuid::new_v4();
        let job = Job::new(tenant_id, "urgent-job", JobType::Backup).with_priority(10);

        assert_eq!(job.priority, 10);
    }

    #[test]
    fn test_job_lifecycle() {
        let tenant_id = Uuid::new_v4();
        let mut job = Job::new(tenant_id, "test-job", JobType::Backup);

        assert_eq!(job.status, JobStatus::Pending);
        assert!(job.is_ready());

        job.mark_started();
        assert_eq!(job.status, JobStatus::Running);
        assert!(job.started_at.is_some());

        let result = serde_json::json!({"success": true});
        job.mark_completed(result.clone());
        assert_eq!(job.status, JobStatus::Completed);
        assert_eq!(job.result, Some(result));
        assert!(job.completed_at.is_some());
    }

    #[test]
    fn test_job_failure_and_retry() {
        let tenant_id = Uuid::new_v4();
        let mut job = Job::new(tenant_id, "test-job", JobType::Backup).with_max_retries(3);

        job.mark_started();
        job.mark_failed("Connection error");

        assert_eq!(job.status, JobStatus::Failed);
        assert_eq!(job.error, Some("Connection error".to_string()));
        assert_eq!(job.retries, 1);
        assert!(job.can_retry());

        job.reset_for_retry();
        assert_eq!(job.status, JobStatus::Pending);
        assert!(job.started_at.is_none());
    }

    #[test]
    fn test_job_max_retries() {
        let tenant_id = Uuid::new_v4();
        let mut job = Job::new(tenant_id, "test-job", JobType::Backup).with_max_retries(2);

        job.mark_failed("Error 1");
        assert!(job.can_retry());

        job.reset_for_retry();
        job.mark_failed("Error 2");
        assert!(!job.can_retry());
    }

    #[test]
    fn test_job_scheduled() {
        let tenant_id = Uuid::new_v4();
        let future = Utc::now() + chrono::Duration::hours(1);
        let job = Job::new(tenant_id, "scheduled-job", JobType::Backup).with_scheduled_at(future);

        assert!(!job.is_ready());
    }

    #[test]
    fn test_job_type_display() {
        assert_eq!(JobType::Backup.to_string(), "backup");
        assert_eq!(JobType::Restore.to_string(), "restore");
        assert_eq!(JobType::ContentScheduler.to_string(), "content_scheduler");
        assert_eq!(JobType::ViewScheduler.to_string(), "view_scheduler");
        assert_eq!(JobType::Custom("my_job".to_string()).to_string(), "custom:my_job");
    }

    #[test]
    fn test_job_type_from_str() {
        assert_eq!("backup".parse::<JobType>().unwrap(), JobType::Backup);
        assert_eq!("restore".parse::<JobType>().unwrap(), JobType::Restore);
        assert_eq!("content_scheduler".parse::<JobType>().unwrap(), JobType::ContentScheduler);
        assert_eq!("view_scheduler".parse::<JobType>().unwrap(), JobType::ViewScheduler);
        assert_eq!("custom:my_job".parse::<JobType>().unwrap(), JobType::Custom("my_job".to_string()));
        assert_eq!("unknown_type".parse::<JobType>().unwrap(), JobType::Custom("unknown_type".to_string()));
    }

    #[test]
    fn test_job_status_display() {
        assert_eq!(JobStatus::Pending.to_string(), "pending");
        assert_eq!(JobStatus::Running.to_string(), "running");
        assert_eq!(JobStatus::Completed.to_string(), "completed");
        assert_eq!(JobStatus::Failed.to_string(), "failed");
        assert_eq!(JobStatus::Cancelled.to_string(), "cancelled");
    }

    #[test]
    fn test_job_status_from_str() {
        assert_eq!("pending".parse::<JobStatus>().unwrap(), JobStatus::Pending);
        assert_eq!("running".parse::<JobStatus>().unwrap(), JobStatus::Running);
        assert_eq!("completed".parse::<JobStatus>().unwrap(), JobStatus::Completed);
        assert_eq!("failed".parse::<JobStatus>().unwrap(), JobStatus::Failed);
        assert_eq!("cancelled".parse::<JobStatus>().unwrap(), JobStatus::Cancelled);
        assert!("invalid".parse::<JobStatus>().is_err());
    }

    #[test]
    fn test_job_query_builder() {
        let tenant_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();

        let query = JobQuery::for_tenant(tenant_id)
            .with_job_type(JobType::Backup)
            .with_status(JobStatus::Pending)
            .with_created_by(user_id)
            .with_pagination(10, 0);

        assert_eq!(query.tenant_id, Some(tenant_id));
        assert_eq!(query.job_type, Some(JobType::Backup));
        assert_eq!(query.status, Some(JobStatus::Pending));
        assert_eq!(query.created_by, Some(user_id));
        assert_eq!(query.limit, Some(10));
        assert_eq!(query.offset, Some(0));
    }
}
