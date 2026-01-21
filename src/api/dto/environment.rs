use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::domain::Environment;

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct CreateEnvironmentRequest {
    /// Environment name
    pub name: String,
    /// Optional external ID
    pub external_id: Option<String>,
    /// Optional description
    pub description: Option<String>,
    /// Whether this environment's content is publicly accessible (default: false)
    pub is_public: Option<bool>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct UpdateEnvironmentRequest {
    /// New name
    pub name: Option<String>,
    /// New external ID
    pub external_id: Option<String>,
    /// New description
    pub description: Option<String>,
    /// Whether this environment's content is publicly accessible
    pub is_public: Option<bool>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct EnvironmentResponse {
    /// Unique identifier
    pub id: Uuid,
    /// External identifier
    pub external_id: String,
    /// Environment name
    pub name: String,
    /// Optional description
    pub description: Option<String>,
    /// Whether this environment's content is publicly accessible
    pub is_public: bool,
    /// Creation timestamp
    pub created_at: DateTime<Utc>,
    /// Last update timestamp
    pub updated_at: DateTime<Utc>,
}

impl From<Environment> for EnvironmentResponse {
    fn from(env: Environment) -> Self {
        Self {
            id: env.id,
            external_id: env.external_id,
            name: env.name,
            description: env.description,
            is_public: env.is_public,
            created_at: env.created_at,
            updated_at: env.updated_at,
        }
    }
}
