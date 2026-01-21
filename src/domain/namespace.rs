use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Namespace - organizes Entities, Attachments, and Views into logical groups
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Namespace {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub external_id: String,
    pub name: String,
    pub description: Option<String>,
    pub storage_id: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Namespace {
    pub fn new(tenant_id: Uuid, name: String) -> Self {
        let id = Uuid::new_v4();
        let now = Utc::now();

        Self {
            id,
            tenant_id,
            external_id: id.to_string(),
            name,
            description: None,
            storage_id: None,
            created_at: now,
            updated_at: now,
        }
    }

    pub fn collection_name() -> &'static str {
        "namespaces"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_namespace_new() {
        let tenant_id = Uuid::new_v4();
        let ns = Namespace::new(tenant_id, "Content".to_string());

        assert_eq!(ns.tenant_id, tenant_id);
        assert_eq!(ns.name, "Content");
        assert!(ns.description.is_none());
        assert!(ns.storage_id.is_none());
        assert!(!ns.external_id.is_empty());
    }

    #[test]
    fn test_collection_name() {
        assert_eq!(Namespace::collection_name(), "namespaces");
    }
}
