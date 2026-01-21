use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use crate::domain::{Job, JobStats, JobStatus, JobType};

/// Request to create a new job
#[derive(Debug, Deserialize)]
pub struct CreateJobRequest {
    /// External identifier (optional, auto-generated if not provided)
    pub external_id: Option<String>,
    /// Type of job: backup, restore, content_scheduler, view_scheduler, or custom:<name>
    pub job_type: String,
    /// Job payload (type-specific data)
    #[serde(default)]
    pub payload: Value,
    /// Priority (higher = more important, default: 0)
    #[serde(default)]
    pub priority: i32,
    /// Max retries (default: 3)
    pub max_retries: Option<u32>,
    /// Scheduled execution time (optional, immediate if not set)
    pub scheduled_at: Option<DateTime<Utc>>,
}

/// Query parameters for listing jobs
#[derive(Debug, Deserialize, Default)]
pub struct JobListParams {
    /// Filter by job type
    pub job_type: Option<String>,
    /// Filter by status
    pub status: Option<String>,
    /// Filter by creator user ID
    pub created_by: Option<Uuid>,
    /// Filter by start date
    pub from_date: Option<String>,
    /// Filter by end date
    pub to_date: Option<String>,
    /// Page number (1-based)
    pub page: Option<usize>,
    /// Items per page (default: 20)
    pub per_page: Option<usize>,
}

/// Response for a single job
#[derive(Debug, Serialize)]
pub struct JobResponse {
    pub id: Uuid,
    pub external_id: String,
    pub job_type: String,
    pub status: String,
    pub payload: Value,
    pub result: Option<Value>,
    pub error: Option<String>,
    pub priority: i32,
    pub retries: u32,
    pub max_retries: u32,
    pub created_at: String,
    pub started_at: Option<String>,
    pub completed_at: Option<String>,
    pub scheduled_at: Option<String>,
    pub created_by: Option<Uuid>,
}

impl From<Job> for JobResponse {
    fn from(job: Job) -> Self {
        Self {
            id: job.id,
            external_id: job.external_id,
            job_type: job.job_type.to_string(),
            status: job.status.to_string(),
            payload: job.payload,
            result: job.result,
            error: job.error,
            priority: job.priority,
            retries: job.retries,
            max_retries: job.max_retries,
            created_at: job.created_at.to_rfc3339(),
            started_at: job.started_at.map(|d| d.to_rfc3339()),
            completed_at: job.completed_at.map(|d| d.to_rfc3339()),
            scheduled_at: job.scheduled_at.map(|d| d.to_rfc3339()),
            created_by: job.created_by,
        }
    }
}

/// Response for listing jobs
#[derive(Debug, Serialize)]
pub struct JobListResponse {
    pub jobs: Vec<JobResponse>,
    pub total: usize,
    pub page: usize,
    pub per_page: usize,
    pub total_pages: usize,
}

/// Response for job statistics
#[derive(Debug, Serialize)]
pub struct JobStatsResponse {
    pub total: usize,
    pub pending: usize,
    pub running: usize,
    pub completed: usize,
    pub failed: usize,
    pub cancelled: usize,
}

impl From<JobStats> for JobStatsResponse {
    fn from(stats: JobStats) -> Self {
        Self {
            total: stats.total,
            pending: stats.pending,
            running: stats.running,
            completed: stats.completed,
            failed: stats.failed,
            cancelled: stats.cancelled,
        }
    }
}

/// Parse job type from string
pub fn parse_job_type(s: &str) -> Result<JobType, String> {
    s.parse::<JobType>()
}

/// Parse job status from string
pub fn parse_job_status(s: &str) -> Result<JobStatus, String> {
    s.parse::<JobStatus>()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_job_request_deserialize() {
        let json = serde_json::json!({
            "job_type": "backup",
            "payload": {"format": "zip"},
            "priority": 10
        });

        let request: CreateJobRequest = serde_json::from_value(json).unwrap();
        assert_eq!(request.job_type, "backup");
        assert_eq!(request.priority, 10);
        assert!(request.external_id.is_none());
    }

    #[test]
    fn test_create_job_request_minimal() {
        let json = serde_json::json!({
            "job_type": "content_scheduler"
        });

        let request: CreateJobRequest = serde_json::from_value(json).unwrap();
        assert_eq!(request.job_type, "content_scheduler");
        assert_eq!(request.priority, 0);
        assert_eq!(request.payload, Value::Null);
    }

    #[test]
    fn test_job_response_from_job() {
        let tenant_id = Uuid::new_v4();
        let job = Job::new(tenant_id, "test-job", JobType::Backup);

        let response: JobResponse = job.into();
        assert_eq!(response.external_id, "test-job");
        assert_eq!(response.job_type, "backup");
        assert_eq!(response.status, "pending");
    }

    #[test]
    fn test_job_list_params_default() {
        let params: JobListParams = serde_json::from_str("{}").unwrap();
        assert!(params.job_type.is_none());
        assert!(params.status.is_none());
        assert!(params.page.is_none());
    }
}
