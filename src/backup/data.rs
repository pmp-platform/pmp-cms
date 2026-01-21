use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Export format options
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ExportFormat {
    Json,
    Yaml,
    Zip,
}

impl Default for ExportFormat {
    fn default() -> Self {
        Self::Zip
    }
}

impl std::str::FromStr for ExportFormat {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "json" => Ok(Self::Json),
            "yaml" | "yml" => Ok(Self::Yaml),
            "zip" => Ok(Self::Zip),
            _ => Err(format!("Unknown format: {}. Use json, yaml, or zip", s)),
        }
    }
}

/// Conflict resolution strategy for imports
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ConflictResolution {
    /// Skip existing records (default)
    #[default]
    Skip,
    /// Overwrite existing records
    Overwrite,
    /// Fail if any conflict found
    Fail,
}

impl std::str::FromStr for ConflictResolution {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "skip" => Ok(Self::Skip),
            "overwrite" => Ok(Self::Overwrite),
            "fail" => Ok(Self::Fail),
            _ => Err(format!(
                "Unknown conflict resolution: {}. Use skip, overwrite, or fail",
                s
            )),
        }
    }
}

/// Options for export operations
#[derive(Debug, Clone, Default)]
pub struct ExportOptions {
    /// Output format
    pub format: ExportFormat,
    /// Include binary attachment files
    pub include_attachments: bool,
    /// Include audit logs
    pub include_audit_logs: bool,
    /// Specific collections to export (None = all)
    pub collections: Option<Vec<String>>,
    /// Namespace external_ids to filter export (None = all namespaces)
    pub namespaces: Option<Vec<String>>,
    /// Force legacy V1 format instead of V2
    pub legacy_format: bool,
}

/// Options for import operations
#[derive(Debug, Clone, Default)]
pub struct ImportOptions {
    /// How to handle conflicts with existing records
    pub conflict_resolution: ConflictResolution,
    /// Preview changes without writing
    pub dry_run: bool,
    /// Specific collections to import (None = all)
    pub collections: Option<Vec<String>>,
    /// Namespace external_ids to filter import (None = all namespaces)
    pub namespaces: Option<Vec<String>>,
}

/// Backup format version enum
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BackupFormatVersion {
    /// V1: Single data/backup.json file
    V1,
    /// V2: Per-file structure with separate JSON files per record
    V2,
}

impl Default for BackupFormatVersion {
    fn default() -> Self {
        Self::V2
    }
}

impl std::fmt::Display for BackupFormatVersion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BackupFormatVersion::V1 => write!(f, "1.0"),
            BackupFormatVersion::V2 => write!(f, "2.0"),
        }
    }
}

impl std::str::FromStr for BackupFormatVersion {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "1.0" | "v1" | "V1" => Ok(Self::V1),
            "2.0" | "v2" | "V2" => Ok(Self::V2),
            _ => Err(format!("Unknown backup format version: {}", s)),
        }
    }
}

/// Backup manifest - metadata about the backup
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupManifest {
    /// Backup format version
    pub version: String,
    /// When the backup was created
    pub created_at: DateTime<Utc>,
    /// Tenant external_id
    pub tenant_external_id: String,
    /// PMP-CMS version
    pub pmp_version: String,
    /// SHA256 checksum of the data
    pub checksum: String,
    /// Summary of included collections
    pub collections: Vec<CollectionSummary>,
    /// Whether attachments are included
    pub includes_attachments: bool,
    /// Total backup size in bytes
    pub total_size: u64,
    /// Format version (V1 or V2)
    #[serde(default)]
    pub format_version: BackupFormatVersion,
    /// Namespace filter applied during export (if any)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub namespace_filter: Option<Vec<String>>,
}

/// Summary of a single collection in the backup
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CollectionSummary {
    pub name: String,
    pub count: usize,
}

/// Complete tenant export data
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TenantExport {
    pub tenant: Option<serde_json::Value>,
    #[serde(default)]
    pub environments: Vec<serde_json::Value>,
    #[serde(default)]
    pub namespaces: Vec<serde_json::Value>,
    #[serde(default)]
    pub roles: Vec<serde_json::Value>,
    #[serde(default)]
    pub user_groups: Vec<serde_json::Value>,
    #[serde(default)]
    pub users: Vec<serde_json::Value>,
    #[serde(default)]
    pub tags: Vec<serde_json::Value>,
    #[serde(default)]
    pub categories: Vec<serde_json::Value>,
    #[serde(default)]
    pub category_versions: Vec<serde_json::Value>,
    #[serde(default)]
    pub category_translations: Vec<serde_json::Value>,
    #[serde(default)]
    pub entity_types: Vec<serde_json::Value>,
    #[serde(default)]
    pub entity_type_versions: Vec<serde_json::Value>,
    #[serde(default)]
    pub entities: Vec<serde_json::Value>,
    #[serde(default)]
    pub entity_versions: Vec<serde_json::Value>,
    #[serde(default)]
    pub entity_translations: Vec<serde_json::Value>,
    #[serde(default)]
    pub workflows: Vec<serde_json::Value>,
    #[serde(default)]
    pub workflow_history: Vec<serde_json::Value>,
    #[serde(default)]
    pub attachment_types: Vec<serde_json::Value>,
    #[serde(default)]
    pub attachments: Vec<AttachmentExport>,
    #[serde(default)]
    pub api_keys: Vec<serde_json::Value>,
    #[serde(default)]
    pub webhooks: Vec<serde_json::Value>,
    #[serde(default)]
    pub webhook_deliveries: Vec<serde_json::Value>,
    #[serde(default)]
    pub views: Vec<serde_json::Value>,
    #[serde(default)]
    pub view_fields: Vec<serde_json::Value>,
    #[serde(default)]
    pub view_triggers: Vec<serde_json::Value>,
    #[serde(default)]
    pub view_outputs: Vec<serde_json::Value>,
    #[serde(default)]
    pub audit_logs: Vec<serde_json::Value>,
}

/// Attachment export with file path reference
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AttachmentExport {
    /// Attachment metadata
    pub metadata: serde_json::Value,
    /// Path to the file within the ZIP archive (if included)
    pub file_path: Option<String>,
}

/// Complete backup data container
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupData {
    pub manifest: BackupManifest,
    pub data: TenantExport,
}

/// Export operation statistics
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ExportStats {
    pub tenant_external_id: String,
    pub collections_exported: usize,
    pub records_exported: usize,
    pub attachments_exported: usize,
    pub attachment_bytes: u64,
    pub total_bytes: u64,
    pub duration_ms: u64,
}

impl std::fmt::Display for ExportStats {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "Export completed for tenant: {}", self.tenant_external_id)?;
        writeln!(f, "  Collections:  {}", self.collections_exported)?;
        writeln!(f, "  Records:      {}", self.records_exported)?;
        writeln!(f, "  Attachments:  {}", self.attachments_exported)?;

        if self.attachment_bytes > 0 {
            writeln!(f, "  Attachment Size: {} bytes", self.attachment_bytes)?;
        }

        writeln!(f, "  Total Size:   {} bytes", self.total_bytes)?;
        writeln!(f, "  Duration:     {} ms", self.duration_ms)
    }
}

/// Import operation statistics
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ImportStats {
    pub tenant_external_id: String,
    pub records_imported: usize,
    pub records_skipped: usize,
    pub records_failed: usize,
    pub attachments_imported: usize,
    pub duration_ms: u64,
    pub errors: Vec<String>,
}

impl std::fmt::Display for ImportStats {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "Import completed for tenant: {}", self.tenant_external_id)?;
        writeln!(f, "  Records Imported: {}", self.records_imported)?;
        writeln!(f, "  Records Skipped:  {}", self.records_skipped)?;
        writeln!(f, "  Records Failed:   {}", self.records_failed)?;
        writeln!(f, "  Attachments:      {}", self.attachments_imported)?;
        writeln!(f, "  Duration:         {} ms", self.duration_ms)?;

        if !self.errors.is_empty() {
            writeln!(f, "  Errors:")?;
            for err in &self.errors {
                writeln!(f, "    - {}", err)?;
            }
        }

        Ok(())
    }
}

/// Validation result for backup data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationResult {
    pub is_valid: bool,
    pub version: String,
    pub tenant_external_id: String,
    pub collections_count: usize,
    pub records_count: usize,
    pub warnings: Vec<String>,
    pub errors: Vec<String>,
}

/// Collections that can be exported/imported (in dependency order)
pub const BACKUP_COLLECTIONS: &[&str] = &[
    "tenants",
    "environments",
    "namespaces",
    "roles",
    "user_groups",
    "users",
    "tags",
    "categories",
    "category_versions",
    "category_translations",
    "entity_types",
    "entity_type_versions",
    "entities",
    "entity_versions",
    "entity_translations",
    "workflows",
    "workflow_history",
    "attachment_types",
    "attachments",
    "api_keys",
    "webhooks",
    "webhook_deliveries",
    "views",
    "view_fields",
    "view_triggers",
    "view_outputs",
    "audit_logs",
];

/// Current backup format version
pub const BACKUP_VERSION: &str = "2.0";
