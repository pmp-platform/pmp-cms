use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::domain::{
    Entity, EntityStatus, EntityType, EntityTypeRelation, EntityTypeVersion, EntityVersion,
    FormSchema, ScheduledStatus,
};

// EntityType DTOs

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateEntityTypeRequest {
    /// Entity type name
    pub name: String,
    /// Optional external ID
    pub external_id: Option<String>,
    /// URL-friendly slug
    pub slug: Option<String>,
    /// Optional description
    pub description: Option<String>,
    /// JSON Schema for data validation
    pub schema: serde_json::Value,
    /// Optional form schema for UI rendering
    pub form_schema: Option<FormSchema>,
    /// Optional relations to other entity types
    pub relations: Option<Vec<EntityTypeRelation>>,
    /// Environment IDs where available
    pub environment_ids: Option<Vec<Uuid>>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateEntityTypeRequest {
    /// New name
    pub name: Option<String>,
    /// New external ID
    pub external_id: Option<String>,
    /// New slug
    pub slug: Option<String>,
    /// New description
    pub description: Option<String>,
    /// New JSON Schema
    pub schema: Option<serde_json::Value>,
    /// New form schema
    pub form_schema: Option<FormSchema>,
    /// New relations
    pub relations: Option<Vec<EntityTypeRelation>>,
    /// New environment IDs
    pub environment_ids: Option<Vec<Uuid>>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct EntityTypeResponse {
    /// Unique identifier
    pub id: Uuid,
    /// External identifier
    pub external_id: String,
    /// Current version number
    pub version: u32,
    /// Version UUID
    pub version_id: Uuid,
    /// Entity type name
    pub name: String,
    /// URL-friendly slug
    pub slug: String,
    /// Optional description
    pub description: Option<String>,
    /// JSON Schema for data validation
    pub schema: serde_json::Value,
    /// Form schema for UI rendering
    pub form_schema: Option<FormSchema>,
    /// Relations to other entity types
    pub relations: Vec<EntityTypeRelation>,
    /// Environment IDs
    pub environment_ids: Vec<Uuid>,
    /// Creation timestamp
    pub created_at: DateTime<Utc>,
    /// Last update timestamp
    pub updated_at: DateTime<Utc>,
    /// Version creation timestamp
    pub version_created_at: DateTime<Utc>,
    /// User who created this version
    pub version_created_by: Option<Uuid>,
}

impl EntityTypeResponse {
    pub fn from_parts(base: &EntityType, version: &EntityTypeVersion) -> Self {
        Self {
            id: base.id,
            external_id: base.external_id.clone(),
            version: version.version,
            version_id: version.id,
            name: version.name.clone(),
            slug: version.slug.clone(),
            description: version.description.clone(),
            schema: version.schema.clone(),
            form_schema: version.form_schema.clone(),
            relations: version.relations.clone(),
            environment_ids: version.environment_ids.clone(),
            created_at: base.created_at,
            updated_at: base.updated_at,
            version_created_at: version.created_at,
            version_created_by: version.created_by,
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct EntityTypeVersionResponse {
    /// Version UUID
    pub id: Uuid,
    /// Parent entity type ID
    pub entity_type_id: Uuid,
    /// Version number
    pub version: u32,
    /// Entity type name
    pub name: String,
    /// URL-friendly slug
    pub slug: String,
    /// Optional description
    pub description: Option<String>,
    /// JSON Schema for data validation
    pub schema: serde_json::Value,
    /// Form schema for UI rendering
    pub form_schema: Option<FormSchema>,
    /// Relations to other entity types
    pub relations: Vec<EntityTypeRelation>,
    /// Environment IDs
    pub environment_ids: Vec<Uuid>,
    /// Version creation timestamp
    pub created_at: DateTime<Utc>,
    /// User who created this version
    pub created_by: Option<Uuid>,
}

impl From<EntityTypeVersion> for EntityTypeVersionResponse {
    fn from(v: EntityTypeVersion) -> Self {
        Self {
            id: v.id,
            entity_type_id: v.entity_type_id,
            version: v.version,
            name: v.name,
            slug: v.slug,
            description: v.description,
            schema: v.schema,
            form_schema: v.form_schema,
            relations: v.relations,
            environment_ids: v.environment_ids,
            created_at: v.created_at,
            created_by: v.created_by,
        }
    }
}

// Entity DTOs

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateEntityRequest {
    /// Entity type ID this entity belongs to
    pub entity_type_id: Uuid,
    /// Optional external ID
    pub external_id: Option<String>,
    /// Entity data (must match entity type schema)
    pub data: serde_json::Value,
    /// Entity status (draft, pending, published, archived)
    pub status: Option<EntityStatus>,
    /// Category IDs
    pub category_ids: Option<Vec<Uuid>>,
    /// Tag IDs
    pub tag_ids: Option<Vec<Uuid>>,
    /// Attachment IDs to link to this entity
    pub attachment_ids: Option<Vec<Uuid>>,
    /// Namespace IDs or external_ids this entity belongs to
    pub namespace_ids: Option<Vec<String>>,
    /// Environment IDs
    pub environment_ids: Option<Vec<Uuid>>,
    /// Scheduled publish time - when content should become visible
    pub publish_at: Option<DateTime<Utc>>,
    /// Scheduled unpublish time - when content should stop being visible
    pub unpublish_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateEntityRequest {
    /// New external ID
    pub external_id: Option<String>,
    /// New entity data
    pub data: Option<serde_json::Value>,
    /// New status
    pub status: Option<EntityStatus>,
    /// New category IDs
    pub category_ids: Option<Vec<Uuid>>,
    /// New tag IDs
    pub tag_ids: Option<Vec<Uuid>>,
    /// New attachment IDs
    pub attachment_ids: Option<Vec<Uuid>>,
    /// New namespace IDs or external_ids
    pub namespace_ids: Option<Vec<String>>,
    /// New environment IDs
    pub environment_ids: Option<Vec<Uuid>>,
    /// New scheduled publish time
    pub publish_at: Option<DateTime<Utc>>,
    /// New scheduled unpublish time
    pub unpublish_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct EntityResponse {
    /// Unique identifier
    pub id: Uuid,
    /// External identifier
    pub external_id: String,
    /// Entity type ID
    pub entity_type_id: Uuid,
    /// Namespace IDs
    pub namespace_ids: Vec<Uuid>,
    /// Current version number
    pub version: u32,
    /// Version UUID
    pub version_id: Uuid,
    /// Entity data (may be translated if locale was requested)
    pub data: serde_json::Value,
    /// Entity status
    pub status: EntityStatus,
    /// Category IDs
    pub category_ids: Vec<Uuid>,
    /// Tag IDs
    pub tag_ids: Vec<Uuid>,
    /// Linked attachment IDs
    pub attachment_ids: Vec<Uuid>,
    /// Author user ID
    pub author_id: Option<Uuid>,
    /// Environment IDs
    pub environment_ids: Vec<Uuid>,
    /// Creation timestamp
    pub created_at: DateTime<Utc>,
    /// Last update timestamp
    pub updated_at: DateTime<Utc>,
    /// Publish timestamp (when status changed to published)
    pub published_at: Option<DateTime<Utc>>,
    /// Scheduled publish time
    pub publish_at: Option<DateTime<Utc>>,
    /// Scheduled unpublish time
    pub unpublish_at: Option<DateTime<Utc>>,
    /// Computed scheduled status based on publish_at/unpublish_at
    pub scheduled_status: ScheduledStatus,
    /// Version creation timestamp
    pub version_created_at: DateTime<Utc>,
    /// User who created this version
    pub version_created_by: Option<Uuid>,
    /// The locale of the returned data (if translated)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locale: Option<String>,
}

impl EntityResponse {
    pub fn from_parts(base: &Entity, version: &EntityVersion) -> Self {
        Self {
            id: base.id,
            external_id: base.external_id.clone(),
            entity_type_id: base.entity_type_id,
            namespace_ids: base.namespace_ids.clone(),
            version: version.version,
            version_id: version.id,
            data: version.data.clone(),
            status: version.status.clone(),
            category_ids: version.category_ids.clone(),
            tag_ids: version.tag_ids.clone(),
            attachment_ids: version.attachment_ids.clone(),
            author_id: version.author_id,
            environment_ids: version.environment_ids.clone(),
            created_at: base.created_at,
            updated_at: base.updated_at,
            published_at: version.published_at,
            publish_at: version.publish_at,
            unpublish_at: version.unpublish_at,
            scheduled_status: version.scheduled_status(),
            version_created_at: version.created_at,
            version_created_by: version.created_by,
            locale: None,
        }
    }

    /// Apply translation data to the response
    pub fn with_translation(mut self, translated_data: serde_json::Value, locale: String) -> Self {
        self.data = translated_data;
        self.locale = Some(locale);
        self
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct EntityVersionResponse {
    /// Version UUID
    pub id: Uuid,
    /// Parent entity ID
    pub entity_id: Uuid,
    /// Version number
    pub version: u32,
    /// Entity data
    pub data: serde_json::Value,
    /// Entity status
    pub status: EntityStatus,
    /// Category IDs
    pub category_ids: Vec<Uuid>,
    /// Tag IDs
    pub tag_ids: Vec<Uuid>,
    /// Linked attachment IDs
    pub attachment_ids: Vec<Uuid>,
    /// Author user ID
    pub author_id: Option<Uuid>,
    /// Environment IDs
    pub environment_ids: Vec<Uuid>,
    /// Publish timestamp (when status changed to published)
    pub published_at: Option<DateTime<Utc>>,
    /// Scheduled publish time
    pub publish_at: Option<DateTime<Utc>>,
    /// Scheduled unpublish time
    pub unpublish_at: Option<DateTime<Utc>>,
    /// Computed scheduled status
    pub scheduled_status: ScheduledStatus,
    /// Version creation timestamp
    pub created_at: DateTime<Utc>,
    /// User who created this version
    pub created_by: Option<Uuid>,
}

impl From<EntityVersion> for EntityVersionResponse {
    fn from(v: EntityVersion) -> Self {
        let scheduled_status = v.scheduled_status();
        Self {
            id: v.id,
            entity_id: v.entity_id,
            version: v.version,
            data: v.data,
            status: v.status,
            category_ids: v.category_ids,
            tag_ids: v.tag_ids,
            attachment_ids: v.attachment_ids,
            author_id: v.author_id,
            environment_ids: v.environment_ids,
            published_at: v.published_at,
            publish_at: v.publish_at,
            unpublish_at: v.unpublish_at,
            scheduled_status,
            created_at: v.created_at,
            created_by: v.created_by,
        }
    }
}

// Shared DTOs for versioning

#[derive(Debug, Deserialize, ToSchema)]
pub struct EntityTypePromoteRequest {
    /// Version number to promote
    pub version: u32,
    /// Target environment ID
    pub environment_id: Uuid,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct EntityTypeDemoteRequest {
    /// Version number to demote
    pub version: u32,
    /// Environment ID to remove
    pub environment_id: Uuid,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct EntityPromoteRequest {
    /// Version number to promote
    pub version: u32,
    /// Target environment ID
    pub environment_id: Uuid,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct EntityDemoteRequest {
    /// Version number to demote
    pub version: u32,
    /// Environment ID to remove
    pub environment_id: Uuid,
}

// Entity list params with filters

#[derive(Debug, Deserialize, ToSchema)]
pub struct EntityListParams {
    /// Page number (1-indexed)
    pub page: Option<usize>,
    /// Items per page (max 100)
    pub per_page: Option<usize>,
    /// Limit number of items (alias for per_page)
    pub limit: Option<usize>,
    /// Offset for pagination (alternative to page)
    pub offset: Option<usize>,
    /// Field to order by
    pub order_by: Option<String>,
    /// Order descending if true
    pub order_desc: Option<bool>,
    /// Filter by entity type IDs (comma-separated)
    pub entity_type_ids: Option<String>,
    /// Filter by entity type external IDs (comma-separated)
    pub entity_type_external_ids: Option<String>,
    /// Filter by external IDs (comma-separated)
    pub external_ids: Option<String>,
    /// Filter by category IDs (comma-separated)
    pub category_ids: Option<String>,
    /// Filter by category external IDs (comma-separated)
    pub category_external_ids: Option<String>,
    /// Filter by namespace ID (UUID)
    pub namespace_id: Option<Uuid>,
    /// Filter by namespace external ID
    pub namespace: Option<String>,
    /// Filter by environment ID
    pub environment_id: Option<Uuid>,
    /// Full-text search query - searches across external_id and data fields
    pub q: Option<String>,
    /// Filter by status (draft, pending, published, archived)
    pub status: Option<String>,
    /// Locale for translated content (ISO 639-1 code, e.g., "es", "fr")
    pub locale: Option<String>,
    /// Filter by scheduled status (none, scheduled, published, expired)
    pub scheduled_status: Option<String>,
    /// Include scheduled content (future publish_at) - default false
    pub include_scheduled: Option<bool>,
    /// Include expired content (past unpublish_at) - default false
    pub include_expired: Option<bool>,
    /// Filter entities expiring within N days
    pub expiring_days: Option<u32>,
}

impl EntityListParams {
    pub fn limit(&self) -> usize {
        // Prefer explicit limit, fall back to per_page, default to 20
        // Ensure limit is at least 1 to prevent division by zero
        self.limit
            .or(self.per_page)
            .unwrap_or(20)
            .min(100)
            .max(1)
    }

    pub fn offset(&self) -> usize {
        // If explicit offset provided, use it
        if let Some(offset) = self.offset {
            return offset;
        }

        // Otherwise calculate from page
        let page = self.page.unwrap_or(1).max(1);
        (page - 1) * self.limit()
    }

    pub fn parse_entity_type_ids(&self) -> Vec<Uuid> {
        parse_comma_separated_uuids(self.entity_type_ids.as_deref())
    }

    pub fn parse_entity_type_external_ids(&self) -> Vec<String> {
        parse_comma_separated_strings(self.entity_type_external_ids.as_deref())
    }

    pub fn parse_external_ids(&self) -> Vec<String> {
        parse_comma_separated_strings(self.external_ids.as_deref())
    }

    pub fn parse_category_ids(&self) -> Vec<Uuid> {
        parse_comma_separated_uuids(self.category_ids.as_deref())
    }

    pub fn parse_category_external_ids(&self) -> Vec<String> {
        parse_comma_separated_strings(self.category_external_ids.as_deref())
    }
}

fn parse_comma_separated_uuids(input: Option<&str>) -> Vec<Uuid> {
    input
        .map(|s| {
            s.split(',')
                .filter_map(|part| part.trim().parse::<Uuid>().ok())
                .collect()
        })
        .unwrap_or_default()
}

fn parse_comma_separated_strings(input: Option<&str>) -> Vec<String> {
    input
        .map(|s| {
            s.split(',')
                .map(|part| part.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect()
        })
        .unwrap_or_default()
}

// Scheduling DTOs

/// Request to set or update schedule for an entity
#[derive(Debug, Deserialize, ToSchema)]
pub struct EntityScheduleRequest {
    /// When content should become visible
    pub publish_at: Option<DateTime<Utc>>,
    /// When content should stop being visible
    pub unpublish_at: Option<DateTime<Utc>>,
}

/// Request to set schedule for multiple entities at once
#[derive(Debug, Deserialize, ToSchema)]
pub struct BulkScheduleRequest {
    /// Entity IDs to update
    pub entity_ids: Vec<Uuid>,
    /// When content should become visible
    pub publish_at: Option<DateTime<Utc>>,
    /// When content should stop being visible
    pub unpublish_at: Option<DateTime<Utc>>,
    /// If true, clears the schedule instead of setting it
    #[serde(default)]
    pub clear: bool,
}

/// Response from bulk schedule operation
#[derive(Debug, Serialize, ToSchema)]
pub struct BulkScheduleResponse {
    /// Number of entities updated
    pub updated: usize,
    /// IDs of entities that were updated
    pub updated_ids: Vec<Uuid>,
    /// IDs of entities that failed (e.g., not found)
    pub failed_ids: Vec<Uuid>,
}

/// Query params for listing expiring entities
#[derive(Debug, Deserialize, ToSchema)]
pub struct ExpiringEntitiesParams {
    /// Number of days to look ahead (default: 7)
    pub days: Option<u32>,
    /// Page number
    pub page: Option<usize>,
    /// Items per page
    pub per_page: Option<usize>,
}
