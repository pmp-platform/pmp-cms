use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::domain::Tag;

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateTagRequest {
    /// Tag name
    pub name: String,
    /// Optional external ID
    pub external_id: Option<String>,
}

/// Query parameters for tag autocomplete
#[derive(Debug, Deserialize, ToSchema)]
pub struct TagAutocompleteParams {
    /// Search query (prefix match on name)
    pub q: String,
    /// Maximum number of results (default: 10, max: 50)
    pub limit: Option<usize>,
}

impl TagAutocompleteParams {
    pub fn limit(&self) -> usize {
        self.limit.unwrap_or(10).min(50)
    }
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateTagRequest {
    /// New tag name
    pub name: Option<String>,
    /// New external ID
    pub external_id: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct TagResponse {
    /// Unique identifier
    pub id: Uuid,
    /// External identifier
    pub external_id: String,
    /// Tag name
    pub name: String,
    /// Creation timestamp
    pub created_at: DateTime<Utc>,
    /// Last update timestamp
    pub updated_at: DateTime<Utc>,
}

impl From<Tag> for TagResponse {
    fn from(tag: Tag) -> Self {
        Self {
            id: tag.id,
            external_id: tag.external_id,
            name: tag.name,
            created_at: tag.created_at,
            updated_at: tag.updated_at,
        }
    }
}
