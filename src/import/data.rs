use serde::Deserialize;

use crate::domain::{EntityStatus, FormSchema, Permission, RelationType};

/// Root import data structure
#[derive(Debug, Deserialize, Default)]
pub struct ImportData {
    #[serde(default)]
    pub tenants: Vec<TenantImport>,
}

/// Tenant with all nested resources
#[derive(Debug, Deserialize)]
pub struct TenantImport {
    pub external_id: String,
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,

    #[serde(default)]
    pub environments: Vec<EnvironmentImport>,
    #[serde(default)]
    pub roles: Vec<RoleImport>,
    #[serde(default)]
    pub groups: Vec<UserGroupImport>,
    #[serde(default)]
    pub users: Vec<UserImport>,
    #[serde(default)]
    pub tags: Vec<TagImport>,
    #[serde(default)]
    pub categories: Vec<CategoryImport>,
    #[serde(default)]
    pub entity_types: Vec<EntityTypeImport>,
    #[serde(default)]
    pub entities: Vec<EntityImport>,
}

#[derive(Debug, Deserialize)]
pub struct EnvironmentImport {
    pub external_id: String,
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct RoleImport {
    pub external_id: String,
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub permissions: Vec<ResourcePermissionsImport>,
}

#[derive(Debug, Deserialize)]
pub struct ResourcePermissionsImport {
    pub resource: String,
    pub permissions: Vec<Permission>,
}

#[derive(Debug, Deserialize)]
pub struct UserGroupImport {
    pub external_id: String,
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    /// Role external_ids
    #[serde(default)]
    pub roles: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct UserImport {
    pub external_id: String,
    pub email: String,
    pub password: String,
    pub name: String,
    /// Role external_ids
    #[serde(default)]
    pub roles: Vec<String>,
    /// Group external_ids
    #[serde(default)]
    pub groups: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct TagImport {
    pub external_id: String,
    pub name: String,
}

/// Versioned category import
#[derive(Debug, Deserialize)]
pub struct CategoryImport {
    pub external_id: String,
    pub name: String,
    #[serde(default)]
    pub slug: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    /// Parent category external_id
    #[serde(default)]
    pub parent: Option<String>,
    /// Environment external_ids
    #[serde(default)]
    pub environments: Vec<String>,
}

/// Relation import structure
#[derive(Debug, Deserialize)]
pub struct RelationImport {
    pub name: String,
    /// Target entity type external_id
    pub target: String,
    #[serde(rename = "type")]
    pub relation_type: RelationType,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub inverse_name: Option<String>,
    #[serde(default)]
    pub cascade_delete: Option<bool>,
}

/// Versioned entity type import
#[derive(Debug, Deserialize)]
pub struct EntityTypeImport {
    pub external_id: String,
    pub name: String,
    #[serde(default)]
    pub slug: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    pub schema: serde_json::Value,
    #[serde(default)]
    pub form_schema: Option<FormSchema>,
    #[serde(default)]
    pub relations: Vec<RelationImport>,
    /// Environment external_ids
    #[serde(default)]
    pub environments: Vec<String>,
}

/// Versioned entity import
#[derive(Debug, Deserialize)]
pub struct EntityImport {
    pub external_id: String,
    /// EntityType external_id
    pub entity_type: String,
    pub data: serde_json::Value,
    #[serde(default)]
    pub status: Option<EntityStatus>,
    /// Category external_ids
    #[serde(default)]
    pub categories: Vec<String>,
    /// Tag external_ids
    #[serde(default)]
    pub tags: Vec<String>,
    /// Environment external_ids
    #[serde(default)]
    pub environments: Vec<String>,
    /// Author user external_id
    #[serde(default)]
    pub author: Option<String>,
}
