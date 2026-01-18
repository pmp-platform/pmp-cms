use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::domain::UserGroup;

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateUserGroupRequest {
    /// Group name
    pub name: String,
    /// Optional external ID
    pub external_id: Option<String>,
    /// Optional description
    pub description: Option<String>,
    /// Parent group ID for hierarchy
    pub parent_id: Option<Uuid>,
    /// Role IDs to assign
    pub role_ids: Option<Vec<Uuid>>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateUserGroupRequest {
    /// New group name
    pub name: Option<String>,
    /// New external ID
    pub external_id: Option<String>,
    /// New description
    pub description: Option<String>,
    /// Parent group ID for hierarchy (null to make root)
    pub parent_id: Option<Uuid>,
    /// New role IDs
    pub role_ids: Option<Vec<Uuid>>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct UserGroupResponse {
    /// Unique identifier
    pub id: Uuid,
    /// External identifier
    pub external_id: String,
    /// Group name
    pub name: String,
    /// Optional description
    pub description: Option<String>,
    /// Parent group ID for hierarchy
    pub parent_id: Option<Uuid>,
    /// Assigned role IDs
    pub role_ids: Vec<Uuid>,
    /// Creation timestamp
    pub created_at: DateTime<Utc>,
    /// Last update timestamp
    pub updated_at: DateTime<Utc>,
}

impl From<UserGroup> for UserGroupResponse {
    fn from(group: UserGroup) -> Self {
        Self {
            id: group.id,
            external_id: group.external_id,
            name: group.name,
            description: group.description,
            parent_id: group.parent_id,
            role_ids: group.role_ids,
            created_at: group.created_at,
            updated_at: group.updated_at,
        }
    }
}
