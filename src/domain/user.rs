use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub external_id: String,
    pub email: String,
    pub password_hash: String,
    pub name: String,
    pub role_ids: Vec<Uuid>,
    pub group_ids: Vec<Uuid>,
    pub storage_id: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl User {
    pub fn new(tenant_id: Uuid, email: String, password_hash: String, name: String) -> Self {
        let id = Uuid::new_v4();
        let now = Utc::now();
        Self {
            id,
            tenant_id,
            external_id: id.to_string(),
            email,
            password_hash,
            name,
            role_ids: Vec::new(),
            group_ids: Vec::new(),
            storage_id: None,
            created_at: now,
            updated_at: now,
        }
    }

    pub fn collection_name() -> &'static str {
        "users"
    }
}
