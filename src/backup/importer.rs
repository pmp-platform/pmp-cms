use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

use uuid::Uuid;

use super::archive::{
    detect_format, detect_zip_format_version, read_json_file, read_yaml_file, read_zip_archive,
    read_zip_archive_v2,
};
use super::data::{
    BackupData, BackupFormatVersion, ConflictResolution, ExportFormat, ImportOptions, ImportStats,
    TenantExport, ValidationResult, BACKUP_VERSION,
};
use crate::domain::Tenant;
use crate::error::{AppError, AppResult};
use crate::storage::{QueryParams, Storage, StorageExt, StorageResolver};

/// Backup importer for restoring tenant data
pub struct BackupImporter {
    storage: Arc<dyn Storage>,
    resolver: StorageResolver,
}

impl BackupImporter {
    /// Create a new importer from storage resolver
    pub fn new(resolver: &StorageResolver) -> AppResult<Self> {
        let storage = resolver.default_storage()?;

        Ok(Self {
            storage,
            resolver: StorageResolver::new(resolver.registry().clone()),
        })
    }

    /// Import backup from a file
    pub async fn import_from_file(
        &self,
        path: &Path,
        target_tenant: Option<&str>,
        options: &ImportOptions,
    ) -> AppResult<ImportStats> {
        let format = detect_format(path)?;

        let (backup, attachments) = match format {
            ExportFormat::Json => {
                let backup = read_json_file(path)?;
                (backup, Vec::new())
            }
            ExportFormat::Yaml => {
                let backup = read_yaml_file(path)?;
                (backup, Vec::new())
            }
            ExportFormat::Zip => {
                // Detect format version and use appropriate reader
                let format_version = detect_zip_format_version(path)?;

                match format_version {
                    BackupFormatVersion::V2 => read_zip_archive_v2(path)?,
                    BackupFormatVersion::V1 => read_zip_archive(path)?,
                }
            }
        };

        self.import(&backup, target_tenant, options, &attachments).await
    }

    /// Import backup data
    pub async fn import(
        &self,
        backup: &BackupData,
        target_tenant: Option<&str>,
        options: &ImportOptions,
        attachments: &[(String, Vec<u8>)],
    ) -> AppResult<ImportStats> {
        let start = Instant::now();

        // Validate backup
        let validation = self.validate(backup)?;

        if !validation.is_valid {
            return Err(AppError::Validation(format!(
                "Invalid backup: {}",
                validation.errors.join(", ")
            )));
        }

        let tenant_external_id = target_tenant
            .map(|s| s.to_string())
            .unwrap_or_else(|| backup.manifest.tenant_external_id.clone());

        let mut stats = ImportStats {
            tenant_external_id: tenant_external_id.clone(),
            ..Default::default()
        };

        // Build ID mapping for remapping references when importing to different tenant
        let mut id_map: HashMap<Uuid, Uuid> = HashMap::new();

        // Import in dependency order
        let data = &backup.data;

        // 1. Tenant
        if let Some(ref tenant_value) = data.tenant {
            let result = self
                .import_tenant(tenant_value, target_tenant, options, &mut id_map)
                .await;

            self.record_import_result(&mut stats, result);
        }

        // 2. Environments
        for value in &data.environments {
            let result = self
                .import_record("environments", value, options, &id_map)
                .await;
            self.record_import_result(&mut stats, result);
        }

        // 3. Namespaces
        for value in &data.namespaces {
            let result = self
                .import_record("namespaces", value, options, &id_map)
                .await;
            self.record_import_result(&mut stats, result);
        }

        // 4. Roles
        for value in &data.roles {
            let result = self
                .import_record("roles", value, options, &id_map)
                .await;
            self.record_import_result(&mut stats, result);
        }

        // 5. User Groups (has parent_id, so order matters within)
        for value in &data.user_groups {
            let result = self
                .import_record("user_groups", value, options, &id_map)
                .await;
            self.record_import_result(&mut stats, result);
        }

        // 6. Users
        for value in &data.users {
            let result = self
                .import_record("users", value, options, &id_map)
                .await;
            self.record_import_result(&mut stats, result);
        }

        // 7. Tags
        for value in &data.tags {
            let result = self
                .import_record("tags", value, options, &id_map)
                .await;
            self.record_import_result(&mut stats, result);
        }

        // 8. Categories
        for value in &data.categories {
            let result = self
                .import_record("categories", value, options, &id_map)
                .await;
            self.record_import_result(&mut stats, result);
        }

        for value in &data.category_versions {
            let result = self
                .import_record("category_versions", value, options, &id_map)
                .await;
            self.record_import_result(&mut stats, result);
        }

        for value in &data.category_translations {
            let result = self
                .import_record("category_translations", value, options, &id_map)
                .await;
            self.record_import_result(&mut stats, result);
        }

        // 9. Entity Types
        for value in &data.entity_types {
            let result = self
                .import_record("entity_types", value, options, &id_map)
                .await;
            self.record_import_result(&mut stats, result);
        }

        for value in &data.entity_type_versions {
            let result = self
                .import_record("entity_type_versions", value, options, &id_map)
                .await;
            self.record_import_result(&mut stats, result);
        }

        // 10. Attachment Types
        for value in &data.attachment_types {
            let result = self
                .import_record("attachment_types", value, options, &id_map)
                .await;
            self.record_import_result(&mut stats, result);
        }

        // 11. Attachments (metadata + files)
        for attachment_export in &data.attachments {
            let result = self
                .import_attachment(&attachment_export.metadata, options, &id_map)
                .await;
            self.record_import_result(&mut stats, result);

            // Import file if available
            if let Some(ref file_path) = attachment_export.file_path {
                if let Some((_, content)) = attachments.iter().find(|(p, _)| p == file_path) {
                    if let Ok(storage_path) = attachment_export.metadata
                        .get("storage_path")
                        .and_then(|v| v.as_str())
                        .ok_or_else(|| AppError::Validation("Missing storage_path".to_string()))
                    {
                        if !options.dry_run {
                            if let Err(e) = self.import_attachment_file(storage_path, content).await {
                                stats.errors.push(format!("File import failed: {}", e));
                            } else {
                                stats.attachments_imported += 1;
                            }
                        } else {
                            stats.attachments_imported += 1;
                        }
                    }
                }
            }
        }

        // 12. Entities
        for value in &data.entities {
            let result = self
                .import_record("entities", value, options, &id_map)
                .await;
            self.record_import_result(&mut stats, result);
        }

        for value in &data.entity_versions {
            let result = self
                .import_record("entity_versions", value, options, &id_map)
                .await;
            self.record_import_result(&mut stats, result);
        }

        for value in &data.entity_translations {
            let result = self
                .import_record("entity_translations", value, options, &id_map)
                .await;
            self.record_import_result(&mut stats, result);
        }

        // 13. Workflows
        for value in &data.workflows {
            let result = self
                .import_record("workflows", value, options, &id_map)
                .await;
            self.record_import_result(&mut stats, result);
        }

        for value in &data.workflow_history {
            let result = self
                .import_record("workflow_history", value, options, &id_map)
                .await;
            self.record_import_result(&mut stats, result);
        }

        // 14. API Keys
        for value in &data.api_keys {
            let result = self
                .import_record("api_keys", value, options, &id_map)
                .await;
            self.record_import_result(&mut stats, result);
        }

        // 15. Webhooks
        for value in &data.webhooks {
            let result = self
                .import_record("webhooks", value, options, &id_map)
                .await;
            self.record_import_result(&mut stats, result);
        }

        for value in &data.webhook_deliveries {
            let result = self
                .import_record("webhook_deliveries", value, options, &id_map)
                .await;
            self.record_import_result(&mut stats, result);
        }

        // 16. Views
        for value in &data.views {
            let result = self
                .import_record("views", value, options, &id_map)
                .await;
            self.record_import_result(&mut stats, result);
        }

        for value in &data.view_fields {
            let result = self
                .import_record("view_fields", value, options, &id_map)
                .await;
            self.record_import_result(&mut stats, result);
        }

        for value in &data.view_triggers {
            let result = self
                .import_record("view_triggers", value, options, &id_map)
                .await;
            self.record_import_result(&mut stats, result);
        }

        for value in &data.view_outputs {
            let result = self
                .import_record("view_outputs", value, options, &id_map)
                .await;
            self.record_import_result(&mut stats, result);
        }

        // 17. Audit Logs (optional, usually skip on restore)
        for value in &data.audit_logs {
            let result = self
                .import_record("audit_logs", value, options, &id_map)
                .await;
            self.record_import_result(&mut stats, result);
        }

        stats.duration_ms = start.elapsed().as_millis() as u64;

        Ok(stats)
    }

    /// Validate backup data before import
    pub fn validate(&self, backup: &BackupData) -> AppResult<ValidationResult> {
        let mut warnings = Vec::new();
        let mut errors = Vec::new();

        // Check version compatibility
        if backup.manifest.version != BACKUP_VERSION {
            warnings.push(format!(
                "Backup version {} differs from current {}",
                backup.manifest.version, BACKUP_VERSION
            ));
        }

        // Validate tenant exists in data
        if backup.data.tenant.is_none() {
            errors.push("Missing tenant data in backup".to_string());
        }

        // Count records
        let records_count = count_records(&backup.data);

        let is_valid = errors.is_empty();

        Ok(ValidationResult {
            is_valid,
            version: backup.manifest.version.clone(),
            tenant_external_id: backup.manifest.tenant_external_id.clone(),
            collections_count: backup.manifest.collections.len(),
            records_count,
            warnings,
            errors,
        })
    }

    /// Import tenant record, possibly with remapping
    async fn import_tenant(
        &self,
        value: &serde_json::Value,
        target_tenant: Option<&str>,
        options: &ImportOptions,
        id_map: &mut HashMap<Uuid, Uuid>,
    ) -> ImportResult {
        let original_id = match extract_id(value) {
            Ok(id) => id,
            Err(e) => return ImportResult::Failed(e.to_string()),
        };

        // If importing to a different tenant, check if target exists
        let (should_create, final_id, final_external_id) = if let Some(target) = target_tenant {
            match self.find_tenant_by_external_id(target).await {
                Ok(existing) => {
                    // Target tenant exists - map IDs
                    id_map.insert(original_id, existing.id);
                    return ImportResult::Skipped;
                }
                Err(_) => {
                    // Create new tenant with target external_id
                    let new_id = Uuid::new_v4();
                    id_map.insert(original_id, new_id);
                    (true, new_id, target.to_string())
                }
            }
        } else {
            // Check if tenant already exists
            let exists = match self.storage.exists("tenants", original_id).await {
                Ok(e) => e,
                Err(e) => return ImportResult::Failed(e.to_string()),
            };

            if exists {
                match options.conflict_resolution {
                    ConflictResolution::Skip => return ImportResult::Skipped,
                    ConflictResolution::Fail => {
                        return ImportResult::Failed(format!(
                            "Tenant {} already exists",
                            original_id
                        ))
                    }
                    ConflictResolution::Overwrite => {
                        id_map.insert(original_id, original_id);
                        (false, original_id, String::new())
                    }
                }
            } else {
                id_map.insert(original_id, original_id);
                (true, original_id, String::new())
            }
        };

        if options.dry_run {
            return ImportResult::Imported;
        }

        // Create modified tenant value
        let mut tenant_value = value.clone();

        if let Some(obj) = tenant_value.as_object_mut() {
            obj.insert("id".to_string(), serde_json::Value::String(final_id.to_string()));

            if !final_external_id.is_empty() {
                obj.insert(
                    "external_id".to_string(),
                    serde_json::Value::String(final_external_id),
                );
            }
        }

        let result = if should_create {
            self.storage.create("tenants", final_id, tenant_value).await
        } else {
            self.storage.update("tenants", final_id, tenant_value).await
        };

        match result {
            Ok(()) => ImportResult::Imported,
            Err(e) => ImportResult::Failed(e.to_string()),
        }
    }

    /// Import a single record
    async fn import_record(
        &self,
        collection: &str,
        value: &serde_json::Value,
        options: &ImportOptions,
        id_map: &HashMap<Uuid, Uuid>,
    ) -> ImportResult {
        let id = match extract_id(value) {
            Ok(id) => id,
            Err(e) => return ImportResult::Failed(e.to_string()),
        };

        // Check for existing record
        let exists = match self.storage.exists(collection, id).await {
            Ok(e) => e,
            Err(e) => return ImportResult::Failed(e.to_string()),
        };

        if exists {
            match options.conflict_resolution {
                ConflictResolution::Skip => return ImportResult::Skipped,
                ConflictResolution::Fail => {
                    return ImportResult::Failed(format!(
                        "Record {} already exists in {}",
                        id, collection
                    ))
                }
                ConflictResolution::Overwrite => {}
            }
        }

        if options.dry_run {
            return ImportResult::Imported;
        }

        // Remap tenant_id if needed
        let mut modified_value = value.clone();

        if let Some(obj) = modified_value.as_object_mut() {
            if let Some(tenant_id_str) = obj
                .get("tenant_id")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string())
            {
                if let Ok(original_tenant_id) = Uuid::parse_str(&tenant_id_str) {
                    if let Some(new_tenant_id) = id_map.get(&original_tenant_id) {
                        obj.insert(
                            "tenant_id".to_string(),
                            serde_json::Value::String(new_tenant_id.to_string()),
                        );
                    }
                }
            }
        }

        let result = if exists {
            self.storage.update(collection, id, modified_value).await
        } else {
            self.storage.create(collection, id, modified_value).await
        };

        match result {
            Ok(()) => ImportResult::Imported,
            Err(e) => ImportResult::Failed(e.to_string()),
        }
    }

    /// Import attachment metadata
    async fn import_attachment(
        &self,
        value: &serde_json::Value,
        options: &ImportOptions,
        id_map: &HashMap<Uuid, Uuid>,
    ) -> ImportResult {
        self.import_record("attachments", value, options, id_map).await
    }

    /// Import attachment file
    async fn import_attachment_file(
        &self,
        storage_path: &str,
        content: &[u8],
    ) -> AppResult<()> {
        let file_storage = self.resolver.resolve_file_storage(None)?;

        // Extract tenant_id and filename from path
        let parts: Vec<&str> = storage_path.splitn(2, '/').collect();

        if parts.len() == 2 {
            file_storage.store_file(parts[0], parts[1], content).await?;
        }

        Ok(())
    }

    /// Find tenant by external_id
    async fn find_tenant_by_external_id(&self, external_id: &str) -> AppResult<Tenant> {
        let params = QueryParams::default();
        let tenants: Vec<Tenant> = self.storage.list_typed("tenants", &params).await?;

        tenants
            .into_iter()
            .find(|t| t.external_id == external_id)
            .ok_or_else(|| AppError::NotFound(format!("Tenant '{}' not found", external_id)))
    }

    /// Record import result in stats
    fn record_import_result(&self, stats: &mut ImportStats, result: ImportResult) {
        match result {
            ImportResult::Imported => stats.records_imported += 1,
            ImportResult::Skipped => stats.records_skipped += 1,
            ImportResult::Failed(msg) => {
                stats.records_failed += 1;
                stats.errors.push(msg);
            }
        }
    }
}

/// Import operation result for a single record
enum ImportResult {
    Imported,
    Skipped,
    Failed(String),
}

impl From<AppError> for ImportResult {
    fn from(err: AppError) -> Self {
        ImportResult::Failed(err.to_string())
    }
}

fn extract_id(value: &serde_json::Value) -> AppResult<Uuid> {
    value
        .get("id")
        .and_then(|v| v.as_str())
        .and_then(|s| Uuid::parse_str(s).ok())
        .ok_or_else(|| AppError::Validation("Record missing valid 'id' field".to_string()))
}

fn count_records(export: &TenantExport) -> usize {
    let mut count = 0;

    if export.tenant.is_some() {
        count += 1;
    }

    count += export.environments.len();
    count += export.namespaces.len();
    count += export.roles.len();
    count += export.user_groups.len();
    count += export.users.len();
    count += export.tags.len();
    count += export.categories.len();
    count += export.category_versions.len();
    count += export.category_translations.len();
    count += export.entity_types.len();
    count += export.entity_type_versions.len();
    count += export.entities.len();
    count += export.entity_versions.len();
    count += export.entity_translations.len();
    count += export.workflows.len();
    count += export.workflow_history.len();
    count += export.attachment_types.len();
    count += export.attachments.len();
    count += export.api_keys.len();
    count += export.webhooks.len();
    count += export.webhook_deliveries.len();
    count += export.views.len();
    count += export.view_fields.len();
    count += export.view_triggers.len();
    count += export.view_outputs.len();
    count += export.audit_logs.len();

    count
}
