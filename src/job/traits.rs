use async_trait::async_trait;
use serde_json::Value;

use crate::domain::{Job, JobType};

/// Trait for job handlers that execute specific job types
#[async_trait]
pub trait JobHandler: Send + Sync {
    /// Returns the job type this handler can process
    fn job_type(&self) -> JobType;

    /// Execute the job and return the result
    async fn execute(&self, job: &Job) -> Result<Value, String>;

    /// Optional: Validate the job payload before execution
    fn validate_payload(&self, _payload: &Value) -> Result<(), String> {
        Ok(())
    }
}
