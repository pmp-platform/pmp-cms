use std::sync::Arc;

use axum::{
    body::Body,
    extract::{Multipart, Path, State},
    http::{header, StatusCode},
    response::Response,
    Json,
};
use serde::Deserialize;

use crate::backup::{
    BackupImporter, ConflictResolution, ExportFormat, ExportOptions, Exporter, ImportOptions,
    ImportStats, ValidationResult,
};
use crate::error::{AppError, AppResult};
use crate::AppState;

/// Export request body
#[derive(Debug, Deserialize)]
pub struct ExportRequest {
    #[serde(default)]
    pub format: Option<String>,
    #[serde(default)]
    pub include_attachments: bool,
    #[serde(default)]
    pub include_audit_logs: bool,
    #[serde(default)]
    pub namespaces: Option<Vec<String>>,
    #[serde(default)]
    pub legacy_format: bool,
}


/// POST /api/v1/tenants/:tenant/backup/export
pub async fn export_backup(
    State(state): State<Arc<AppState>>,
    Path(tenant_external_id): Path<String>,
    Json(request): Json<ExportRequest>,
) -> Result<Response, AppError> {
    let format = request
        .format
        .as_deref()
        .unwrap_or("json")
        .parse::<ExportFormat>()
        .map_err(|e| AppError::Validation(e))?;

    let options = ExportOptions {
        format: format.clone(),
        include_attachments: request.include_attachments,
        include_audit_logs: request.include_audit_logs,
        collections: None,
        namespaces: request.namespaces,
        legacy_format: request.legacy_format,
    };

    let exporter = Exporter::new(&state.storage)?;

    // For API, we always export as JSON and return directly
    let backup_data = exporter.export_tenant(&tenant_external_id, &options).await?;

    // Serialize to JSON
    let json_data = serde_json::to_string_pretty(&backup_data)
        .map_err(|e| AppError::Internal(format!("Serialization failed: {}", e)))?;

    let content_type = match format {
        ExportFormat::Json => "application/json",
        ExportFormat::Yaml => "application/x-yaml",
        ExportFormat::Zip => "application/json", // ZIP via API returns JSON metadata
    };

    let filename = format!(
        "backup-{}-{}.json",
        tenant_external_id,
        chrono::Utc::now().format("%Y%m%d-%H%M%S")
    );

    Ok(Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, content_type)
        .header(
            header::CONTENT_DISPOSITION,
            format!("attachment; filename=\"{}\"", filename),
        )
        .body(Body::from(json_data))
        .unwrap())
}

/// POST /api/v1/tenants/:tenant/backup/import
pub async fn import_backup(
    State(state): State<Arc<AppState>>,
    Path(tenant_external_id): Path<String>,
    mut multipart: Multipart,
) -> AppResult<Json<ImportStats>> {
    let mut backup_data: Option<String> = None;
    let mut target_tenant: Option<String> = Some(tenant_external_id.clone());
    let mut conflict_resolution = ConflictResolution::Skip;
    let mut dry_run = false;
    let mut namespaces: Option<Vec<String>> = None;

    // Process multipart form
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| AppError::Validation(format!("Failed to read multipart: {}", e)))?
    {
        let name = field.name().unwrap_or("").to_string();

        match name.as_str() {
            "file" => {
                let data = field
                    .text()
                    .await
                    .map_err(|e| AppError::Validation(format!("Failed to read file: {}", e)))?;
                backup_data = Some(data);
            }
            "target_tenant" => {
                let value = field.text().await.unwrap_or_default();

                if !value.is_empty() {
                    target_tenant = Some(value);
                }
            }
            "conflict_resolution" => {
                let value = field.text().await.unwrap_or_default();

                if !value.is_empty() {
                    conflict_resolution = value
                        .parse()
                        .map_err(|e: String| AppError::Validation(e))?;
                }
            }
            "dry_run" => {
                let value = field.text().await.unwrap_or_default();
                dry_run = value == "true" || value == "1";
            }
            "namespaces" => {
                let value = field.text().await.unwrap_or_default();

                if !value.is_empty() {
                    namespaces = Some(
                        value
                            .split(',')
                            .map(|s| s.trim().to_string())
                            .filter(|s| !s.is_empty())
                            .collect(),
                    );
                }
            }
            _ => {}
        }
    }

    let backup_json = backup_data
        .ok_or_else(|| AppError::Validation("Missing backup file".to_string()))?;

    // Parse backup data
    let backup: crate::backup::BackupData = serde_json::from_str(&backup_json)
        .map_err(|e| AppError::Validation(format!("Invalid backup format: {}", e)))?;

    let options = ImportOptions {
        conflict_resolution,
        dry_run,
        collections: None,
        namespaces,
    };

    let importer = BackupImporter::new(&state.storage)?;

    let stats = importer
        .import(&backup, target_tenant.as_deref(), &options, &[])
        .await?;

    Ok(Json(stats))
}

/// POST /api/v1/tenants/:tenant/backup/validate
pub async fn validate_backup(
    State(state): State<Arc<AppState>>,
    Path(_tenant_external_id): Path<String>,
    mut multipart: Multipart,
) -> AppResult<Json<ValidationResult>> {
    let mut backup_data: Option<String> = None;

    // Process multipart form
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| AppError::Validation(format!("Failed to read multipart: {}", e)))?
    {
        let name = field.name().unwrap_or("").to_string();

        if name == "file" {
            let data = field
                .text()
                .await
                .map_err(|e| AppError::Validation(format!("Failed to read file: {}", e)))?;
            backup_data = Some(data);
        }
    }

    let backup_json = backup_data
        .ok_or_else(|| AppError::Validation("Missing backup file".to_string()))?;

    // Parse backup data
    let backup: crate::backup::BackupData = serde_json::from_str(&backup_json)
        .map_err(|e| AppError::Validation(format!("Invalid backup format: {}", e)))?;

    let importer = BackupImporter::new(&state.storage)?;
    let result = importer.validate(&backup)?;

    Ok(Json(result))
}
