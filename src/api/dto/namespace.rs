use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::domain::Namespace;

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateNamespaceRequest {
    /// Namespace name
    pub name: String,
    /// Optional description
    pub description: Option<String>,
    /// Optional external ID
    pub external_id: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateNamespaceRequest {
    /// New namespace name
    pub name: Option<String>,
    /// New description
    pub description: Option<String>,
    /// New external ID
    pub external_id: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct NamespaceResponse {
    /// Unique identifier
    pub id: Uuid,
    /// External identifier
    pub external_id: String,
    /// Namespace name
    pub name: String,
    /// Description
    pub description: Option<String>,
    /// Creation timestamp
    pub created_at: DateTime<Utc>,
    /// Last update timestamp
    pub updated_at: DateTime<Utc>,
}

impl From<Namespace> for NamespaceResponse {
    fn from(ns: Namespace) -> Self {
        Self {
            id: ns.id,
            external_id: ns.external_id,
            name: ns.name,
            description: ns.description,
            created_at: ns.created_at,
            updated_at: ns.updated_at,
        }
    }
}
