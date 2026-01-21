use std::collections::HashMap;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::domain::{
    EntityStatus, EventTriggerConfig, OrderDirection, ScheduleTriggerConfig, View, ViewField,
    ViewFieldQuery, ViewFieldQueryType, ViewOutput, ViewTrigger, ViewTriggerType,
};

// ============================================
// View DTOs
// ============================================

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateViewRequest {
    /// View name
    pub name: String,
    /// Optional external ID
    pub external_id: Option<String>,
    /// Optional description
    pub description: Option<String>,
    /// Namespace IDs or external_ids this view belongs to
    pub namespace_ids: Option<Vec<String>>,
    /// Whether view is active (default: true)
    pub is_active: Option<bool>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateViewRequest {
    /// View name
    pub name: Option<String>,
    /// External ID
    pub external_id: Option<String>,
    /// Description
    pub description: Option<String>,
    /// Namespace IDs or external_ids
    pub namespace_ids: Option<Vec<String>>,
    /// Whether view is active
    pub is_active: Option<bool>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ViewResponse {
    pub id: Uuid,
    pub external_id: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub namespace_ids: Vec<Uuid>,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<View> for ViewResponse {
    fn from(view: View) -> Self {
        Self {
            id: view.id,
            external_id: view.external_id,
            name: view.name,
            description: view.description,
            namespace_ids: view.namespace_ids,
            is_active: view.is_active,
            created_at: view.created_at,
            updated_at: view.updated_at,
        }
    }
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ViewListParams {
    /// Filter by active status
    pub is_active: Option<bool>,
    /// Filter by namespace ID (UUID)
    pub namespace_id: Option<Uuid>,
    /// Filter by namespace external ID
    pub namespace: Option<String>,
    /// Maximum number of results
    pub limit: Option<usize>,
    /// Offset for pagination
    pub offset: Option<usize>,
}

// ============================================
// ViewField DTOs
// ============================================

/// Query configuration for a view field
#[derive(Debug, Deserialize, Serialize, ToSchema)]
pub struct ViewFieldQueryDto {
    /// Type of query to execute
    pub query_type: ViewFieldQueryType,
    /// For entity queries: filter by entity type external_ids
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entity_type_external_ids: Option<Vec<String>>,
    /// For entity queries: filter by category external_ids
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category_external_ids: Option<Vec<String>>,
    /// For entity queries: filter by tag external_ids
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tag_external_ids: Option<Vec<String>>,
    /// For entity queries: filter by status
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<EntityStatus>,
    /// For entity queries: filter by environment external_id
    #[serde(skip_serializing_if = "Option::is_none")]
    pub environment_external_id: Option<String>,
    /// For single queries: the ID or external_id to fetch
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Maximum number of results
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<usize>,
    /// Offset for pagination
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<usize>,
    /// Field to order by
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_by: Option<String>,
    /// Order direction
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_direction: Option<OrderDirection>,
    /// For static queries: the raw JSON value
    #[serde(skip_serializing_if = "Option::is_none")]
    pub static_value: Option<serde_json::Value>,
    /// Include full data or just references
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_data: Option<bool>,
}

impl From<ViewFieldQueryDto> for ViewFieldQuery {
    fn from(dto: ViewFieldQueryDto) -> Self {
        Self {
            query_type: dto.query_type,
            entity_type_external_ids: dto.entity_type_external_ids,
            category_external_ids: dto.category_external_ids,
            tag_external_ids: dto.tag_external_ids,
            status: dto.status,
            environment_external_id: dto.environment_external_id,
            id: dto.id,
            limit: dto.limit,
            offset: dto.offset,
            order_by: dto.order_by,
            order_direction: dto.order_direction,
            static_value: dto.static_value,
            include_data: dto.include_data,
        }
    }
}

impl From<ViewFieldQuery> for ViewFieldQueryDto {
    fn from(query: ViewFieldQuery) -> Self {
        Self {
            query_type: query.query_type,
            entity_type_external_ids: query.entity_type_external_ids,
            category_external_ids: query.category_external_ids,
            tag_external_ids: query.tag_external_ids,
            status: query.status,
            environment_external_id: query.environment_external_id,
            id: query.id,
            limit: query.limit,
            offset: query.offset,
            order_by: query.order_by,
            order_direction: query.order_direction,
            static_value: query.static_value,
            include_data: query.include_data,
        }
    }
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateViewFieldRequest {
    /// Field key (used as key in output JSON)
    pub key: String,
    /// Field display name
    pub name: String,
    /// Optional description
    pub description: Option<String>,
    /// Query configuration
    pub query: ViewFieldQueryDto,
    /// Display order
    pub order: Option<i32>,
    /// Fields this field depends on
    pub depends_on: Option<Vec<String>>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateViewFieldRequest {
    /// Field key
    pub key: Option<String>,
    /// Field display name
    pub name: Option<String>,
    /// Description
    pub description: Option<String>,
    /// Query configuration
    pub query: Option<ViewFieldQueryDto>,
    /// Display order
    pub order: Option<i32>,
    /// Fields this field depends on
    pub depends_on: Option<Vec<String>>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ViewFieldResponse {
    pub id: Uuid,
    pub view_id: Uuid,
    pub key: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub query: ViewFieldQueryDto,
    pub order: i32,
    pub depends_on: Vec<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<ViewField> for ViewFieldResponse {
    fn from(field: ViewField) -> Self {
        Self {
            id: field.id,
            view_id: field.view_id,
            key: field.key,
            name: field.name,
            description: field.description,
            query: field.query.into(),
            order: field.order,
            depends_on: field.depends_on,
            created_at: field.created_at,
            updated_at: field.updated_at,
        }
    }
}

// ============================================
// ViewTrigger DTOs
// ============================================

/// Configuration for event-based triggers
#[derive(Debug, Deserialize, Serialize, ToSchema)]
pub struct EventTriggerConfigDto {
    /// Events that trigger regeneration
    pub events: Vec<String>,
    /// Only trigger for specific entity types
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entity_type_ids: Option<Vec<Uuid>>,
    /// Only trigger for specific categories
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category_ids: Option<Vec<Uuid>>,
    /// Debounce time in seconds
    #[serde(default = "default_debounce_secs")]
    pub debounce_secs: u32,
}

fn default_debounce_secs() -> u32 {
    5
}

impl From<EventTriggerConfigDto> for EventTriggerConfig {
    fn from(dto: EventTriggerConfigDto) -> Self {
        Self {
            events: dto.events,
            entity_type_ids: dto.entity_type_ids,
            category_ids: dto.category_ids,
            debounce_secs: dto.debounce_secs,
        }
    }
}

impl From<EventTriggerConfig> for EventTriggerConfigDto {
    fn from(config: EventTriggerConfig) -> Self {
        Self {
            events: config.events,
            entity_type_ids: config.entity_type_ids,
            category_ids: config.category_ids,
            debounce_secs: config.debounce_secs,
        }
    }
}

/// Configuration for schedule-based triggers
#[derive(Debug, Deserialize, Serialize, ToSchema)]
pub struct ScheduleTriggerConfigDto {
    /// Cron expression
    pub cron_expression: String,
    /// Timezone
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
}

impl From<ScheduleTriggerConfigDto> for ScheduleTriggerConfig {
    fn from(dto: ScheduleTriggerConfigDto) -> Self {
        Self {
            cron_expression: dto.cron_expression,
            timezone: dto.timezone,
        }
    }
}

impl From<ScheduleTriggerConfig> for ScheduleTriggerConfigDto {
    fn from(config: ScheduleTriggerConfig) -> Self {
        Self {
            cron_expression: config.cron_expression,
            timezone: config.timezone,
        }
    }
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateViewTriggerRequest {
    /// Trigger type
    pub trigger_type: ViewTriggerType,
    /// Whether trigger is active
    pub is_active: Option<bool>,
    /// Event configuration (required for event triggers)
    pub event_config: Option<EventTriggerConfigDto>,
    /// Schedule configuration (required for schedule triggers)
    pub schedule_config: Option<ScheduleTriggerConfigDto>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateViewTriggerRequest {
    /// Whether trigger is active
    pub is_active: Option<bool>,
    /// Event configuration
    pub event_config: Option<EventTriggerConfigDto>,
    /// Schedule configuration
    pub schedule_config: Option<ScheduleTriggerConfigDto>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ViewTriggerResponse {
    pub id: Uuid,
    pub view_id: Uuid,
    pub trigger_type: ViewTriggerType,
    pub is_active: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_config: Option<EventTriggerConfigDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub schedule_config: Option<ScheduleTriggerConfigDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_run_at: Option<DateTime<Utc>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_triggered_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<ViewTrigger> for ViewTriggerResponse {
    fn from(trigger: ViewTrigger) -> Self {
        Self {
            id: trigger.id,
            view_id: trigger.view_id,
            trigger_type: trigger.trigger_type,
            is_active: trigger.is_active,
            event_config: trigger.event_config.map(|c| c.into()),
            schedule_config: trigger.schedule_config.map(|c| c.into()),
            next_run_at: trigger.next_run_at,
            last_triggered_at: trigger.last_triggered_at,
            created_at: trigger.created_at,
            updated_at: trigger.updated_at,
        }
    }
}

// ============================================
// ViewOutput DTOs
// ============================================

#[derive(Debug, Serialize, ToSchema)]
pub struct ViewOutputResponse {
    pub view_id: Uuid,
    pub data: HashMap<String, serde_json::Value>,
    pub generated_at: DateTime<Utc>,
    pub generation_ms: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<DateTime<Utc>>,
}

impl From<ViewOutput> for ViewOutputResponse {
    fn from(output: ViewOutput) -> Self {
        Self {
            view_id: output.view_id,
            data: output.data,
            generated_at: output.generated_at,
            generation_ms: output.generation_ms,
            expires_at: output.expires_at,
        }
    }
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct RegenerateViewRequest {
    /// Force regeneration even if cached output exists
    pub force: Option<bool>,
}
