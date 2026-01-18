use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::domain::{CategoryTranslation, EntityTranslation};

/// Request to create/update an entity translation
#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateEntityTranslationRequest {
    /// Translated data (same structure as entity data)
    pub data: serde_json::Value,
}

/// Request to create/update a category translation
#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateCategoryTranslationRequest {
    /// Translated category name
    pub name: String,
    /// Translated description
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// Entity translation response
#[derive(Debug, Serialize, ToSchema)]
pub struct EntityTranslationResponse {
    pub id: Uuid,
    pub entity_version_id: Uuid,
    pub locale: String,
    pub data: serde_json::Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<EntityTranslation> for EntityTranslationResponse {
    fn from(t: EntityTranslation) -> Self {
        Self {
            id: t.id,
            entity_version_id: t.entity_version_id,
            locale: t.locale,
            data: t.data,
            created_at: t.created_at,
            updated_at: t.updated_at,
        }
    }
}

/// Category translation response
#[derive(Debug, Serialize, ToSchema)]
pub struct CategoryTranslationResponse {
    pub id: Uuid,
    pub category_version_id: Uuid,
    pub locale: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<CategoryTranslation> for CategoryTranslationResponse {
    fn from(t: CategoryTranslation) -> Self {
        Self {
            id: t.id,
            category_version_id: t.category_version_id,
            locale: t.locale,
            name: t.name,
            description: t.description,
            created_at: t.created_at,
            updated_at: t.updated_at,
        }
    }
}

/// Translation status showing completeness
#[derive(Debug, Serialize, ToSchema)]
pub struct TranslationStatus {
    pub locale: String,
    pub is_complete: bool,
    pub translated_fields: Vec<String>,
    pub missing_fields: Vec<String>,
}

/// List of available translations for an entity/category
#[derive(Debug, Serialize, ToSchema)]
pub struct TranslationListResponse {
    pub translations: Vec<TranslationSummary>,
}

/// Summary of a translation
#[derive(Debug, Serialize, ToSchema)]
pub struct TranslationSummary {
    pub locale: String,
    pub updated_at: DateTime<Utc>,
}

/// Bulk export response for translations
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct TranslationExportData {
    /// Entity translations grouped by entity external_id
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entities: Option<Vec<EntityTranslationExport>>,
    /// Category translations grouped by category external_id
    #[serde(skip_serializing_if = "Option::is_none")]
    pub categories: Option<Vec<CategoryTranslationExport>>,
}

/// Entity translation export format
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct EntityTranslationExport {
    /// Entity external ID
    pub external_id: String,
    /// Translations by locale
    pub translations: Vec<LocaleData>,
}

/// Category translation export format
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct CategoryTranslationExport {
    /// Category external ID
    pub external_id: String,
    /// Translations by locale
    pub translations: Vec<CategoryLocaleData>,
}

/// Locale-specific data for entities
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct LocaleData {
    pub locale: String,
    pub data: serde_json::Value,
}

/// Locale-specific data for categories
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct CategoryLocaleData {
    pub locale: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// Query params for translation export
#[derive(Debug, Deserialize, ToSchema)]
pub struct TranslationExportQuery {
    /// Resource type to export: "entities", "categories", or "all" (default)
    #[serde(rename = "type")]
    pub resource_type: Option<String>,
}

/// Import result summary
#[derive(Debug, Serialize, ToSchema)]
pub struct TranslationImportResult {
    /// Number of entity translations imported
    pub entities_imported: usize,
    /// Number of category translations imported
    pub categories_imported: usize,
    /// Any errors encountered
    pub errors: Vec<String>,
}
