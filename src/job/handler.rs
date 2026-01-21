use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tracing::info;
use uuid::Uuid;

use super::traits::JobHandler;
use crate::backup::{
    BackupImporter, ConflictResolution, ExportFormat, ExportOptions, Exporter, ImportOptions,
};
use crate::domain::{Job, JobType, Tenant};
use crate::scheduler::{Scheduler, SchedulerOptions};
use crate::storage::{QueryParams, StorageExt, StorageResolver};
use crate::view_scheduler::{ViewScheduler, ViewSchedulerOptions};

/// Payload for backup jobs
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupPayload {
    #[serde(default = "default_format")]
    pub format: String,
    #[serde(default)]
    pub include_attachments: bool,
    #[serde(default)]
    pub include_audit_logs: bool,
}

fn default_format() -> String {
    "json".to_string()
}

impl Default for BackupPayload {
    fn default() -> Self {
        Self {
            format: default_format(),
            include_attachments: false,
            include_audit_logs: false,
        }
    }
}

/// Handler for backup jobs
pub struct BackupHandler {
    storage: StorageResolver,
}

impl BackupHandler {
    pub fn new(storage: StorageResolver) -> Self {
        Self { storage }
    }

    async fn find_tenant(&self, tenant_id: Uuid) -> Result<Tenant, String> {
        let storage = self.storage
            .default_storage()
            .map_err(|e| format!("Failed to get storage: {}", e))?;

        let params = QueryParams::default();
        let tenants: Vec<Tenant> = storage
            .list_typed("tenants", &params)
            .await
            .map_err(|e| format!("Failed to list tenants: {}", e))?;

        tenants
            .into_iter()
            .find(|t| t.id == tenant_id)
            .ok_or_else(|| format!("Tenant not found: {}", tenant_id))
    }
}

#[async_trait]
impl JobHandler for BackupHandler {
    fn job_type(&self) -> JobType {
        JobType::Backup
    }

    async fn execute(&self, job: &Job) -> Result<Value, String> {
        info!("Executing backup job {} for tenant {}", job.id, job.tenant_id);

        let payload: BackupPayload = serde_json::from_value(job.payload.clone())
            .unwrap_or_default();

        let tenant = self.find_tenant(job.tenant_id).await?;

        let format = payload.format.parse::<ExportFormat>()
            .map_err(|e| format!("Invalid format: {}", e))?;

        let options = ExportOptions {
            format,
            include_attachments: payload.include_attachments,
            include_audit_logs: payload.include_audit_logs,
            collections: None,
            namespaces: None,
            legacy_format: false,
        };

        let exporter = Exporter::new(&self.storage)
            .map_err(|e| format!("Failed to create exporter: {}", e))?;

        let backup_data = exporter
            .export_tenant(&tenant.external_id, &options)
            .await
            .map_err(|e| format!("Backup failed: {}", e))?;

        // Return the backup data as the result
        let result = serde_json::to_value(&backup_data)
            .map_err(|e| format!("Failed to serialize result: {}", e))?;

        info!("Backup job {} completed successfully", job.id);

        Ok(result)
    }

    fn validate_payload(&self, payload: &Value) -> Result<(), String> {
        if let Ok(p) = serde_json::from_value::<BackupPayload>(payload.clone()) {
            // Validate format
            p.format.parse::<ExportFormat>()
                .map_err(|_| format!("Invalid format: {}", p.format))?;
            Ok(())
        } else {
            // Default payload is fine
            Ok(())
        }
    }
}

/// Payload for restore jobs
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RestorePayload {
    /// Backup data to restore (must be provided)
    pub backup_data: Value,
    /// Target tenant external_id (optional)
    pub target_tenant: Option<String>,
    /// Conflict resolution strategy
    #[serde(default = "default_conflict")]
    pub conflict_resolution: String,
}

fn default_conflict() -> String {
    "skip".to_string()
}

/// Handler for restore jobs
pub struct RestoreHandler {
    storage: StorageResolver,
}

impl RestoreHandler {
    pub fn new(storage: StorageResolver) -> Self {
        Self { storage }
    }
}

#[async_trait]
impl JobHandler for RestoreHandler {
    fn job_type(&self) -> JobType {
        JobType::Restore
    }

    async fn execute(&self, job: &Job) -> Result<Value, String> {
        info!("Executing restore job {} for tenant {}", job.id, job.tenant_id);

        let payload: RestorePayload = serde_json::from_value(job.payload.clone())
            .map_err(|e| format!("Invalid restore payload: {}", e))?;

        let conflict_resolution = payload.conflict_resolution
            .parse::<ConflictResolution>()
            .map_err(|e| format!("Invalid conflict resolution: {}", e))?;

        let options = ImportOptions {
            conflict_resolution,
            dry_run: false,
            collections: None,
            namespaces: None,
        };

        // Parse backup data
        let backup_data: crate::backup::BackupData =
            serde_json::from_value(payload.backup_data.clone())
                .map_err(|e| format!("Invalid backup data: {}", e))?;

        // Use the backup importer
        let importer = BackupImporter::new(&self.storage)
            .map_err(|e| format!("Failed to create importer: {}", e))?;

        let stats = importer
            .import(&backup_data, payload.target_tenant.as_deref(), &options, &[])
            .await
            .map_err(|e| format!("Restore failed: {}", e))?;

        let result = serde_json::json!({
            "records_imported": stats.records_imported,
            "records_skipped": stats.records_skipped,
            "records_failed": stats.records_failed,
            "duration_ms": stats.duration_ms,
        });

        info!("Restore job {} completed successfully", job.id);

        Ok(result)
    }

    fn validate_payload(&self, payload: &Value) -> Result<(), String> {
        let p: RestorePayload = serde_json::from_value(payload.clone())
            .map_err(|e| format!("Invalid restore payload: {}", e))?;

        // Validate conflict resolution
        p.conflict_resolution
            .parse::<ConflictResolution>()
            .map_err(|_| format!("Invalid conflict resolution: {}", p.conflict_resolution))?;

        Ok(())
    }
}

/// Payload for content scheduler jobs
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContentSchedulerPayload {
    #[serde(default = "default_batch_size")]
    pub batch_size: usize,
}

impl Default for ContentSchedulerPayload {
    fn default() -> Self {
        Self {
            batch_size: default_batch_size(),
        }
    }
}

fn default_batch_size() -> usize {
    100
}

/// Handler for content scheduler jobs
pub struct ContentSchedulerHandler {
    storage: StorageResolver,
}

impl ContentSchedulerHandler {
    pub fn new(storage: StorageResolver) -> Self {
        Self { storage }
    }
}

#[async_trait]
impl JobHandler for ContentSchedulerHandler {
    fn job_type(&self) -> JobType {
        JobType::ContentScheduler
    }

    async fn execute(&self, job: &Job) -> Result<Value, String> {
        info!(
            "Executing content scheduler job {} for tenant {}",
            job.id, job.tenant_id
        );

        let payload: ContentSchedulerPayload = serde_json::from_value(job.payload.clone())
            .unwrap_or_default();

        let options = SchedulerOptions {
            tenant_id: Some(job.tenant_id),
            batch_size: payload.batch_size,
            dry_run: false,
        };

        let scheduler = Scheduler::new(&self.storage, options);

        let stats = scheduler.run().await?;

        let result = serde_json::json!({
            "entities_checked": stats.entities_checked,
            "entities_published": stats.entities_published,
            "entities_unpublished": stats.entities_unpublished,
            "errors": stats.errors,
        });

        info!("Content scheduler job {} completed successfully", job.id);

        Ok(result)
    }
}

/// Payload for view scheduler jobs
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ViewSchedulerPayload {
    #[serde(default = "default_batch_size")]
    pub batch_size: usize,
}

impl Default for ViewSchedulerPayload {
    fn default() -> Self {
        Self {
            batch_size: default_batch_size(),
        }
    }
}

/// Handler for view scheduler jobs
pub struct ViewSchedulerHandler {
    storage: StorageResolver,
}

impl ViewSchedulerHandler {
    pub fn new(storage: StorageResolver) -> Self {
        Self { storage }
    }
}

#[async_trait]
impl JobHandler for ViewSchedulerHandler {
    fn job_type(&self) -> JobType {
        JobType::ViewScheduler
    }

    async fn execute(&self, job: &Job) -> Result<Value, String> {
        info!(
            "Executing view scheduler job {} for tenant {}",
            job.id, job.tenant_id
        );

        let payload: ViewSchedulerPayload = serde_json::from_value(job.payload.clone())
            .unwrap_or_default();

        let options = ViewSchedulerOptions {
            tenant_id: Some(job.tenant_id),
            batch_size: payload.batch_size,
            dry_run: false,
        };

        let scheduler = ViewScheduler::new(&self.storage, options);

        let stats = scheduler.run().await?;

        let result = serde_json::json!({
            "triggers_checked": stats.triggers_checked,
            "views_regenerated": stats.views_regenerated,
            "triggers_updated": stats.triggers_updated,
            "errors": stats.errors,
        });

        info!("View scheduler job {} completed successfully", job.id);

        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_backup_payload_default() {
        let payload = BackupPayload::default();
        assert_eq!(payload.format, "json");
        assert!(!payload.include_attachments);
        assert!(!payload.include_audit_logs);
    }

    #[test]
    fn test_backup_payload_deserialize() {
        let json = serde_json::json!({
            "format": "zip",
            "include_attachments": true
        });

        let payload: BackupPayload = serde_json::from_value(json).unwrap();
        assert_eq!(payload.format, "zip");
        assert!(payload.include_attachments);
        assert!(!payload.include_audit_logs);
    }

    #[test]
    fn test_content_scheduler_payload_default() {
        let payload = ContentSchedulerPayload::default();
        assert_eq!(payload.batch_size, 100);
    }

    #[test]
    fn test_view_scheduler_payload_default() {
        let payload = ViewSchedulerPayload::default();
        assert_eq!(payload.batch_size, 100);
    }
}
