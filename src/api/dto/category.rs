use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::domain::{Category, CategoryVersion};

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateCategoryRequest {
    /// Category name
    pub name: String,
    /// Optional external ID
    pub external_id: Option<String>,
    /// URL-friendly slug
    pub slug: Option<String>,
    /// Optional description
    pub description: Option<String>,
    /// Parent category ID for hierarchy
    pub parent_id: Option<Uuid>,
    /// Environments where this category is available
    pub environment_ids: Option<Vec<Uuid>>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateCategoryRequest {
    /// New name
    pub name: Option<String>,
    /// New external ID
    pub external_id: Option<String>,
    /// New slug
    pub slug: Option<String>,
    /// New description
    pub description: Option<String>,
    /// New parent category ID
    pub parent_id: Option<Uuid>,
    /// New environment IDs
    pub environment_ids: Option<Vec<Uuid>>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CategoryResponse {
    /// Unique identifier
    pub id: Uuid,
    /// External identifier
    pub external_id: String,
    /// Current version number
    pub version: u32,
    /// Version UUID
    pub version_id: Uuid,
    /// Category name (may be translated if locale was requested)
    pub name: String,
    /// URL-friendly slug
    pub slug: String,
    /// Optional description (may be translated if locale was requested)
    pub description: Option<String>,
    /// Parent category ID
    pub parent_id: Option<Uuid>,
    /// Environment IDs where this version is available
    pub environment_ids: Vec<Uuid>,
    /// Creation timestamp
    pub created_at: DateTime<Utc>,
    /// Last update timestamp
    pub updated_at: DateTime<Utc>,
    /// Version creation timestamp
    pub version_created_at: DateTime<Utc>,
    /// User who created this version
    pub version_created_by: Option<Uuid>,
    /// The locale of the returned content (if translated)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locale: Option<String>,
}

impl CategoryResponse {
    pub fn from_parts(base: &Category, version: &CategoryVersion) -> Self {
        Self {
            id: base.id,
            external_id: base.external_id.clone(),
            version: version.version,
            version_id: version.id,
            name: version.name.clone(),
            slug: version.slug.clone(),
            description: version.description.clone(),
            parent_id: version.parent_id,
            environment_ids: version.environment_ids.clone(),
            created_at: base.created_at,
            updated_at: base.updated_at,
            version_created_at: version.created_at,
            version_created_by: version.created_by,
            locale: None,
        }
    }

    /// Apply translation to the response
    pub fn with_translation(
        mut self,
        name: String,
        description: Option<String>,
        locale: String,
    ) -> Self {
        self.name = name;
        self.description = description;
        self.locale = Some(locale);
        self
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CategoryVersionResponse {
    /// Version UUID
    pub id: Uuid,
    /// Parent category ID
    pub category_id: Uuid,
    /// Version number
    pub version: u32,
    /// Category name
    pub name: String,
    /// URL-friendly slug
    pub slug: String,
    /// Optional description
    pub description: Option<String>,
    /// Parent category ID for hierarchy
    pub parent_id: Option<Uuid>,
    /// Environment IDs
    pub environment_ids: Vec<Uuid>,
    /// Creation timestamp
    pub created_at: DateTime<Utc>,
    /// User who created this version
    pub created_by: Option<Uuid>,
}

impl From<CategoryVersion> for CategoryVersionResponse {
    fn from(v: CategoryVersion) -> Self {
        Self {
            id: v.id,
            category_id: v.category_id,
            version: v.version,
            name: v.name,
            slug: v.slug,
            description: v.description,
            parent_id: v.parent_id,
            environment_ids: v.environment_ids,
            created_at: v.created_at,
            created_by: v.created_by,
        }
    }
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct PromoteRequest {
    /// Version number to promote
    pub version: u32,
    /// Target environment ID
    pub environment_id: Uuid,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct DemoteRequest {
    /// Version number to demote
    pub version: u32,
    /// Environment ID to remove
    pub environment_id: Uuid,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct EnvironmentQuery {
    /// Filter by environment ID
    pub environment_id: Option<Uuid>,
    /// Locale for translated content (ISO 639-1 code, e.g., "es", "fr")
    pub locale: Option<String>,
}
