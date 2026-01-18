use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::domain::{Permission, ResourcePermissions, Role};

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateRoleRequest {
    /// Role name
    pub name: String,
    /// Optional external ID
    pub external_id: Option<String>,
    /// Optional description
    pub description: Option<String>,
    /// Resource permissions
    pub permissions: Option<Vec<ResourcePermissionsDto>>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateRoleRequest {
    /// New role name
    pub name: Option<String>,
    /// New external ID
    pub external_id: Option<String>,
    /// New description
    pub description: Option<String>,
    /// New resource permissions
    pub permissions: Option<Vec<ResourcePermissionsDto>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ResourcePermissionsDto {
    /// Resource name (e.g., "entities", "categories")
    pub resource: String,
    /// Permissions for this resource
    pub permissions: Vec<Permission>,
}

impl From<ResourcePermissionsDto> for ResourcePermissions {
    fn from(dto: ResourcePermissionsDto) -> Self {
        Self {
            resource: dto.resource,
            permissions: dto.permissions,
        }
    }
}

impl From<ResourcePermissions> for ResourcePermissionsDto {
    fn from(rp: ResourcePermissions) -> Self {
        Self {
            resource: rp.resource,
            permissions: rp.permissions,
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct RoleResponse {
    /// Unique identifier
    pub id: Uuid,
    /// External identifier
    pub external_id: String,
    /// Role name
    pub name: String,
    /// Optional description
    pub description: Option<String>,
    /// Resource permissions
    pub permissions: Vec<ResourcePermissionsDto>,
    /// Creation timestamp
    pub created_at: DateTime<Utc>,
    /// Last update timestamp
    pub updated_at: DateTime<Utc>,
}

impl From<Role> for RoleResponse {
    fn from(role: Role) -> Self {
        Self {
            id: role.id,
            external_id: role.external_id,
            name: role.name,
            description: role.description,
            permissions: role.permissions.into_iter().map(Into::into).collect(),
            created_at: role.created_at,
            updated_at: role.updated_at,
        }
    }
}
