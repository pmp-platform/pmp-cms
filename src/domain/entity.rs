use std::collections::HashMap;
use std::fmt;
use std::str::FromStr;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

/// Entity publication status
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum EntityStatus {
    /// Draft - not yet ready for review
    Draft,
    /// Pending - awaiting approval
    Pending,
    /// Published - visible to end users
    Published,
    /// Archived - no longer active
    Archived,
}

impl Default for EntityStatus {
    fn default() -> Self {
        Self::Draft
    }
}

impl fmt::Display for EntityStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Draft => write!(f, "draft"),
            Self::Pending => write!(f, "pending"),
            Self::Published => write!(f, "published"),
            Self::Archived => write!(f, "archived"),
        }
    }
}

impl FromStr for EntityStatus {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "draft" => Ok(Self::Draft),
            "pending" => Ok(Self::Pending),
            "published" => Ok(Self::Published),
            "archived" => Ok(Self::Archived),
            _ => Err(format!("Unknown status: {}", s)),
        }
    }
}

/// Computed scheduling status based on publish_at/unpublish_at times
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum ScheduledStatus {
    /// No schedule set, using base status
    None,
    /// Content is scheduled to publish in the future
    Scheduled,
    /// Content is currently published (publish_at <= now < unpublish_at)
    Published,
    /// Content has been unpublished (unpublish_at <= now)
    Expired,
}

impl Default for ScheduledStatus {
    fn default() -> Self {
        Self::None
    }
}

impl fmt::Display for ScheduledStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::None => write!(f, "none"),
            Self::Scheduled => write!(f, "scheduled"),
            Self::Published => write!(f, "published"),
            Self::Expired => write!(f, "expired"),
        }
    }
}

impl FromStr for ScheduledStatus {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "none" => Ok(Self::None),
            "scheduled" => Ok(Self::Scheduled),
            "published" => Ok(Self::Published),
            "expired" => Ok(Self::Expired),
            _ => Err(format!("Unknown scheduled status: {}", s)),
        }
    }
}

// ============================================
// Form Schema Types
// ============================================

/// Widget type for form field rendering
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, ToSchema)]
#[serde(rename_all = "kebab-case")]
pub enum FormWidgetType {
    Text,
    Textarea,
    Number,
    Spinner,
    Select,
    MultiSelect,
    Checkbox,
    Radio,
    Date,
    Datetime,
    File,
    RichText,
    Hidden,
    /// Attachment picker - links to existing attachments
    Attachment,
    /// Multiple attachment picker
    Attachments,
    /// Custom widget type for extensibility
    #[serde(untagged)]
    Custom(String),
}

impl Default for FormWidgetType {
    fn default() -> Self {
        Self::Text
    }
}

/// Option for select/radio/checkbox fields
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct FormSelectOption {
    pub value: serde_json::Value,
    pub label: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disabled: Option<bool>,
}

/// Configuration for a single form field
#[derive(Debug, Clone, Serialize, Deserialize, Default, ToSchema)]
pub struct FormFieldConfig {
    #[serde(rename = "type", default)]
    pub widget_type: FormWidgetType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub placeholder: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub help_text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub required: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub readonly: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hidden: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_value: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub step: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rows: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub options: Option<Vec<FormSelectOption>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accept: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order: Option<i32>,
    /// Additional custom properties for extensibility
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    #[schema(value_type = Object)]
    pub extra: Option<HashMap<String, serde_json::Value>>,
}

/// Configuration for a group of fields
#[derive(Debug, Clone, Serialize, Deserialize, Default, ToSchema)]
pub struct FormGroupConfig {
    pub fields: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub collapsible: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub collapsed: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order: Option<i32>,
}

/// Form layout type
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum FormLayout {
    #[default]
    Vertical,
    Horizontal,
    Inline,
    Grid,
}

/// Global form configuration
#[derive(Debug, Clone, Serialize, Deserialize, Default, ToSchema)]
pub struct FormGlobalConfig {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub layout: Option<FormLayout>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub submit_label: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cancel_label: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub show_reset: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub columns: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label_width: Option<String>,
}

/// Complete form schema definition
#[derive(Debug, Clone, Serialize, Deserialize, Default, ToSchema)]
pub struct FormSchema {
    /// Field-level configurations keyed by field name
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub fields: HashMap<String, FormFieldConfig>,
    /// Group configurations keyed by group name
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub groups: HashMap<String, FormGroupConfig>,
    /// Global form settings
    #[serde(skip_serializing_if = "Option::is_none")]
    pub global: Option<FormGlobalConfig>,
}

// ============================================
// Relation Types
// ============================================

/// Type of relation between entity types
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum RelationType {
    OneToOne,
    OneToMany,
    ManyToOne,
    ManyToMany,
}

/// Relation to another entity type
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct EntityTypeRelation {
    /// Relation name
    pub name: String,
    /// Target entity type external_id
    pub target: String,
    /// Type of relation
    #[serde(rename = "type")]
    pub relation_type: RelationType,
    /// Optional description
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Optional: inverse relation name on target
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inverse_name: Option<String>,
    /// Optional: cascade delete behavior
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cascade_delete: Option<bool>,
}

/// Base EntityType entity - holds identity and tenant association
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntityType {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub external_id: String,
    pub storage_id: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl EntityType {
    pub fn new(tenant_id: Uuid) -> Self {
        let id = Uuid::new_v4();
        let now = Utc::now();
        Self {
            id,
            tenant_id,
            external_id: id.to_string(),
            storage_id: None,
            created_at: now,
            updated_at: now,
        }
    }

    pub fn collection_name() -> &'static str {
        "entity_types"
    }
}

/// Version-specific EntityType data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntityTypeVersion {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub entity_type_id: Uuid,
    pub version: u32,
    pub name: String,
    pub slug: String,
    pub description: Option<String>,
    pub schema: serde_json::Value,
    pub form_schema: Option<FormSchema>,
    pub relations: Vec<EntityTypeRelation>,
    pub environment_ids: Vec<Uuid>,
    pub created_at: DateTime<Utc>,
    pub created_by: Option<Uuid>,
}

impl EntityTypeVersion {
    pub fn new(
        tenant_id: Uuid,
        entity_type_id: Uuid,
        version: u32,
        name: String,
        slug: String,
        schema: serde_json::Value,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            tenant_id,
            entity_type_id,
            version,
            name,
            slug,
            description: None,
            schema,
            form_schema: None,
            relations: Vec::new(),
            environment_ids: Vec::new(),
            created_at: Utc::now(),
            created_by: None,
        }
    }

    pub fn collection_name() -> &'static str {
        "entity_type_versions"
    }
}

/// Base Entity entity - holds identity and tenant association
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Entity {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub external_id: String,
    pub entity_type_id: Uuid,
    /// Namespace IDs this entity belongs to
    #[serde(default)]
    pub namespace_ids: Vec<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Entity {
    pub fn new(tenant_id: Uuid, entity_type_id: Uuid) -> Self {
        let id = Uuid::new_v4();
        let now = Utc::now();

        Self {
            id,
            tenant_id,
            external_id: id.to_string(),
            entity_type_id,
            namespace_ids: Vec::new(),
            created_at: now,
            updated_at: now,
        }
    }

    pub fn collection_name() -> &'static str {
        "entities"
    }
}

/// Version-specific Entity data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntityVersion {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub entity_id: Uuid,
    pub version: u32,
    pub data: serde_json::Value,
    pub status: EntityStatus,
    pub category_ids: Vec<Uuid>,
    pub tag_ids: Vec<Uuid>,
    /// Linked attachment IDs
    #[serde(default)]
    pub attachment_ids: Vec<Uuid>,
    pub author_id: Option<Uuid>,
    pub environment_ids: Vec<Uuid>,
    pub published_at: Option<DateTime<Utc>>,
    /// Scheduled publish time - when content should become visible
    #[serde(default)]
    pub publish_at: Option<DateTime<Utc>>,
    /// Scheduled unpublish time - when content should stop being visible
    #[serde(default)]
    pub unpublish_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub created_by: Option<Uuid>,
}

impl EntityVersion {
    pub fn new(
        tenant_id: Uuid,
        entity_id: Uuid,
        version: u32,
        data: serde_json::Value,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            tenant_id,
            entity_id,
            version,
            data,
            status: EntityStatus::default(),
            category_ids: Vec::new(),
            tag_ids: Vec::new(),
            attachment_ids: Vec::new(),
            author_id: None,
            environment_ids: Vec::new(),
            published_at: None,
            publish_at: None,
            unpublish_at: None,
            created_at: Utc::now(),
            created_by: None,
        }
    }

    pub fn collection_name() -> &'static str {
        "entity_versions"
    }

    /// Computes the effective scheduled status based on current time
    pub fn scheduled_status(&self) -> ScheduledStatus {
        self.scheduled_status_at(Utc::now())
    }

    /// Computes the scheduled status at a specific point in time
    pub fn scheduled_status_at(&self, now: DateTime<Utc>) -> ScheduledStatus {
        match (self.publish_at, self.unpublish_at) {
            (None, None) => ScheduledStatus::None,
            (Some(publish), None) => {
                if now < publish {
                    ScheduledStatus::Scheduled
                } else {
                    ScheduledStatus::Published
                }
            }
            (None, Some(unpublish)) => {
                if now >= unpublish {
                    ScheduledStatus::Expired
                } else {
                    ScheduledStatus::Published
                }
            }
            (Some(publish), Some(unpublish)) => {
                if now < publish {
                    ScheduledStatus::Scheduled
                } else if now >= unpublish {
                    ScheduledStatus::Expired
                } else {
                    ScheduledStatus::Published
                }
            }
        }
    }

    /// Checks if content is currently visible based on schedule
    pub fn is_visible(&self) -> bool {
        self.is_visible_at(Utc::now())
    }

    /// Checks if content would be visible at a specific point in time
    pub fn is_visible_at(&self, now: DateTime<Utc>) -> bool {
        if self.status != EntityStatus::Published {
            return false;
        }

        match self.scheduled_status_at(now) {
            ScheduledStatus::None | ScheduledStatus::Published => true,
            ScheduledStatus::Scheduled | ScheduledStatus::Expired => false,
        }
    }

    /// Validates schedule constraints
    pub fn validate_schedule(&self) -> Result<(), String> {
        if let (Some(publish), Some(unpublish)) = (self.publish_at, self.unpublish_at) {
            if unpublish <= publish {
                return Err("unpublish_at must be after publish_at".to_string());
            }
        }

        Ok(())
    }

    /// Checks if this entity needs to be auto-published (publish_at reached)
    pub fn needs_auto_publish(&self) -> bool {
        self.needs_auto_publish_at(Utc::now())
    }

    /// Checks if this entity needs to be auto-published at a specific time
    pub fn needs_auto_publish_at(&self, now: DateTime<Utc>) -> bool {
        if self.status == EntityStatus::Published {
            return false;
        }

        if let Some(publish_at) = self.publish_at {
            return now >= publish_at;
        }

        false
    }

    /// Checks if this entity needs to be auto-unpublished (unpublish_at reached)
    pub fn needs_auto_unpublish(&self) -> bool {
        self.needs_auto_unpublish_at(Utc::now())
    }

    /// Checks if this entity needs to be auto-unpublished at a specific time
    pub fn needs_auto_unpublish_at(&self, now: DateTime<Utc>) -> bool {
        if self.status != EntityStatus::Published {
            return false;
        }

        if let Some(unpublish_at) = self.unpublish_at {
            return now >= unpublish_at;
        }

        false
    }
}
