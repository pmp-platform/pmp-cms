use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

use chrono::Utc;
use uuid::Uuid;

use super::archive::{
    calculate_checksum, write_json_file, write_yaml_file, write_zip_archive, write_zip_archive_v2,
};
use super::data::{
    AttachmentExport, BackupData, BackupFormatVersion, BackupManifest, CollectionSummary,
    ExportFormat, ExportOptions, ExportStats, TenantExport, BACKUP_VERSION,
};
use crate::domain::{Attachment, Namespace, Tenant};
use crate::error::{AppError, AppResult};
use crate::storage::{QueryParams, Storage, StorageExt, StorageResolver};

/// Tenant data exporter
pub struct Exporter {
    storage: Arc<dyn Storage>,
    resolver: StorageResolver,
}

impl Exporter {
    /// Create a new exporter from storage resolver
    pub fn new(resolver: &StorageResolver) -> AppResult<Self> {
        let storage = resolver.default_storage()?;

        Ok(Self {
            storage,
            resolver: StorageResolver::new(resolver.registry().clone()),
        })
    }

    /// Export tenant data to a file
    pub async fn export_to_file(
        &self,
        tenant_external_id: &str,
        path: &Path,
        options: &ExportOptions,
    ) -> AppResult<ExportStats> {
        let start = Instant::now();

        // Find tenant
        let tenant = self.find_tenant(tenant_external_id).await?;

        // Collect all data
        let (export_data, attachments) = self
            .collect_tenant_data(&tenant, options)
            .await?;

        // Create manifest
        let manifest = self.create_manifest(&tenant, &export_data, options)?;

        // Write to file based on format
        let total_bytes = match options.format {
            ExportFormat::Json => {
                let backup = BackupData {
                    manifest: manifest.clone(),
                    data: export_data.clone(),
                };
                write_json_file(path, &backup)?
            }
            ExportFormat::Yaml => {
                let backup = BackupData {
                    manifest: manifest.clone(),
                    data: export_data.clone(),
                };
                write_yaml_file(path, &backup)?
            }
            ExportFormat::Zip => {
                // Use V2 format by default unless legacy_format is requested
                if options.legacy_format {
                    let data_json = serde_json::to_value(&export_data).map_err(|e| {
                        AppError::Storage(format!("Serialization failed: {}", e))
                    })?;
                    write_zip_archive(path, &manifest, &data_json, &attachments)?
                } else {
                    write_zip_archive_v2(path, &manifest, &export_data, &attachments)?
                }
            }
        };

        // Calculate stats
        let stats = self.calculate_stats(
            tenant_external_id,
            &export_data,
            &attachments,
            total_bytes,
            start.elapsed().as_millis() as u64,
        );

        Ok(stats)
    }

    /// Export tenant data and return as BackupData
    pub async fn export_tenant(
        &self,
        tenant_external_id: &str,
        options: &ExportOptions,
    ) -> AppResult<BackupData> {
        let tenant = self.find_tenant(tenant_external_id).await?;

        let (export_data, _) = self.collect_tenant_data(&tenant, options).await?;
        let manifest = self.create_manifest(&tenant, &export_data, options)?;

        Ok(BackupData {
            manifest,
            data: export_data,
        })
    }

    /// Find tenant by external_id
    async fn find_tenant(&self, external_id: &str) -> AppResult<Tenant> {
        let params = QueryParams::default();
        let tenants: Vec<Tenant> = self.storage.list_typed("tenants", &params).await?;

        tenants
            .into_iter()
            .find(|t| t.external_id == external_id)
            .ok_or_else(|| AppError::NotFound(format!("Tenant '{}' not found", external_id)))
    }

    /// Collect all tenant data for export
    async fn collect_tenant_data(
        &self,
        tenant: &Tenant,
        options: &ExportOptions,
    ) -> AppResult<(TenantExport, Vec<(String, Vec<u8>)>)> {
        let tenant_id = tenant.id;
        let mut export = TenantExport::default();
        let mut attachment_files = Vec::new();

        // Resolve namespace filter to IDs
        let namespace_ids = self
            .resolve_namespace_filter(tenant_id, options)
            .await?;

        // Export tenant
        export.tenant = Some(serde_json::to_value(tenant).map_err(|e| {
            AppError::Storage(format!("Serialization failed: {}", e))
        })?);

        // Export environments
        export.environments = self
            .export_collection_for_tenant("environments", tenant_id)
            .await?;

        // Export namespaces
        export.namespaces = if namespace_ids.is_some() {
            // If namespace filter is applied, only export filtered namespaces
            self.export_namespaces_filtered(tenant_id, namespace_ids.as_ref())
                .await?
        } else {
            self.export_collection_for_tenant("namespaces", tenant_id)
                .await?
        };

        // Export roles
        export.roles = self
            .export_collection_for_tenant("roles", tenant_id)
            .await?;

        // Export user groups
        export.user_groups = self
            .export_collection_for_tenant("user_groups", tenant_id)
            .await?;

        // Export users
        export.users = self
            .export_collection_for_tenant("users", tenant_id)
            .await?;

        // Export tags
        export.tags = self
            .export_collection_for_tenant("tags", tenant_id)
            .await?;

        // Export categories
        export.categories = self
            .export_collection_for_tenant("categories", tenant_id)
            .await?;

        export.category_versions = self
            .export_collection_for_tenant("category_versions", tenant_id)
            .await?;

        export.category_translations = self
            .export_collection_for_tenant("category_translations", tenant_id)
            .await?;

        // Export entity types
        export.entity_types = self
            .export_collection_for_tenant("entity_types", tenant_id)
            .await?;

        export.entity_type_versions = self
            .export_collection_for_tenant("entity_type_versions", tenant_id)
            .await?;

        // Export entities (with namespace filter)
        export.entities = self
            .export_entities_filtered(tenant_id, namespace_ids.as_ref())
            .await?;

        // Get entity IDs for filtering versions and translations
        let entity_ids: Vec<Uuid> = export
            .entities
            .iter()
            .filter_map(|e| e.get("id").and_then(|v| v.as_str()).and_then(|s| s.parse().ok()))
            .collect();

        export.entity_versions = self
            .export_entity_versions_filtered(tenant_id, &entity_ids)
            .await?;

        export.entity_translations = self
            .export_entity_translations_filtered(tenant_id, &entity_ids)
            .await?;

        // Export workflows
        export.workflows = self
            .export_collection_for_tenant("workflows", tenant_id)
            .await?;

        export.workflow_history = self
            .export_collection_for_tenant("workflow_history", tenant_id)
            .await?;

        // Export attachment types
        export.attachment_types = self
            .export_collection_for_tenant("attachment_types", tenant_id)
            .await?;

        // Export attachments (metadata, with namespace filter)
        let attachment_values = self
            .export_attachments_filtered(tenant_id, namespace_ids.as_ref())
            .await?;

        // Process attachments with optional file content
        for value in attachment_values {
            let attachment: Attachment = serde_json::from_value(value.clone()).map_err(|e| {
                AppError::Storage(format!("Failed to parse attachment: {}", e))
            })?;

            let file_path = if options.include_attachments {
                // Try to load file content
                match self.load_attachment_file(&attachment).await {
                    Ok(content) => {
                        let path = format!(
                            "{}/{}",
                            tenant_id,
                            attachment.storage_path.replace('/', "_")
                        );
                        attachment_files.push((path.clone(), content));
                        Some(path)
                    }
                    Err(_) => None,
                }
            } else {
                None
            };

            export.attachments.push(AttachmentExport {
                metadata: value,
                file_path,
            });
        }

        // Export API keys
        export.api_keys = self
            .export_collection_for_tenant("api_keys", tenant_id)
            .await?;

        // Export webhooks
        export.webhooks = self
            .export_collection_for_tenant("webhooks", tenant_id)
            .await?;

        export.webhook_deliveries = self
            .export_collection_for_tenant("webhook_deliveries", tenant_id)
            .await?;

        // Export views (with namespace filter)
        export.views = self
            .export_views_filtered(tenant_id, namespace_ids.as_ref())
            .await?;

        // Get view IDs for filtering related records
        let view_ids: Vec<Uuid> = export
            .views
            .iter()
            .filter_map(|v| v.get("id").and_then(|v| v.as_str()).and_then(|s| s.parse().ok()))
            .collect();

        export.view_fields = self
            .export_view_related_filtered(tenant_id, "view_fields", &view_ids)
            .await?;

        export.view_triggers = self
            .export_view_related_filtered(tenant_id, "view_triggers", &view_ids)
            .await?;

        export.view_outputs = self
            .export_view_related_filtered(tenant_id, "view_outputs", &view_ids)
            .await?;

        // Export audit logs (optional)
        if options.include_audit_logs {
            export.audit_logs = self
                .export_collection_for_tenant("audit_logs", tenant_id)
                .await?;
        }

        Ok((export, attachment_files))
    }

    /// Export a collection filtered by tenant_id
    async fn export_collection_for_tenant(
        &self,
        collection: &str,
        tenant_id: Uuid,
    ) -> AppResult<Vec<serde_json::Value>> {
        let params = QueryParams::default();
        let all_records: Vec<serde_json::Value> = self.storage.list(collection, &params).await?;

        // Filter by tenant_id
        let filtered: Vec<serde_json::Value> = all_records
            .into_iter()
            .filter(|r| {
                r.get("tenant_id")
                    .and_then(|v| v.as_str())
                    .map(|s| s == tenant_id.to_string())
                    .unwrap_or(false)
            })
            .collect();

        Ok(filtered)
    }

    /// Load attachment file content
    async fn load_attachment_file(&self, attachment: &Attachment) -> AppResult<Vec<u8>> {
        // Get file storage (use default or from attachment type)
        let file_storage = self.resolver.resolve_file_storage(None)?;
        file_storage.get_file(&attachment.storage_path).await
    }

    /// Resolve namespace filter external_ids to UUIDs
    async fn resolve_namespace_filter(
        &self,
        tenant_id: Uuid,
        options: &ExportOptions,
    ) -> AppResult<Option<Vec<Uuid>>> {
        if let Some(ref ns_external_ids) = options.namespaces {
            if ns_external_ids.is_empty() {
                return Ok(None);
            }

            let params = QueryParams::default();
            let namespaces: Vec<Namespace> =
                self.storage.list_typed("namespaces", &params).await?;

            let mut ids = Vec::new();

            for ext_id in ns_external_ids {
                // Try parsing as UUID first
                if let Ok(uuid) = ext_id.parse::<Uuid>() {
                    if namespaces
                        .iter()
                        .any(|ns| ns.id == uuid && ns.tenant_id == tenant_id)
                    {
                        ids.push(uuid);
                        continue;
                    }
                }

                // Fall back to external_id lookup
                if let Some(ns) = namespaces
                    .iter()
                    .find(|ns| ns.tenant_id == tenant_id && ns.external_id == *ext_id)
                {
                    ids.push(ns.id);
                } else {
                    return Err(AppError::NotFound(format!(
                        "Namespace '{}' not found",
                        ext_id
                    )));
                }
            }

            Ok(Some(ids))
        } else {
            Ok(None)
        }
    }

    /// Export namespaces filtered by IDs
    async fn export_namespaces_filtered(
        &self,
        tenant_id: Uuid,
        namespace_ids: Option<&Vec<Uuid>>,
    ) -> AppResult<Vec<serde_json::Value>> {
        let all = self
            .export_collection_for_tenant("namespaces", tenant_id)
            .await?;

        if let Some(ids) = namespace_ids {
            Ok(all
                .into_iter()
                .filter(|r| {
                    r.get("id")
                        .and_then(|v| v.as_str())
                        .and_then(|s| s.parse::<Uuid>().ok())
                        .map(|id| ids.contains(&id))
                        .unwrap_or(false)
                })
                .collect())
        } else {
            Ok(all)
        }
    }

    /// Export entities filtered by namespace_ids
    async fn export_entities_filtered(
        &self,
        tenant_id: Uuid,
        namespace_ids: Option<&Vec<Uuid>>,
    ) -> AppResult<Vec<serde_json::Value>> {
        let all = self
            .export_collection_for_tenant("entities", tenant_id)
            .await?;

        if let Some(ids) = namespace_ids {
            Ok(all
                .into_iter()
                .filter(|r| record_has_namespace(r, ids))
                .collect())
        } else {
            Ok(all)
        }
    }

    /// Export entity versions filtered by entity IDs
    async fn export_entity_versions_filtered(
        &self,
        tenant_id: Uuid,
        entity_ids: &[Uuid],
    ) -> AppResult<Vec<serde_json::Value>> {
        if entity_ids.is_empty() {
            return Ok(Vec::new());
        }

        let all = self
            .export_collection_for_tenant("entity_versions", tenant_id)
            .await?;

        Ok(all
            .into_iter()
            .filter(|r| {
                r.get("entity_id")
                    .and_then(|v| v.as_str())
                    .and_then(|s| s.parse::<Uuid>().ok())
                    .map(|id| entity_ids.contains(&id))
                    .unwrap_or(false)
            })
            .collect())
    }

    /// Export entity translations filtered by entity IDs
    async fn export_entity_translations_filtered(
        &self,
        tenant_id: Uuid,
        entity_ids: &[Uuid],
    ) -> AppResult<Vec<serde_json::Value>> {
        if entity_ids.is_empty() {
            return Ok(Vec::new());
        }

        let all = self
            .export_collection_for_tenant("entity_translations", tenant_id)
            .await?;

        Ok(all
            .into_iter()
            .filter(|r| {
                r.get("entity_id")
                    .and_then(|v| v.as_str())
                    .and_then(|s| s.parse::<Uuid>().ok())
                    .map(|id| entity_ids.contains(&id))
                    .unwrap_or(false)
            })
            .collect())
    }

    /// Export attachments filtered by namespace_ids
    async fn export_attachments_filtered(
        &self,
        tenant_id: Uuid,
        namespace_ids: Option<&Vec<Uuid>>,
    ) -> AppResult<Vec<serde_json::Value>> {
        let all = self
            .export_collection_for_tenant("attachments", tenant_id)
            .await?;

        if let Some(ids) = namespace_ids {
            Ok(all
                .into_iter()
                .filter(|r| record_has_namespace(r, ids))
                .collect())
        } else {
            Ok(all)
        }
    }

    /// Export views filtered by namespace_ids
    async fn export_views_filtered(
        &self,
        tenant_id: Uuid,
        namespace_ids: Option<&Vec<Uuid>>,
    ) -> AppResult<Vec<serde_json::Value>> {
        let all = self
            .export_collection_for_tenant("views", tenant_id)
            .await?;

        if let Some(ids) = namespace_ids {
            Ok(all
                .into_iter()
                .filter(|r| record_has_namespace(r, ids))
                .collect())
        } else {
            Ok(all)
        }
    }

    /// Export view-related records filtered by view IDs
    async fn export_view_related_filtered(
        &self,
        tenant_id: Uuid,
        collection: &str,
        view_ids: &[Uuid],
    ) -> AppResult<Vec<serde_json::Value>> {
        if view_ids.is_empty() {
            return Ok(Vec::new());
        }

        let all = self
            .export_collection_for_tenant(collection, tenant_id)
            .await?;

        Ok(all
            .into_iter()
            .filter(|r| {
                r.get("view_id")
                    .and_then(|v| v.as_str())
                    .and_then(|s| s.parse::<Uuid>().ok())
                    .map(|id| view_ids.contains(&id))
                    .unwrap_or(false)
            })
            .collect())
    }

    /// Create backup manifest
    fn create_manifest(
        &self,
        tenant: &Tenant,
        export: &TenantExport,
        options: &ExportOptions,
    ) -> AppResult<BackupManifest> {
        let collections = self.summarize_collections(export);

        // Calculate checksum of data
        let data_json = serde_json::to_vec(export).map_err(|e| {
            AppError::Storage(format!("Serialization failed: {}", e))
        })?;
        let checksum = calculate_checksum(&data_json);

        // Determine format version
        let format_version = if options.legacy_format {
            BackupFormatVersion::V1
        } else {
            BackupFormatVersion::V2
        };

        Ok(BackupManifest {
            version: BACKUP_VERSION.to_string(),
            created_at: Utc::now(),
            tenant_external_id: tenant.external_id.clone(),
            pmp_version: env!("CARGO_PKG_VERSION").to_string(),
            checksum,
            collections,
            includes_attachments: options.include_attachments,
            total_size: data_json.len() as u64,
            format_version,
            namespace_filter: options.namespaces.clone(),
        })
    }

    /// Summarize collection counts
    fn summarize_collections(&self, export: &TenantExport) -> Vec<CollectionSummary> {
        let mut summaries = Vec::new();

        add_summary(&mut summaries, "tenant", if export.tenant.is_some() { 1 } else { 0 });
        add_summary(&mut summaries, "environments", export.environments.len());
        add_summary(&mut summaries, "namespaces", export.namespaces.len());
        add_summary(&mut summaries, "roles", export.roles.len());
        add_summary(&mut summaries, "user_groups", export.user_groups.len());
        add_summary(&mut summaries, "users", export.users.len());
        add_summary(&mut summaries, "tags", export.tags.len());
        add_summary(&mut summaries, "categories", export.categories.len());
        add_summary(&mut summaries, "category_versions", export.category_versions.len());
        add_summary(&mut summaries, "category_translations", export.category_translations.len());
        add_summary(&mut summaries, "entity_types", export.entity_types.len());
        add_summary(&mut summaries, "entity_type_versions", export.entity_type_versions.len());
        add_summary(&mut summaries, "entities", export.entities.len());
        add_summary(&mut summaries, "entity_versions", export.entity_versions.len());
        add_summary(&mut summaries, "entity_translations", export.entity_translations.len());
        add_summary(&mut summaries, "workflows", export.workflows.len());
        add_summary(&mut summaries, "workflow_history", export.workflow_history.len());
        add_summary(&mut summaries, "attachment_types", export.attachment_types.len());
        add_summary(&mut summaries, "attachments", export.attachments.len());
        add_summary(&mut summaries, "api_keys", export.api_keys.len());
        add_summary(&mut summaries, "webhooks", export.webhooks.len());
        add_summary(&mut summaries, "webhook_deliveries", export.webhook_deliveries.len());
        add_summary(&mut summaries, "views", export.views.len());
        add_summary(&mut summaries, "view_fields", export.view_fields.len());
        add_summary(&mut summaries, "view_triggers", export.view_triggers.len());
        add_summary(&mut summaries, "view_outputs", export.view_outputs.len());
        add_summary(&mut summaries, "audit_logs", export.audit_logs.len());

        summaries
    }

    /// Calculate export statistics
    fn calculate_stats(
        &self,
        tenant_external_id: &str,
        export: &TenantExport,
        attachments: &[(String, Vec<u8>)],
        total_bytes: u64,
        duration_ms: u64,
    ) -> ExportStats {
        let records_exported = count_records(export);
        let attachment_bytes: u64 = attachments.iter().map(|(_, c)| c.len() as u64).sum();

        ExportStats {
            tenant_external_id: tenant_external_id.to_string(),
            collections_exported: count_non_empty_collections(export),
            records_exported,
            attachments_exported: attachments.len(),
            attachment_bytes,
            total_bytes,
            duration_ms,
        }
    }
}

fn add_summary(summaries: &mut Vec<CollectionSummary>, name: &str, count: usize) {
    if count > 0 {
        summaries.push(CollectionSummary {
            name: name.to_string(),
            count,
        });
    }
}

/// Check if a record has any of the specified namespace_ids
fn record_has_namespace(record: &serde_json::Value, namespace_ids: &[Uuid]) -> bool {
    if namespace_ids.is_empty() {
        return true;
    }

    if let Some(arr) = record.get("namespace_ids").and_then(|v| v.as_array()) {
        for v in arr {
            if let Some(id_str) = v.as_str() {
                if let Ok(id) = id_str.parse::<Uuid>() {
                    if namespace_ids.contains(&id) {
                        return true;
                    }
                }
            }
        }
    }

    // If record has no namespace_ids, exclude it when filtering
    false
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

fn count_non_empty_collections(export: &TenantExport) -> usize {
    let mut count = 0;

    if export.tenant.is_some() {
        count += 1;
    }

    if !export.environments.is_empty() {
        count += 1;
    }

    if !export.namespaces.is_empty() {
        count += 1;
    }

    if !export.roles.is_empty() {
        count += 1;
    }

    if !export.user_groups.is_empty() {
        count += 1;
    }

    if !export.users.is_empty() {
        count += 1;
    }

    if !export.tags.is_empty() {
        count += 1;
    }

    if !export.categories.is_empty() {
        count += 1;
    }

    if !export.category_versions.is_empty() {
        count += 1;
    }

    if !export.category_translations.is_empty() {
        count += 1;
    }

    if !export.entity_types.is_empty() {
        count += 1;
    }

    if !export.entity_type_versions.is_empty() {
        count += 1;
    }

    if !export.entities.is_empty() {
        count += 1;
    }

    if !export.entity_versions.is_empty() {
        count += 1;
    }

    if !export.entity_translations.is_empty() {
        count += 1;
    }

    if !export.workflows.is_empty() {
        count += 1;
    }

    if !export.workflow_history.is_empty() {
        count += 1;
    }

    if !export.attachment_types.is_empty() {
        count += 1;
    }

    if !export.attachments.is_empty() {
        count += 1;
    }

    if !export.api_keys.is_empty() {
        count += 1;
    }

    if !export.webhooks.is_empty() {
        count += 1;
    }

    if !export.webhook_deliveries.is_empty() {
        count += 1;
    }

    if !export.views.is_empty() {
        count += 1;
    }

    if !export.view_fields.is_empty() {
        count += 1;
    }

    if !export.view_triggers.is_empty() {
        count += 1;
    }

    if !export.view_outputs.is_empty() {
        count += 1;
    }

    if !export.audit_logs.is_empty() {
        count += 1;
    }

    count
}
