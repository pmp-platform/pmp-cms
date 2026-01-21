use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::domain::{Attachment, AttachmentType};

// ============================================
// AttachmentType DTOs
// ============================================

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateAttachmentTypeRequest {
    /// Attachment type name
    pub name: String,
    /// Optional external ID
    pub external_id: Option<String>,
    /// Optional description
    pub description: Option<String>,
    /// Storage backend ID
    pub storage_id: Option<String>,
    /// Allowed MIME types (e.g., ["image/*", "application/pdf"])
    pub allowed_mime_types: Option<Vec<String>>,
    /// Maximum file size in bytes (0 = unlimited)
    pub max_file_size: Option<u64>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateAttachmentTypeRequest {
    /// New name
    pub name: Option<String>,
    /// New external ID
    pub external_id: Option<String>,
    /// New description
    pub description: Option<String>,
    /// New storage backend ID
    pub storage_id: Option<String>,
    /// New allowed MIME types
    pub allowed_mime_types: Option<Vec<String>>,
    /// New maximum file size
    pub max_file_size: Option<u64>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AttachmentTypeResponse {
    /// Unique identifier
    pub id: Uuid,
    /// External identifier
    pub external_id: String,
    /// Attachment type name
    pub name: String,
    /// Optional description
    pub description: Option<String>,
    /// Storage backend ID
    pub storage_id: Option<String>,
    /// Allowed MIME types
    pub allowed_mime_types: Vec<String>,
    /// Maximum file size in bytes
    pub max_file_size: u64,
    /// Human-readable max file size
    pub max_file_size_display: String,
    /// Creation timestamp
    pub created_at: DateTime<Utc>,
    /// Last update timestamp
    pub updated_at: DateTime<Utc>,
}

impl From<AttachmentType> for AttachmentTypeResponse {
    fn from(at: AttachmentType) -> Self {
        Self {
            id: at.id,
            external_id: at.external_id,
            name: at.name,
            description: at.description,
            storage_id: at.storage_id,
            allowed_mime_types: at.allowed_mime_types,
            max_file_size: at.max_file_size,
            max_file_size_display: format_file_size(at.max_file_size),
            created_at: at.created_at,
            updated_at: at.updated_at,
        }
    }
}

// ============================================
// Attachment DTOs
// ============================================

#[derive(Debug, Serialize, ToSchema)]
pub struct AttachmentResponse {
    /// Unique identifier
    pub id: Uuid,
    /// External identifier
    pub external_id: String,
    /// Attachment type ID
    pub attachment_type_id: Uuid,
    /// Namespace IDs
    pub namespace_ids: Vec<Uuid>,
    /// Original filename
    pub filename: String,
    /// MIME type
    pub mime_type: String,
    /// File size in bytes
    pub size: u64,
    /// Human-readable file size
    pub size_display: String,
    /// Download URL
    pub download_url: String,
    /// Optional metadata
    pub metadata: serde_json::Value,
    /// Creation timestamp
    pub created_at: DateTime<Utc>,
    /// Last update timestamp
    pub updated_at: DateTime<Utc>,
}

impl AttachmentResponse {
    pub fn from_attachment(attachment: Attachment, tenant: &str) -> Self {
        let download_url = format!(
            "/api/v1/tenants/{}/attachments/{}/download",
            tenant, attachment.id
        );

        Self {
            id: attachment.id,
            external_id: attachment.external_id,
            attachment_type_id: attachment.attachment_type_id,
            namespace_ids: attachment.namespace_ids,
            filename: attachment.filename,
            mime_type: attachment.mime_type,
            size: attachment.size,
            size_display: format_file_size(attachment.size),
            download_url,
            metadata: attachment.metadata,
            created_at: attachment.created_at,
            updated_at: attachment.updated_at,
        }
    }
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateAttachmentRequest {
    /// New external ID
    pub external_id: Option<String>,
    /// New namespace IDs or external_ids
    pub namespace_ids: Option<Vec<String>>,
    /// New metadata
    pub metadata: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct AttachmentListParams {
    /// Page number (1-indexed)
    pub page: Option<usize>,
    /// Items per page (max 100)
    pub per_page: Option<usize>,
    /// Filter by attachment type ID
    pub attachment_type_id: Option<Uuid>,
    /// Filter by MIME type prefix (e.g., "image/")
    pub mime_type: Option<String>,
    /// Filter by namespace ID (UUID)
    pub namespace_id: Option<Uuid>,
    /// Filter by namespace external ID
    pub namespace: Option<String>,
}

impl AttachmentListParams {
    pub fn limit(&self) -> usize {
        self.per_page.unwrap_or(20).min(100)
    }

    pub fn offset(&self) -> usize {
        let page = self.page.unwrap_or(1).max(1);
        (page - 1) * self.limit()
    }
}

// ============================================
// Helper Functions
// ============================================

fn format_file_size(bytes: u64) -> String {
    if bytes == 0 {
        return "Unlimited".to_string();
    }

    const KB: u64 = 1024;
    const MB: u64 = KB * 1024;
    const GB: u64 = MB * 1024;

    if bytes >= GB {
        format!("{:.2} GB", bytes as f64 / GB as f64)
    } else if bytes >= MB {
        format!("{:.2} MB", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{:.2} KB", bytes as f64 / KB as f64)
    } else {
        format!("{} bytes", bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_file_size() {
        assert_eq!(format_file_size(0), "Unlimited");
        assert_eq!(format_file_size(500), "500 bytes");
        assert_eq!(format_file_size(1024), "1.00 KB");
        assert_eq!(format_file_size(1024 * 1024), "1.00 MB");
        assert_eq!(format_file_size(1024 * 1024 * 1024), "1.00 GB");
    }
}
