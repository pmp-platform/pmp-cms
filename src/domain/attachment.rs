use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Attachment type configuration - defines allowed file types and constraints
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AttachmentType {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub external_id: String,
    pub name: String,
    pub description: Option<String>,
    /// Storage backend ID for this attachment type
    pub storage_id: Option<String>,
    /// Allowed MIME types (e.g., ["image/png", "image/jpeg"])
    pub allowed_mime_types: Vec<String>,
    /// Maximum file size in bytes (0 = unlimited)
    pub max_file_size: u64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub created_by: Option<Uuid>,
}

impl AttachmentType {
    pub fn new(tenant_id: Uuid, name: String) -> Self {
        let id = Uuid::new_v4();

        Self {
            id,
            tenant_id,
            external_id: id.to_string(),
            name,
            description: None,
            storage_id: None,
            allowed_mime_types: Vec::new(),
            max_file_size: 0,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            created_by: None,
        }
    }

    pub fn collection_name() -> &'static str {
        "attachment_types"
    }

    /// Check if a MIME type is allowed
    pub fn is_mime_type_allowed(&self, mime_type: &str) -> bool {
        if self.allowed_mime_types.is_empty() {
            return true;
        }

        self.allowed_mime_types
            .iter()
            .any(|allowed| Self::mime_type_matches(allowed, mime_type))
    }

    /// Check if file size is within limits
    pub fn is_file_size_allowed(&self, size: u64) -> bool {
        self.max_file_size == 0 || size <= self.max_file_size
    }

    fn mime_type_matches(pattern: &str, mime_type: &str) -> bool {
        if pattern == "*/*" {
            return true;
        }

        if pattern.ends_with("/*") {
            let prefix = &pattern[..pattern.len() - 1];
            return mime_type.starts_with(prefix);
        }

        pattern.eq_ignore_ascii_case(mime_type)
    }
}

/// Attachment - represents an uploaded file
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Attachment {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub external_id: String,
    pub attachment_type_id: Uuid,
    /// Namespace IDs this attachment belongs to
    #[serde(default)]
    pub namespace_ids: Vec<Uuid>,
    /// Original filename
    pub filename: String,
    /// MIME type of the file
    pub mime_type: String,
    /// File size in bytes
    pub size: u64,
    /// Storage path/key for the file
    pub storage_path: String,
    /// Optional metadata (dimensions, duration, etc.)
    pub metadata: serde_json::Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub created_by: Option<Uuid>,
}

impl Attachment {
    pub fn new(
        tenant_id: Uuid,
        attachment_type_id: Uuid,
        filename: String,
        mime_type: String,
        size: u64,
        storage_path: String,
    ) -> Self {
        let id = Uuid::new_v4();
        let now = Utc::now();

        Self {
            id,
            tenant_id,
            external_id: id.to_string(),
            attachment_type_id,
            namespace_ids: Vec::new(),
            filename,
            mime_type,
            size,
            storage_path,
            metadata: serde_json::Value::Object(serde_json::Map::new()),
            created_at: now,
            updated_at: now,
            created_by: None,
        }
    }

    pub fn collection_name() -> &'static str {
        "attachments"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_attachment_type_new() {
        let tenant_id = Uuid::new_v4();
        let at = AttachmentType::new(tenant_id, "Images".to_string());

        assert_eq!(at.tenant_id, tenant_id);
        assert_eq!(at.name, "Images");
        assert!(at.allowed_mime_types.is_empty());
        assert_eq!(at.max_file_size, 0);
    }

    #[test]
    fn test_mime_type_matching() {
        let tenant_id = Uuid::new_v4();
        let mut at = AttachmentType::new(tenant_id, "Images".to_string());
        at.allowed_mime_types = vec!["image/*".to_string()];

        assert!(at.is_mime_type_allowed("image/png"));
        assert!(at.is_mime_type_allowed("image/jpeg"));
        assert!(!at.is_mime_type_allowed("application/pdf"));
    }

    #[test]
    fn test_mime_type_exact_match() {
        let tenant_id = Uuid::new_v4();
        let mut at = AttachmentType::new(tenant_id, "PDFs".to_string());
        at.allowed_mime_types = vec!["application/pdf".to_string()];

        assert!(at.is_mime_type_allowed("application/pdf"));
        assert!(!at.is_mime_type_allowed("application/json"));
    }

    #[test]
    fn test_file_size_check() {
        let tenant_id = Uuid::new_v4();
        let mut at = AttachmentType::new(tenant_id, "Small Files".to_string());
        at.max_file_size = 1024 * 1024; // 1MB

        assert!(at.is_file_size_allowed(1024));
        assert!(at.is_file_size_allowed(1024 * 1024));
        assert!(!at.is_file_size_allowed(1024 * 1024 + 1));
    }

    #[test]
    fn test_unlimited_file_size() {
        let tenant_id = Uuid::new_v4();
        let at = AttachmentType::new(tenant_id, "Any Size".to_string());

        assert!(at.is_file_size_allowed(u64::MAX));
    }

    #[test]
    fn test_attachment_new() {
        let tenant_id = Uuid::new_v4();
        let type_id = Uuid::new_v4();
        let attachment = Attachment::new(
            tenant_id,
            type_id,
            "test.png".to_string(),
            "image/png".to_string(),
            1024,
            "uploads/test.png".to_string(),
        );

        assert_eq!(attachment.tenant_id, tenant_id);
        assert_eq!(attachment.attachment_type_id, type_id);
        assert_eq!(attachment.filename, "test.png");
        assert_eq!(attachment.mime_type, "image/png");
        assert_eq!(attachment.size, 1024);
    }
}
