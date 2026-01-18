use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Base Category entity - holds identity and tenant association
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Category {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub external_id: String,
    pub storage_id: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Category {
    pub fn new(tenant_id: Uuid) -> Self {
        let id = Uuid::new_v4();
        let now = Utc::now();
        Self {
            id,
            tenant_id,
            external_id: id.to_string(),
            storage_id: None,
            created_at: now,
            updated_at: now,
        }
    }

    pub fn collection_name() -> &'static str {
        "categories"
    }
}

/// Version-specific Category data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CategoryVersion {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub category_id: Uuid,
    pub version: u32,
    pub name: String,
    pub slug: String,
    pub description: Option<String>,
    pub parent_id: Option<Uuid>,
    pub environment_ids: Vec<Uuid>,
    pub created_at: DateTime<Utc>,
    pub created_by: Option<Uuid>,
}

impl CategoryVersion {
    pub fn new(
        tenant_id: Uuid,
        category_id: Uuid,
        version: u32,
        name: String,
        slug: String,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            tenant_id,
            category_id,
            version,
            name,
            slug,
            description: None,
            parent_id: None,
            environment_ids: Vec::new(),
            created_at: Utc::now(),
            created_by: None,
        }
    }

    pub fn collection_name() -> &'static str {
        "category_versions"
    }
}
