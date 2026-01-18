use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::domain::User;

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateUserRequest {
    /// User email address
    pub email: String,
    /// Password (will be hashed)
    pub password: String,
    /// Display name
    pub name: String,
    /// Optional external ID
    pub external_id: Option<String>,
    /// Role IDs to assign
    pub role_ids: Option<Vec<Uuid>>,
    /// Group IDs to assign
    pub group_ids: Option<Vec<Uuid>>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateUserRequest {
    /// New email address
    pub email: Option<String>,
    /// New password
    pub password: Option<String>,
    /// New display name
    pub name: Option<String>,
    /// New external ID
    pub external_id: Option<String>,
    /// New role IDs
    pub role_ids: Option<Vec<Uuid>>,
    /// New group IDs
    pub group_ids: Option<Vec<Uuid>>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct UserResponse {
    /// Unique identifier
    pub id: Uuid,
    /// External identifier
    pub external_id: String,
    /// Email address
    pub email: String,
    /// Display name
    pub name: String,
    /// Assigned role IDs
    pub role_ids: Vec<Uuid>,
    /// Assigned group IDs
    pub group_ids: Vec<Uuid>,
    /// Creation timestamp
    pub created_at: DateTime<Utc>,
    /// Last update timestamp
    pub updated_at: DateTime<Utc>,
}

impl From<User> for UserResponse {
    fn from(user: User) -> Self {
        Self {
            id: user.id,
            external_id: user.external_id,
            email: user.email,
            name: user.name,
            role_ids: user.role_ids,
            group_ids: user.group_ids,
            created_at: user.created_at,
            updated_at: user.updated_at,
        }
    }
}
