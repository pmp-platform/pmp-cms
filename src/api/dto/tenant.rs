use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::domain::Tenant;

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateTenantRequest {
    /// Name of the tenant
    pub name: String,
    /// Optional custom external ID (defaults to UUID)
    pub external_id: Option<String>,
    /// Optional description
    pub description: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateTenantRequest {
    /// New name for the tenant
    pub name: Option<String>,
    /// New external ID
    pub external_id: Option<String>,
    /// New description
    pub description: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct TenantResponse {
    /// Unique identifier
    pub id: Uuid,
    /// External identifier for API access
    pub external_id: String,
    /// Tenant name
    pub name: String,
    /// Optional description
    pub description: Option<String>,
    /// Creation timestamp
    pub created_at: DateTime<Utc>,
    /// Last update timestamp
    pub updated_at: DateTime<Utc>,
}

impl From<Tenant> for TenantResponse {
    fn from(tenant: Tenant) -> Self {
        Self {
            id: tenant.id,
            external_id: tenant.external_id,
            name: tenant.name,
            description: tenant.description,
            created_at: tenant.created_at,
            updated_at: tenant.updated_at,
        }
    }
}
