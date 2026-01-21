use std::collections::HashMap;
use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;

use sha2::{Digest, Sha256};
use zip::write::SimpleFileOptions;
use zip::{ZipArchive, ZipWriter};

use super::data::{BackupData, BackupFormatVersion, BackupManifest};
use crate::error::{AppError, AppResult};

/// ZIP archive constants
const MANIFEST_PATH: &str = "manifest.json";
const DATA_PATH: &str = "data/backup.json";
const ATTACHMENTS_DIR: &str = "attachments";

/// V2 format directory structure
const V2_TENANT_PATH: &str = "tenant.json";
const V2_ENVIRONMENTS_DIR: &str = "environments";
const V2_NAMESPACES_DIR: &str = "namespaces";
const V2_ROLES_DIR: &str = "roles";
const V2_USERS_DIR: &str = "users";
const V2_USER_GROUPS_DIR: &str = "user-groups";
const V2_TAGS_DIR: &str = "tags";
const V2_CATEGORIES_DIR: &str = "categories";
const V2_ENTITY_TYPES_DIR: &str = "entity-types";
const V2_ENTITIES_DIR: &str = "entities";
const V2_VIEWS_DIR: &str = "views";
const V2_WORKFLOWS_DIR: &str = "workflows";
const V2_ATTACHMENT_TYPES_DIR: &str = "attachment-types";
const V2_ATTACHMENTS_META_DIR: &str = "attachments/metadata";
const V2_ATTACHMENTS_FILES_DIR: &str = "attachments/files";

/// Write backup data to a ZIP archive
pub fn write_zip_archive(
    path: &Path,
    manifest: &BackupManifest,
    data: &serde_json::Value,
    attachments: &[(String, Vec<u8>)],
) -> AppResult<u64> {
    let file = File::create(path).map_err(|e| {
        AppError::Storage(format!("Failed to create backup file: {}", e))
    })?;

    let mut zip = ZipWriter::new(file);
    let options = SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .compression_level(Some(6));

    // Write manifest
    let manifest_json = serde_json::to_string_pretty(manifest).map_err(|e| {
        AppError::Storage(format!("Failed to serialize manifest: {}", e))
    })?;
    write_zip_entry(&mut zip, MANIFEST_PATH, manifest_json.as_bytes(), options)?;

    // Write data
    let data_json = serde_json::to_string_pretty(data).map_err(|e| {
        AppError::Storage(format!("Failed to serialize data: {}", e))
    })?;
    write_zip_entry(&mut zip, DATA_PATH, data_json.as_bytes(), options)?;

    // Write attachments
    for (file_path, content) in attachments {
        let archive_path = format!("{}/{}", ATTACHMENTS_DIR, file_path);
        write_zip_entry(&mut zip, &archive_path, content, options)?;
    }

    zip.finish().map_err(|e| {
        AppError::Storage(format!("Failed to finalize ZIP archive: {}", e))
    })?;

    // Get final file size
    let metadata = std::fs::metadata(path).map_err(|e| {
        AppError::Storage(format!("Failed to get file metadata: {}", e))
    })?;

    Ok(metadata.len())
}

/// Helper to write a single entry to ZIP
fn write_zip_entry(
    zip: &mut ZipWriter<File>,
    path: &str,
    content: &[u8],
    options: SimpleFileOptions,
) -> AppResult<()> {
    zip.start_file(path, options).map_err(|e| {
        AppError::Storage(format!("Failed to start ZIP entry {}: {}", path, e))
    })?;

    zip.write_all(content).map_err(|e| {
        AppError::Storage(format!("Failed to write ZIP entry {}: {}", path, e))
    })?;

    Ok(())
}

/// Read backup data from a ZIP archive
pub fn read_zip_archive(path: &Path) -> AppResult<(BackupData, Vec<(String, Vec<u8>)>)> {
    let file = File::open(path).map_err(|e| {
        AppError::Storage(format!("Failed to open backup file: {}", e))
    })?;

    let mut archive = ZipArchive::new(file).map_err(|e| {
        AppError::Storage(format!("Failed to read ZIP archive: {}", e))
    })?;

    // Read manifest
    let manifest: BackupManifest = {
        let mut entry = archive.by_name(MANIFEST_PATH).map_err(|e| {
            AppError::Storage(format!("Missing manifest in backup: {}", e))
        })?;
        let mut content = String::new();
        entry.read_to_string(&mut content).map_err(|e| {
            AppError::Storage(format!("Failed to read manifest: {}", e))
        })?;
        serde_json::from_str(&content).map_err(|e| {
            AppError::Storage(format!("Invalid manifest format: {}", e))
        })?
    };

    // Read data
    let data = {
        let mut entry = archive.by_name(DATA_PATH).map_err(|e| {
            AppError::Storage(format!("Missing data in backup: {}", e))
        })?;
        let mut content = String::new();
        entry.read_to_string(&mut content).map_err(|e| {
            AppError::Storage(format!("Failed to read data: {}", e))
        })?;
        serde_json::from_str(&content).map_err(|e| {
            AppError::Storage(format!("Invalid data format: {}", e))
        })?
    };

    // Read attachments
    let mut attachments = Vec::new();
    let attachment_prefix = format!("{}/", ATTACHMENTS_DIR);

    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| {
            AppError::Storage(format!("Failed to read archive entry: {}", e))
        })?;

        let name = entry.name().to_string();

        if name.starts_with(&attachment_prefix) && !entry.is_dir() {
            let relative_path = name.strip_prefix(&attachment_prefix).unwrap().to_string();
            let mut content = Vec::new();
            entry.read_to_end(&mut content).map_err(|e| {
                AppError::Storage(format!("Failed to read attachment {}: {}", name, e))
            })?;
            attachments.push((relative_path, content));
        }
    }

    let backup_data = BackupData { manifest, data };

    Ok((backup_data, attachments))
}

/// Detect the format version of a ZIP archive
pub fn detect_zip_format_version(path: &Path) -> AppResult<BackupFormatVersion> {
    let file = File::open(path).map_err(|e| {
        AppError::Storage(format!("Failed to open backup file: {}", e))
    })?;

    let mut archive = ZipArchive::new(file).map_err(|e| {
        AppError::Storage(format!("Failed to read ZIP archive: {}", e))
    })?;

    // V1 has data/backup.json, V2 has tenant.json at root
    for i in 0..archive.len() {
        if let Ok(entry) = archive.by_index(i) {
            let name = entry.name();

            if name == DATA_PATH {
                return Ok(BackupFormatVersion::V1);
            }

            if name == V2_TENANT_PATH {
                return Ok(BackupFormatVersion::V2);
            }
        }
    }

    // Default to V1 for backward compatibility
    Ok(BackupFormatVersion::V1)
}

/// Write backup data to a ZIP archive in V2 per-file format
pub fn write_zip_archive_v2(
    path: &Path,
    manifest: &BackupManifest,
    data: &super::data::TenantExport,
    attachments: &[(String, Vec<u8>)],
) -> AppResult<u64> {
    let file = File::create(path).map_err(|e| {
        AppError::Storage(format!("Failed to create backup file: {}", e))
    })?;

    let mut zip = ZipWriter::new(file);
    let options = SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .compression_level(Some(6));

    // Write manifest
    let manifest_json = serde_json::to_string_pretty(manifest).map_err(|e| {
        AppError::Storage(format!("Failed to serialize manifest: {}", e))
    })?;
    write_zip_entry(&mut zip, MANIFEST_PATH, manifest_json.as_bytes(), options)?;

    // Write tenant
    if let Some(ref tenant) = data.tenant {
        let tenant_json = serde_json::to_string_pretty(tenant).map_err(|e| {
            AppError::Storage(format!("Failed to serialize tenant: {}", e))
        })?;
        write_zip_entry(&mut zip, V2_TENANT_PATH, tenant_json.as_bytes(), options)?;
    }

    // Write per-record files for each collection
    write_v2_collection(&mut zip, V2_ENVIRONMENTS_DIR, &data.environments, options)?;
    write_v2_collection(&mut zip, V2_NAMESPACES_DIR, &data.namespaces, options)?;
    write_v2_collection(&mut zip, V2_ROLES_DIR, &data.roles, options)?;
    write_v2_collection(&mut zip, V2_USER_GROUPS_DIR, &data.user_groups, options)?;
    write_v2_collection(&mut zip, V2_USERS_DIR, &data.users, options)?;
    write_v2_collection(&mut zip, V2_TAGS_DIR, &data.tags, options)?;
    write_v2_collection(&mut zip, V2_CATEGORIES_DIR, &data.categories, options)?;
    write_v2_collection(&mut zip, V2_ENTITY_TYPES_DIR, &data.entity_types, options)?;
    write_v2_collection(&mut zip, V2_ENTITIES_DIR, &data.entities, options)?;
    write_v2_collection(&mut zip, V2_VIEWS_DIR, &data.views, options)?;
    write_v2_collection(&mut zip, V2_WORKFLOWS_DIR, &data.workflows, options)?;
    write_v2_collection(&mut zip, V2_ATTACHMENT_TYPES_DIR, &data.attachment_types, options)?;

    // Write attachment metadata
    for attachment_export in &data.attachments {
        let ext_id = get_external_id(&attachment_export.metadata);
        let meta_path = format!("{}/{}.json", V2_ATTACHMENTS_META_DIR, ext_id);
        let meta_json = serde_json::to_string_pretty(&attachment_export.metadata).map_err(|e| {
            AppError::Storage(format!("Failed to serialize attachment metadata: {}", e))
        })?;
        write_zip_entry(&mut zip, &meta_path, meta_json.as_bytes(), options)?;
    }

    // Write attachment files
    for (file_path, content) in attachments {
        let archive_path = format!("{}/{}", V2_ATTACHMENTS_FILES_DIR, file_path);
        write_zip_entry(&mut zip, &archive_path, content, options)?;
    }

    zip.finish().map_err(|e| {
        AppError::Storage(format!("Failed to finalize ZIP archive: {}", e))
    })?;

    // Get final file size
    let metadata = std::fs::metadata(path).map_err(|e| {
        AppError::Storage(format!("Failed to get file metadata: {}", e))
    })?;

    Ok(metadata.len())
}

/// Write a collection of records as individual files
fn write_v2_collection(
    zip: &mut ZipWriter<File>,
    dir: &str,
    records: &[serde_json::Value],
    options: SimpleFileOptions,
) -> AppResult<()> {
    for record in records {
        let ext_id = get_external_id(record);
        let file_path = format!("{}/{}.json", dir, ext_id);
        let json = serde_json::to_string_pretty(record).map_err(|e| {
            AppError::Storage(format!("Failed to serialize record: {}", e))
        })?;
        write_zip_entry(zip, &file_path, json.as_bytes(), options)?;
    }

    Ok(())
}

/// Extract external_id from a record, falling back to id
fn get_external_id(record: &serde_json::Value) -> String {
    record
        .get("external_id")
        .and_then(|v| v.as_str())
        .or_else(|| record.get("id").and_then(|v| v.as_str()))
        .unwrap_or("unknown")
        .to_string()
}

/// Read backup data from a ZIP archive in V2 per-file format
pub fn read_zip_archive_v2(path: &Path) -> AppResult<(BackupData, Vec<(String, Vec<u8>)>)> {
    let file = File::open(path).map_err(|e| {
        AppError::Storage(format!("Failed to open backup file: {}", e))
    })?;

    let mut archive = ZipArchive::new(file).map_err(|e| {
        AppError::Storage(format!("Failed to read ZIP archive: {}", e))
    })?;

    // Read manifest
    let manifest: BackupManifest = {
        let mut entry = archive.by_name(MANIFEST_PATH).map_err(|e| {
            AppError::Storage(format!("Missing manifest in backup: {}", e))
        })?;
        let mut content = String::new();
        entry.read_to_string(&mut content).map_err(|e| {
            AppError::Storage(format!("Failed to read manifest: {}", e))
        })?;
        serde_json::from_str(&content).map_err(|e| {
            AppError::Storage(format!("Invalid manifest format: {}", e))
        })?
    };

    // Collect all files by directory
    let mut files_by_dir: HashMap<String, Vec<serde_json::Value>> = HashMap::new();
    let mut tenant: Option<serde_json::Value> = None;
    let mut attachments = Vec::new();
    let mut attachment_meta: Vec<serde_json::Value> = Vec::new();

    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| {
            AppError::Storage(format!("Failed to read archive entry: {}", e))
        })?;

        let name = entry.name().to_string();

        if entry.is_dir() {
            continue;
        }

        // Tenant file
        if name == V2_TENANT_PATH {
            let mut content = String::new();
            entry.read_to_string(&mut content).map_err(|e| {
                AppError::Storage(format!("Failed to read tenant: {}", e))
            })?;
            tenant = Some(serde_json::from_str(&content).map_err(|e| {
                AppError::Storage(format!("Invalid tenant format: {}", e))
            })?);
            continue;
        }

        // Attachment files
        let files_prefix = format!("{}/", V2_ATTACHMENTS_FILES_DIR);

        if name.starts_with(&files_prefix) {
            let relative_path = name.strip_prefix(&files_prefix).unwrap().to_string();
            let mut content = Vec::new();
            entry.read_to_end(&mut content).map_err(|e| {
                AppError::Storage(format!("Failed to read attachment {}: {}", name, e))
            })?;
            attachments.push((relative_path, content));
            continue;
        }

        // Attachment metadata
        let meta_prefix = format!("{}/", V2_ATTACHMENTS_META_DIR);

        if name.starts_with(&meta_prefix) && name.ends_with(".json") {
            let mut content = String::new();
            entry.read_to_string(&mut content).map_err(|e| {
                AppError::Storage(format!("Failed to read attachment metadata: {}", e))
            })?;
            let value: serde_json::Value = serde_json::from_str(&content).map_err(|e| {
                AppError::Storage(format!("Invalid attachment metadata: {}", e))
            })?;
            attachment_meta.push(value);
            continue;
        }

        // Other collection files
        if name.ends_with(".json") && name != MANIFEST_PATH {
            if let Some(dir) = Path::new(&name).parent().and_then(|p| p.to_str()) {
                let mut content = String::new();
                entry.read_to_string(&mut content).map_err(|e| {
                    AppError::Storage(format!("Failed to read {}: {}", name, e))
                })?;
                let value: serde_json::Value = serde_json::from_str(&content).map_err(|e| {
                    AppError::Storage(format!("Invalid JSON in {}: {}", name, e))
                })?;
                files_by_dir.entry(dir.to_string()).or_default().push(value);
            }
        }
    }

    // Build TenantExport from collected files
    let data = super::data::TenantExport {
        tenant,
        environments: files_by_dir.remove(V2_ENVIRONMENTS_DIR).unwrap_or_default(),
        namespaces: files_by_dir.remove(V2_NAMESPACES_DIR).unwrap_or_default(),
        roles: files_by_dir.remove(V2_ROLES_DIR).unwrap_or_default(),
        user_groups: files_by_dir.remove(V2_USER_GROUPS_DIR).unwrap_or_default(),
        users: files_by_dir.remove(V2_USERS_DIR).unwrap_or_default(),
        tags: files_by_dir.remove(V2_TAGS_DIR).unwrap_or_default(),
        categories: files_by_dir.remove(V2_CATEGORIES_DIR).unwrap_or_default(),
        category_versions: Vec::new(),
        category_translations: Vec::new(),
        entity_types: files_by_dir.remove(V2_ENTITY_TYPES_DIR).unwrap_or_default(),
        entity_type_versions: Vec::new(),
        entities: files_by_dir.remove(V2_ENTITIES_DIR).unwrap_or_default(),
        entity_versions: Vec::new(),
        entity_translations: Vec::new(),
        workflows: files_by_dir.remove(V2_WORKFLOWS_DIR).unwrap_or_default(),
        workflow_history: Vec::new(),
        attachment_types: files_by_dir.remove(V2_ATTACHMENT_TYPES_DIR).unwrap_or_default(),
        attachments: attachment_meta
            .into_iter()
            .map(|m| super::data::AttachmentExport {
                metadata: m,
                file_path: None,
            })
            .collect(),
        api_keys: Vec::new(),
        webhooks: Vec::new(),
        webhook_deliveries: Vec::new(),
        views: files_by_dir.remove(V2_VIEWS_DIR).unwrap_or_default(),
        view_fields: Vec::new(),
        view_triggers: Vec::new(),
        view_outputs: Vec::new(),
        audit_logs: Vec::new(),
    };

    let backup_data = BackupData { manifest, data };

    Ok((backup_data, attachments))
}

/// Write backup as JSON file
pub fn write_json_file(path: &Path, data: &BackupData) -> AppResult<u64> {
    let content = serde_json::to_string_pretty(data).map_err(|e| {
        AppError::Storage(format!("Failed to serialize backup: {}", e))
    })?;

    std::fs::write(path, &content).map_err(|e| {
        AppError::Storage(format!("Failed to write backup file: {}", e))
    })?;

    Ok(content.len() as u64)
}

/// Write backup as YAML file
pub fn write_yaml_file(path: &Path, data: &BackupData) -> AppResult<u64> {
    let content = serde_yaml::to_string(data).map_err(|e| {
        AppError::Storage(format!("Failed to serialize backup: {}", e))
    })?;

    std::fs::write(path, &content).map_err(|e| {
        AppError::Storage(format!("Failed to write backup file: {}", e))
    })?;

    Ok(content.len() as u64)
}

/// Read backup from JSON file
pub fn read_json_file(path: &Path) -> AppResult<BackupData> {
    let content = std::fs::read_to_string(path).map_err(|e| {
        AppError::Storage(format!("Failed to read backup file: {}", e))
    })?;

    serde_json::from_str(&content).map_err(|e| {
        AppError::Storage(format!("Invalid backup format: {}", e))
    })
}

/// Read backup from YAML file
pub fn read_yaml_file(path: &Path) -> AppResult<BackupData> {
    let content = std::fs::read_to_string(path).map_err(|e| {
        AppError::Storage(format!("Failed to read backup file: {}", e))
    })?;

    serde_yaml::from_str(&content).map_err(|e| {
        AppError::Storage(format!("Invalid backup format: {}", e))
    })
}

/// Calculate SHA256 checksum for data
pub fn calculate_checksum(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    hex::encode(hasher.finalize())
}

/// Detect file format from extension
pub fn detect_format(path: &Path) -> AppResult<super::data::ExportFormat> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_lowercase());

    match ext.as_deref() {
        Some("json") => Ok(super::data::ExportFormat::Json),
        Some("yaml") | Some("yml") => Ok(super::data::ExportFormat::Yaml),
        Some("zip") => Ok(super::data::ExportFormat::Zip),
        _ => Err(AppError::Validation(
            "Unknown file format. Use .json, .yaml, or .zip".to_string(),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use tempfile::TempDir;

    fn create_test_manifest() -> BackupManifest {
        BackupManifest {
            version: "1.0".to_string(),
            created_at: Utc::now(),
            tenant_external_id: "test-tenant".to_string(),
            pmp_version: "0.1.0".to_string(),
            checksum: "abc123".to_string(),
            collections: vec![],
            includes_attachments: false,
            total_size: 0,
        }
    }

    #[test]
    fn test_calculate_checksum() {
        let data = b"test data";
        let checksum = calculate_checksum(data);
        assert!(!checksum.is_empty());
        assert_eq!(checksum.len(), 64); // SHA256 hex is 64 chars
    }

    #[test]
    fn test_detect_format() {
        assert_eq!(
            detect_format(Path::new("backup.json")).unwrap(),
            super::super::data::ExportFormat::Json
        );
        assert_eq!(
            detect_format(Path::new("backup.yaml")).unwrap(),
            super::super::data::ExportFormat::Yaml
        );
        assert_eq!(
            detect_format(Path::new("backup.zip")).unwrap(),
            super::super::data::ExportFormat::Zip
        );
        assert!(detect_format(Path::new("backup.txt")).is_err());
    }

    #[test]
    fn test_json_roundtrip() {
        let temp_dir = TempDir::new().unwrap();
        let path = temp_dir.path().join("backup.json");

        let manifest = create_test_manifest();
        let data = super::super::data::TenantExport::default();
        let backup = BackupData { manifest, data };

        write_json_file(&path, &backup).unwrap();
        let loaded = read_json_file(&path).unwrap();

        assert_eq!(
            loaded.manifest.tenant_external_id,
            backup.manifest.tenant_external_id
        );
    }

    #[test]
    fn test_yaml_roundtrip() {
        let temp_dir = TempDir::new().unwrap();
        let path = temp_dir.path().join("backup.yaml");

        let manifest = create_test_manifest();
        let data = super::super::data::TenantExport::default();
        let backup = BackupData { manifest, data };

        write_yaml_file(&path, &backup).unwrap();
        let loaded = read_yaml_file(&path).unwrap();

        assert_eq!(
            loaded.manifest.tenant_external_id,
            backup.manifest.tenant_external_id
        );
    }

    #[test]
    fn test_zip_roundtrip() {
        let temp_dir = TempDir::new().unwrap();
        let path = temp_dir.path().join("backup.zip");

        let manifest = create_test_manifest();
        let data = serde_json::json!({
            "tenant": {"id": "123"},
            "environments": []
        });
        let attachments: Vec<(String, Vec<u8>)> = vec![
            ("test.txt".to_string(), b"test content".to_vec()),
        ];

        write_zip_archive(&path, &manifest, &data, &attachments).unwrap();

        let (loaded, loaded_attachments) = read_zip_archive(&path).unwrap();

        assert_eq!(
            loaded.manifest.tenant_external_id,
            manifest.tenant_external_id
        );
        assert_eq!(loaded_attachments.len(), 1);
        assert_eq!(loaded_attachments[0].0, "test.txt");
        assert_eq!(loaded_attachments[0].1, b"test content");
    }
}
