use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fmt;
use std::str::FromStr;
use utoipa::ToSchema;
use uuid::Uuid;

use super::EntityStatus;

// ============================================
// Query Types
// ============================================

/// Order direction for queries
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum OrderDirection {
    Asc,
    Desc,
}

impl Default for OrderDirection {
    fn default() -> Self {
        Self::Desc
    }
}

/// Type of query for a view field
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ViewFieldQueryType {
    /// Query multiple entities with filters
    Entities,
    /// Query multiple categories with filters
    Categories,
    /// Fetch a single entity by ID or external_id
    SingleEntity,
    /// Fetch a single category by ID or external_id
    SingleCategory,
    /// Static JSON value
    Static,
}

impl Default for ViewFieldQueryType {
    fn default() -> Self {
        Self::Entities
    }
}

impl fmt::Display for ViewFieldQueryType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Entities => write!(f, "entities"),
            Self::Categories => write!(f, "categories"),
            Self::SingleEntity => write!(f, "single_entity"),
            Self::SingleCategory => write!(f, "single_category"),
            Self::Static => write!(f, "static"),
        }
    }
}

/// Query configuration for a view field
#[derive(Debug, Clone, Serialize, Deserialize, Default, ToSchema)]
pub struct ViewFieldQuery {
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

    /// Maximum number of results (for list queries)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<usize>,

    /// Offset for pagination (for list queries)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<usize>,

    /// Field to order by (e.g., "created_at", "published_at", "data.title")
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

impl ViewFieldQuery {
    pub fn entities() -> Self {
        Self {
            query_type: ViewFieldQueryType::Entities,
            ..Default::default()
        }
    }

    pub fn categories() -> Self {
        Self {
            query_type: ViewFieldQueryType::Categories,
            ..Default::default()
        }
    }

    pub fn single_entity(id: String) -> Self {
        Self {
            query_type: ViewFieldQueryType::SingleEntity,
            id: Some(id),
            ..Default::default()
        }
    }

    pub fn single_category(id: String) -> Self {
        Self {
            query_type: ViewFieldQueryType::SingleCategory,
            id: Some(id),
            ..Default::default()
        }
    }

    pub fn static_value(value: serde_json::Value) -> Self {
        Self {
            query_type: ViewFieldQueryType::Static,
            static_value: Some(value),
            ..Default::default()
        }
    }
}

// ============================================
// Trigger Types
// ============================================

/// Type of trigger for view regeneration
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ViewTriggerType {
    /// Regenerate on webhook events
    Event,
    /// Regenerate on cron schedule
    Schedule,
}

impl Default for ViewTriggerType {
    fn default() -> Self {
        Self::Event
    }
}

impl fmt::Display for ViewTriggerType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Event => write!(f, "event"),
            Self::Schedule => write!(f, "schedule"),
        }
    }
}

impl FromStr for ViewTriggerType {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "event" => Ok(Self::Event),
            "schedule" => Ok(Self::Schedule),
            _ => Err(format!("Unknown trigger type: {}", s)),
        }
    }
}

/// Configuration for event-based triggers
#[derive(Debug, Clone, Serialize, Deserialize, Default, ToSchema)]
pub struct EventTriggerConfig {
    /// Events that trigger regeneration (e.g., "entity.created", "entity.updated")
    pub events: Vec<String>,

    /// Optional: only trigger for specific entity types (by ID)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entity_type_ids: Option<Vec<Uuid>>,

    /// Optional: only trigger for specific categories (by ID)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category_ids: Option<Vec<Uuid>>,

    /// Debounce time in seconds (default: 5)
    #[serde(default = "default_debounce_secs")]
    pub debounce_secs: u32,
}

fn default_debounce_secs() -> u32 {
    5
}

/// Configuration for schedule-based triggers
#[derive(Debug, Clone, Serialize, Deserialize, Default, ToSchema)]
pub struct ScheduleTriggerConfig {
    /// Cron expression (e.g., "0 */5 * * * *" for every 5 minutes)
    pub cron_expression: String,

    /// Timezone for cron evaluation (default: UTC)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
}

// ============================================
// Domain Models
// ============================================

/// A View represents a customized API response with configurable fields
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct View {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub external_id: String,
    pub name: String,
    pub description: Option<String>,
    /// Namespace IDs this view belongs to
    #[serde(default)]
    pub namespace_ids: Vec<Uuid>,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Default for View {
    fn default() -> Self {
        let now = Utc::now();
        let id = Uuid::new_v4();

        Self {
            id,
            tenant_id: Uuid::nil(),
            external_id: id.to_string(),
            name: String::new(),
            description: None,
            namespace_ids: Vec::new(),
            is_active: true,
            created_at: now,
            updated_at: now,
        }
    }
}

impl View {
    pub fn new(tenant_id: Uuid, name: String) -> Self {
        Self {
            tenant_id,
            name,
            ..Default::default()
        }
    }

    pub fn collection_name() -> &'static str {
        "views"
    }
}

/// A field within a View - each field has a query that generates its value
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ViewField {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub view_id: Uuid,
    pub key: String,
    pub name: String,
    pub description: Option<String>,
    pub query: ViewFieldQuery,
    pub order: i32,
    /// Optional: field keys this field depends on (for evaluation order)
    #[serde(default)]
    pub depends_on: Vec<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Default for ViewField {
    fn default() -> Self {
        let now = Utc::now();

        Self {
            id: Uuid::new_v4(),
            tenant_id: Uuid::nil(),
            view_id: Uuid::nil(),
            key: String::new(),
            name: String::new(),
            description: None,
            query: ViewFieldQuery::default(),
            order: 0,
            depends_on: Vec::new(),
            created_at: now,
            updated_at: now,
        }
    }
}

impl ViewField {
    pub fn new(tenant_id: Uuid, view_id: Uuid, key: String, name: String) -> Self {
        Self {
            tenant_id,
            view_id,
            key,
            name,
            ..Default::default()
        }
    }

    pub fn collection_name() -> &'static str {
        "view_fields"
    }
}

/// A trigger that causes a View to be regenerated
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ViewTrigger {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub view_id: Uuid,
    pub trigger_type: ViewTriggerType,
    pub is_active: bool,

    /// Configuration for event-based triggers
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_config: Option<EventTriggerConfig>,

    /// Configuration for schedule-based triggers
    #[serde(skip_serializing_if = "Option::is_none")]
    pub schedule_config: Option<ScheduleTriggerConfig>,

    /// Next scheduled run time (for schedule triggers)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_run_at: Option<DateTime<Utc>>,

    /// Last time this trigger caused a regeneration
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_triggered_at: Option<DateTime<Utc>>,

    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Default for ViewTrigger {
    fn default() -> Self {
        let now = Utc::now();

        Self {
            id: Uuid::new_v4(),
            tenant_id: Uuid::nil(),
            view_id: Uuid::nil(),
            trigger_type: ViewTriggerType::default(),
            is_active: true,
            event_config: None,
            schedule_config: None,
            next_run_at: None,
            last_triggered_at: None,
            created_at: now,
            updated_at: now,
        }
    }
}

impl ViewTrigger {
    pub fn new_event(tenant_id: Uuid, view_id: Uuid, config: EventTriggerConfig) -> Self {
        Self {
            tenant_id,
            view_id,
            trigger_type: ViewTriggerType::Event,
            event_config: Some(config),
            ..Default::default()
        }
    }

    pub fn new_schedule(tenant_id: Uuid, view_id: Uuid, config: ScheduleTriggerConfig) -> Self {
        Self {
            tenant_id,
            view_id,
            trigger_type: ViewTriggerType::Schedule,
            schedule_config: Some(config),
            ..Default::default()
        }
    }

    pub fn collection_name() -> &'static str {
        "view_triggers"
    }

    /// Check if this event trigger matches the given event
    pub fn matches_event(&self, event: &str, entity_type_id: Option<Uuid>) -> bool {
        if self.trigger_type != ViewTriggerType::Event {
            return false;
        }

        if !self.is_active {
            return false;
        }

        let config = match &self.event_config {
            Some(c) => c,
            None => return false,
        };

        // Check if event matches
        let event_matches = config.events.iter().any(|e| {
            e == "*" || e == event || event_matches_pattern(event, e)
        });

        if !event_matches {
            return false;
        }

        // Check entity type filter if present
        if let Some(type_ids) = &config.entity_type_ids {
            if let Some(et_id) = entity_type_id {
                if !type_ids.contains(&et_id) {
                    return false;
                }
            }
        }

        true
    }
}

/// Check if an event matches a pattern (e.g., "entity.*" matches "entity.created")
fn event_matches_pattern(event: &str, pattern: &str) -> bool {
    if pattern.ends_with(".*") {
        let prefix = &pattern[..pattern.len() - 2];
        event.starts_with(prefix) && event.len() > prefix.len()
    } else {
        event == pattern
    }
}

/// Cached output of a generated View
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ViewOutput {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub view_id: Uuid,
    pub data: HashMap<String, serde_json::Value>,
    pub generated_at: DateTime<Utc>,
    pub generation_ms: u64,
    /// Optional expiration time
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<DateTime<Utc>>,
}

impl Default for ViewOutput {
    fn default() -> Self {
        Self {
            id: Uuid::new_v4(),
            tenant_id: Uuid::nil(),
            view_id: Uuid::nil(),
            data: HashMap::new(),
            generated_at: Utc::now(),
            generation_ms: 0,
            expires_at: None,
        }
    }
}

impl ViewOutput {
    pub fn new(tenant_id: Uuid, view_id: Uuid) -> Self {
        Self {
            tenant_id,
            view_id,
            ..Default::default()
        }
    }

    pub fn collection_name() -> &'static str {
        "view_outputs"
    }

    pub fn is_expired(&self) -> bool {
        self.is_expired_at(Utc::now())
    }

    pub fn is_expired_at(&self, now: DateTime<Utc>) -> bool {
        if let Some(expires) = self.expires_at {
            now >= expires
        } else {
            false
        }
    }
}

/// Query parameters for listing views
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ViewQuery {
    pub is_active: Option<bool>,
    pub limit: Option<usize>,
    pub offset: Option<usize>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_view_creation() {
        let tenant_id = Uuid::new_v4();
        let view = View::new(tenant_id, "Homepage".to_string());

        assert_eq!(view.tenant_id, tenant_id);
        assert_eq!(view.name, "Homepage");
        assert!(view.is_active);
    }

    #[test]
    fn test_view_field_query_builders() {
        let q = ViewFieldQuery::entities();
        assert_eq!(q.query_type, ViewFieldQueryType::Entities);

        let q = ViewFieldQuery::single_entity("article-1".to_string());
        assert_eq!(q.query_type, ViewFieldQueryType::SingleEntity);
        assert_eq!(q.id, Some("article-1".to_string()));

        let q = ViewFieldQuery::static_value(serde_json::json!({"key": "value"}));
        assert_eq!(q.query_type, ViewFieldQueryType::Static);
        assert!(q.static_value.is_some());
    }

    #[test]
    fn test_event_trigger_matching() {
        let tenant_id = Uuid::new_v4();
        let view_id = Uuid::new_v4();
        let config = EventTriggerConfig {
            events: vec!["entity.created".to_string(), "entity.updated".to_string()],
            entity_type_ids: None,
            category_ids: None,
            debounce_secs: 5,
        };
        let trigger = ViewTrigger::new_event(tenant_id, view_id, config);

        assert!(trigger.matches_event("entity.created", None));
        assert!(trigger.matches_event("entity.updated", None));
        assert!(!trigger.matches_event("entity.deleted", None));
    }

    #[test]
    fn test_event_pattern_matching() {
        assert!(event_matches_pattern("entity.created", "entity.*"));
        assert!(event_matches_pattern("entity.updated", "entity.*"));
        assert!(!event_matches_pattern("category.created", "entity.*"));
        assert!(event_matches_pattern("entity.created", "entity.created"));
    }

    #[test]
    fn test_event_trigger_with_entity_type_filter() {
        let tenant_id = Uuid::new_v4();
        let view_id = Uuid::new_v4();
        let type_id = Uuid::new_v4();
        let other_type_id = Uuid::new_v4();

        let config = EventTriggerConfig {
            events: vec!["entity.*".to_string()],
            entity_type_ids: Some(vec![type_id]),
            category_ids: None,
            debounce_secs: 5,
        };
        let trigger = ViewTrigger::new_event(tenant_id, view_id, config);

        assert!(trigger.matches_event("entity.created", Some(type_id)));
        assert!(!trigger.matches_event("entity.created", Some(other_type_id)));
    }

    #[test]
    fn test_view_output_expiration() {
        let mut output = ViewOutput::default();
        assert!(!output.is_expired());

        output.expires_at = Some(Utc::now() - chrono::Duration::hours(1));
        assert!(output.is_expired());

        output.expires_at = Some(Utc::now() + chrono::Duration::hours(1));
        assert!(!output.is_expired());
    }

    #[test]
    fn test_trigger_type_from_str() {
        assert_eq!(
            ViewTriggerType::from_str("event").unwrap(),
            ViewTriggerType::Event
        );
        assert_eq!(
            ViewTriggerType::from_str("schedule").unwrap(),
            ViewTriggerType::Schedule
        );
        assert!(ViewTriggerType::from_str("unknown").is_err());
    }
}
