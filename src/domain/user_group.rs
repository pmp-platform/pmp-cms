use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserGroup {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub external_id: String,
    pub name: String,
    pub description: Option<String>,
    /// Parent group ID for hierarchy support
    pub parent_id: Option<Uuid>,
    pub role_ids: Vec<Uuid>,
    pub storage_id: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl UserGroup {
    pub fn new(tenant_id: Uuid, name: String) -> Self {
        let id = Uuid::new_v4();
        let now = Utc::now();
        Self {
            id,
            tenant_id,
            external_id: id.to_string(),
            name,
            description: None,
            parent_id: None,
            role_ids: Vec::new(),
            storage_id: None,
            created_at: now,
            updated_at: now,
        }
    }

    pub fn collection_name() -> &'static str {
        "user_groups"
    }

    /// Check if this group is a root group (no parent)
    pub fn is_root(&self) -> bool {
        self.parent_id.is_none()
    }
}
