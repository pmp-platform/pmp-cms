use std::sync::Arc;

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use chrono::Utc;
use uuid::Uuid;

use crate::{
    api::dto::{
        CategoryLocaleData, CategoryTranslationExport, CategoryTranslationResponse,
        CreateCategoryTranslationRequest, CreateEntityTranslationRequest,
        EntityTranslationExport, EntityTranslationResponse, LocaleData, TranslationExportData,
        TranslationExportQuery, TranslationImportResult, TranslationSummary,
    },
    domain::{
        is_valid_locale, Category, CategoryTranslation, CategoryVersion, Entity,
        EntityTranslation, EntityVersion, Tenant,
    },
    error::{AppError, AppResult},
    storage::{QueryParams, StorageExt},
    AppState,
};

// ============================================
// Helper Functions
// ============================================

async fn resolve_tenant_id(state: &AppState, tenant_external_id: &str) -> AppResult<Uuid> {
    let storage = state.storage.default_storage()?;

    let tenants: Vec<Tenant> = storage
        .list_typed(Tenant::collection_name(), &QueryParams::default())
        .await?;

    let tenant = tenants
        .into_iter()
        .find(|t| t.external_id == tenant_external_id)
        .ok_or_else(|| AppError::NotFound(format!("Tenant '{}' not found", tenant_external_id)))?;

    Ok(tenant.id)
}

fn validate_locale(locale: &str) -> AppResult<()> {
    if !is_valid_locale(locale) {
        return Err(AppError::Validation(format!(
            "Invalid locale '{}'. Must be a valid ISO 639-1 code.",
            locale
        )));
    }
    Ok(())
}

async fn get_entity_and_verify(
    state: &AppState,
    entity_id: Uuid,
    tenant_id: Uuid,
) -> AppResult<Entity> {
    let storage = state.storage.default_storage()?;

    let entity: Option<Entity> = storage
        .read_typed(Entity::collection_name(), entity_id)
        .await?;

    let entity = entity.ok_or_else(|| AppError::NotFound("Entity not found".to_string()))?;

    if entity.tenant_id != tenant_id {
        return Err(AppError::NotFound("Entity not found".to_string()));
    }

    Ok(entity)
}

async fn get_entity_latest_version(state: &AppState, entity_id: Uuid) -> AppResult<EntityVersion> {
    let storage = state.storage.default_storage()?;

    let versions: Vec<EntityVersion> = storage
        .list_typed(EntityVersion::collection_name(), &QueryParams::default())
        .await?;

    versions
        .into_iter()
        .filter(|v| v.entity_id == entity_id)
        .max_by_key(|v| v.version)
        .ok_or_else(|| AppError::NotFound("Entity version not found".to_string()))
}

async fn get_category_latest_version(
    state: &AppState,
    category_id: Uuid,
    tenant_id: Uuid,
) -> AppResult<CategoryVersion> {
    let storage = state.storage.default_storage()?;

    let versions: Vec<CategoryVersion> = storage
        .list_typed(CategoryVersion::collection_name(), &QueryParams::default())
        .await?;

    let version = versions
        .into_iter()
        .filter(|v| v.category_id == category_id)
        .max_by_key(|v| v.version)
        .ok_or_else(|| AppError::NotFound("Category version not found".to_string()))?;

    if version.tenant_id != tenant_id {
        return Err(AppError::NotFound("Category not found".to_string()));
    }

    Ok(version)
}

// ============================================
// Entity Translation Handlers
// ============================================

/// List translations for an entity
pub async fn list_entity_translations(
    State(state): State<Arc<AppState>>,
    Path((tenant_external_id, entity_id)): Path<(String, Uuid)>,
) -> AppResult<Json<Vec<TranslationSummary>>> {
    let tenant_id = resolve_tenant_id(&state, &tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    // Verify entity exists and belongs to tenant
    let _entity = get_entity_and_verify(&state, entity_id, tenant_id).await?;

    // Get latest version
    let version = get_entity_latest_version(&state, entity_id).await?;

    // Get translations for this version
    let all_translations: Vec<EntityTranslation> = storage
        .list_typed(
            EntityTranslation::collection_name(),
            &QueryParams::default(),
        )
        .await?;

    let translations: Vec<TranslationSummary> = all_translations
        .into_iter()
        .filter(|t| t.entity_version_id == version.id && t.tenant_id == tenant_id)
        .map(|t| TranslationSummary {
            locale: t.locale,
            updated_at: t.updated_at,
        })
        .collect();

    Ok(Json(translations))
}

/// Get a specific translation for an entity
pub async fn get_entity_translation(
    State(state): State<Arc<AppState>>,
    Path((tenant_external_id, entity_id, locale)): Path<(String, Uuid, String)>,
) -> AppResult<Json<EntityTranslationResponse>> {
    validate_locale(&locale)?;
    let tenant_id = resolve_tenant_id(&state, &tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    // Verify entity exists
    let _entity = get_entity_and_verify(&state, entity_id, tenant_id).await?;

    // Get latest version
    let version = get_entity_latest_version(&state, entity_id).await?;

    // Find translation
    let all_translations: Vec<EntityTranslation> = storage
        .list_typed(
            EntityTranslation::collection_name(),
            &QueryParams::default(),
        )
        .await?;

    let translation = all_translations
        .into_iter()
        .find(|t| {
            t.entity_version_id == version.id
                && t.tenant_id == tenant_id
                && t.locale.to_lowercase() == locale.to_lowercase()
        })
        .ok_or_else(|| {
            AppError::NotFound(format!("Translation for locale '{}' not found", locale))
        })?;

    Ok(Json(translation.into()))
}

/// Create or update an entity translation
pub async fn upsert_entity_translation(
    State(state): State<Arc<AppState>>,
    Path((tenant_external_id, entity_id, locale)): Path<(String, Uuid, String)>,
    Json(req): Json<CreateEntityTranslationRequest>,
) -> AppResult<(StatusCode, Json<EntityTranslationResponse>)> {
    validate_locale(&locale)?;
    let tenant_id = resolve_tenant_id(&state, &tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    // Verify entity exists
    let _entity = get_entity_and_verify(&state, entity_id, tenant_id).await?;

    // Get latest version
    let version = get_entity_latest_version(&state, entity_id).await?;

    // Check if translation exists
    let all_translations: Vec<EntityTranslation> = storage
        .list_typed(
            EntityTranslation::collection_name(),
            &QueryParams::default(),
        )
        .await?;

    let existing = all_translations.into_iter().find(|t| {
        t.entity_version_id == version.id
            && t.tenant_id == tenant_id
            && t.locale.to_lowercase() == locale.to_lowercase()
    });

    let (status, translation) = if let Some(mut existing) = existing {
        // Update existing
        existing.data = req.data;
        existing.updated_at = Utc::now();

        storage
            .update_typed(
                EntityTranslation::collection_name(),
                existing.id,
                &existing,
            )
            .await?;

        (StatusCode::OK, existing)
    } else {
        // Create new
        let translation = EntityTranslation::new(
            tenant_id,
            version.id,
            locale.to_lowercase(),
            req.data,
        );

        storage
            .create_typed(
                EntityTranslation::collection_name(),
                translation.id,
                &translation,
            )
            .await?;

        (StatusCode::CREATED, translation)
    };

    Ok((status, Json(translation.into())))
}

/// Delete an entity translation
pub async fn delete_entity_translation(
    State(state): State<Arc<AppState>>,
    Path((tenant_external_id, entity_id, locale)): Path<(String, Uuid, String)>,
) -> AppResult<StatusCode> {
    validate_locale(&locale)?;
    let tenant_id = resolve_tenant_id(&state, &tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    // Verify entity exists
    let _entity = get_entity_and_verify(&state, entity_id, tenant_id).await?;

    // Get latest version
    let version = get_entity_latest_version(&state, entity_id).await?;

    // Find and delete translation
    let all_translations: Vec<EntityTranslation> = storage
        .list_typed(
            EntityTranslation::collection_name(),
            &QueryParams::default(),
        )
        .await?;

    let translation = all_translations
        .into_iter()
        .find(|t| {
            t.entity_version_id == version.id
                && t.tenant_id == tenant_id
                && t.locale.to_lowercase() == locale.to_lowercase()
        })
        .ok_or_else(|| {
            AppError::NotFound(format!("Translation for locale '{}' not found", locale))
        })?;

    storage
        .delete(EntityTranslation::collection_name(), translation.id)
        .await?;

    Ok(StatusCode::NO_CONTENT)
}

// ============================================
// Category Translation Handlers
// ============================================

/// List translations for a category
pub async fn list_category_translations(
    State(state): State<Arc<AppState>>,
    Path((tenant_external_id, category_id)): Path<(String, Uuid)>,
) -> AppResult<Json<Vec<TranslationSummary>>> {
    let tenant_id = resolve_tenant_id(&state, &tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    // Get latest version
    let version = get_category_latest_version(&state, category_id, tenant_id).await?;

    // Get translations
    let all_translations: Vec<CategoryTranslation> = storage
        .list_typed(
            CategoryTranslation::collection_name(),
            &QueryParams::default(),
        )
        .await?;

    let translations: Vec<TranslationSummary> = all_translations
        .into_iter()
        .filter(|t| t.category_version_id == version.id && t.tenant_id == tenant_id)
        .map(|t| TranslationSummary {
            locale: t.locale,
            updated_at: t.updated_at,
        })
        .collect();

    Ok(Json(translations))
}

/// Get a specific translation for a category
pub async fn get_category_translation(
    State(state): State<Arc<AppState>>,
    Path((tenant_external_id, category_id, locale)): Path<(String, Uuid, String)>,
) -> AppResult<Json<CategoryTranslationResponse>> {
    validate_locale(&locale)?;
    let tenant_id = resolve_tenant_id(&state, &tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    // Get latest version
    let version = get_category_latest_version(&state, category_id, tenant_id).await?;

    // Find translation
    let all_translations: Vec<CategoryTranslation> = storage
        .list_typed(
            CategoryTranslation::collection_name(),
            &QueryParams::default(),
        )
        .await?;

    let translation = all_translations
        .into_iter()
        .find(|t| {
            t.category_version_id == version.id
                && t.tenant_id == tenant_id
                && t.locale.to_lowercase() == locale.to_lowercase()
        })
        .ok_or_else(|| {
            AppError::NotFound(format!("Translation for locale '{}' not found", locale))
        })?;

    Ok(Json(translation.into()))
}

/// Create or update a category translation
pub async fn upsert_category_translation(
    State(state): State<Arc<AppState>>,
    Path((tenant_external_id, category_id, locale)): Path<(String, Uuid, String)>,
    Json(req): Json<CreateCategoryTranslationRequest>,
) -> AppResult<(StatusCode, Json<CategoryTranslationResponse>)> {
    validate_locale(&locale)?;
    let tenant_id = resolve_tenant_id(&state, &tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    // Get latest version
    let version = get_category_latest_version(&state, category_id, tenant_id).await?;

    // Check if translation exists
    let all_translations: Vec<CategoryTranslation> = storage
        .list_typed(
            CategoryTranslation::collection_name(),
            &QueryParams::default(),
        )
        .await?;

    let existing = all_translations.into_iter().find(|t| {
        t.category_version_id == version.id
            && t.tenant_id == tenant_id
            && t.locale.to_lowercase() == locale.to_lowercase()
    });

    let (status, translation) = if let Some(mut existing) = existing {
        // Update existing
        existing.name = req.name;
        existing.description = req.description;
        existing.updated_at = Utc::now();

        storage
            .update_typed(
                CategoryTranslation::collection_name(),
                existing.id,
                &existing,
            )
            .await?;

        (StatusCode::OK, existing)
    } else {
        // Create new
        let mut translation = CategoryTranslation::new(
            tenant_id,
            version.id,
            locale.to_lowercase(),
            req.name,
        );
        translation.description = req.description;

        storage
            .create_typed(
                CategoryTranslation::collection_name(),
                translation.id,
                &translation,
            )
            .await?;

        (StatusCode::CREATED, translation)
    };

    Ok((status, Json(translation.into())))
}

/// Delete a category translation
pub async fn delete_category_translation(
    State(state): State<Arc<AppState>>,
    Path((tenant_external_id, category_id, locale)): Path<(String, Uuid, String)>,
) -> AppResult<StatusCode> {
    validate_locale(&locale)?;
    let tenant_id = resolve_tenant_id(&state, &tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    // Get latest version
    let version = get_category_latest_version(&state, category_id, tenant_id).await?;

    // Find and delete translation
    let all_translations: Vec<CategoryTranslation> = storage
        .list_typed(
            CategoryTranslation::collection_name(),
            &QueryParams::default(),
        )
        .await?;

    let translation = all_translations
        .into_iter()
        .find(|t| {
            t.category_version_id == version.id
                && t.tenant_id == tenant_id
                && t.locale.to_lowercase() == locale.to_lowercase()
        })
        .ok_or_else(|| {
            AppError::NotFound(format!("Translation for locale '{}' not found", locale))
        })?;

    storage
        .delete(CategoryTranslation::collection_name(), translation.id)
        .await?;

    Ok(StatusCode::NO_CONTENT)
}

// ============================================
// Bulk Export/Import Handlers
// ============================================

/// Export all translations for a tenant
pub async fn export_translations(
    State(state): State<Arc<AppState>>,
    Path(tenant_external_id): Path<String>,
    Query(query): Query<TranslationExportQuery>,
) -> AppResult<Json<TranslationExportData>> {
    let tenant_id = resolve_tenant_id(&state, &tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let resource_type = query.resource_type.as_deref().unwrap_or("all");

    let mut result = TranslationExportData {
        entities: None,
        categories: None,
    };

    // Export entity translations
    if resource_type == "all" || resource_type == "entities" {
        let entities: Vec<Entity> = storage
            .list_typed(Entity::collection_name(), &QueryParams::default())
            .await?;

        let tenant_entities: Vec<Entity> = entities
            .into_iter()
            .filter(|e| e.tenant_id == tenant_id)
            .collect();

        let all_entity_translations: Vec<EntityTranslation> = storage
            .list_typed(
                EntityTranslation::collection_name(),
                &QueryParams::default(),
            )
            .await?;

        let all_versions: Vec<EntityVersion> = storage
            .list_typed(EntityVersion::collection_name(), &QueryParams::default())
            .await?;

        let mut entity_exports = Vec::new();

        for entity in tenant_entities {
            let latest_version = all_versions
                .iter()
                .filter(|v| v.entity_id == entity.id)
                .max_by_key(|v| v.version);

            if let Some(version) = latest_version {
                let translations: Vec<LocaleData> = all_entity_translations
                    .iter()
                    .filter(|t| t.entity_version_id == version.id && t.tenant_id == tenant_id)
                    .map(|t| LocaleData {
                        locale: t.locale.clone(),
                        data: t.data.clone(),
                    })
                    .collect();

                if !translations.is_empty() {
                    entity_exports.push(EntityTranslationExport {
                        external_id: entity.external_id.clone(),
                        translations,
                    });
                }
            }
        }

        if !entity_exports.is_empty() {
            result.entities = Some(entity_exports);
        }
    }

    // Export category translations
    if resource_type == "all" || resource_type == "categories" {
        let categories: Vec<Category> = storage
            .list_typed(Category::collection_name(), &QueryParams::default())
            .await?;

        let tenant_categories: Vec<Category> = categories
            .into_iter()
            .filter(|c| c.tenant_id == tenant_id)
            .collect();

        let all_category_translations: Vec<CategoryTranslation> = storage
            .list_typed(
                CategoryTranslation::collection_name(),
                &QueryParams::default(),
            )
            .await?;

        let all_versions: Vec<CategoryVersion> = storage
            .list_typed(CategoryVersion::collection_name(), &QueryParams::default())
            .await?;

        let mut category_exports = Vec::new();

        for category in tenant_categories {
            let latest_version = all_versions
                .iter()
                .filter(|v| v.category_id == category.id)
                .max_by_key(|v| v.version);

            if let Some(version) = latest_version {
                let translations: Vec<CategoryLocaleData> = all_category_translations
                    .iter()
                    .filter(|t| t.category_version_id == version.id && t.tenant_id == tenant_id)
                    .map(|t| CategoryLocaleData {
                        locale: t.locale.clone(),
                        name: t.name.clone(),
                        description: t.description.clone(),
                    })
                    .collect();

                if !translations.is_empty() {
                    category_exports.push(CategoryTranslationExport {
                        external_id: category.external_id.clone(),
                        translations,
                    });
                }
            }
        }

        if !category_exports.is_empty() {
            result.categories = Some(category_exports);
        }
    }

    Ok(Json(result))
}

/// Import translations for a tenant
pub async fn import_translations(
    State(state): State<Arc<AppState>>,
    Path(tenant_external_id): Path<String>,
    Json(data): Json<TranslationExportData>,
) -> AppResult<Json<TranslationImportResult>> {
    let tenant_id = resolve_tenant_id(&state, &tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let mut result = TranslationImportResult {
        entities_imported: 0,
        categories_imported: 0,
        errors: Vec::new(),
    };

    // Import entity translations
    if let Some(entity_exports) = data.entities {
        let entities: Vec<Entity> = storage
            .list_typed(Entity::collection_name(), &QueryParams::default())
            .await?;

        let all_versions: Vec<EntityVersion> = storage
            .list_typed(EntityVersion::collection_name(), &QueryParams::default())
            .await?;

        let all_translations: Vec<EntityTranslation> = storage
            .list_typed(
                EntityTranslation::collection_name(),
                &QueryParams::default(),
            )
            .await?;

        for export in entity_exports {
            let entity = entities
                .iter()
                .find(|e| e.tenant_id == tenant_id && e.external_id == export.external_id);

            let Some(entity) = entity else {
                result.errors.push(format!(
                    "Entity with external_id '{}' not found",
                    export.external_id
                ));
                continue;
            };

            let latest_version = all_versions
                .iter()
                .filter(|v| v.entity_id == entity.id)
                .max_by_key(|v| v.version);

            let Some(version) = latest_version else {
                result.errors.push(format!(
                    "No version found for entity '{}'",
                    export.external_id
                ));
                continue;
            };

            for locale_data in export.translations {
                if !is_valid_locale(&locale_data.locale) {
                    result.errors.push(format!(
                        "Invalid locale '{}' for entity '{}'",
                        locale_data.locale, export.external_id
                    ));
                    continue;
                }

                let existing = all_translations.iter().find(|t| {
                    t.entity_version_id == version.id
                        && t.tenant_id == tenant_id
                        && t.locale.to_lowercase() == locale_data.locale.to_lowercase()
                });

                if let Some(existing) = existing {
                    let mut updated = existing.clone();
                    updated.data = locale_data.data;
                    updated.updated_at = Utc::now();

                    storage
                        .update_typed(
                            EntityTranslation::collection_name(),
                            updated.id,
                            &updated,
                        )
                        .await?;
                } else {
                    let translation = EntityTranslation::new(
                        tenant_id,
                        version.id,
                        locale_data.locale.to_lowercase(),
                        locale_data.data,
                    );

                    storage
                        .create_typed(
                            EntityTranslation::collection_name(),
                            translation.id,
                            &translation,
                        )
                        .await?;
                }

                result.entities_imported += 1;
            }
        }
    }

    // Import category translations
    if let Some(category_exports) = data.categories {
        let categories: Vec<Category> = storage
            .list_typed(Category::collection_name(), &QueryParams::default())
            .await?;

        let all_versions: Vec<CategoryVersion> = storage
            .list_typed(CategoryVersion::collection_name(), &QueryParams::default())
            .await?;

        let all_translations: Vec<CategoryTranslation> = storage
            .list_typed(
                CategoryTranslation::collection_name(),
                &QueryParams::default(),
            )
            .await?;

        for export in category_exports {
            let category = categories
                .iter()
                .find(|c| c.tenant_id == tenant_id && c.external_id == export.external_id);

            let Some(category) = category else {
                result.errors.push(format!(
                    "Category with external_id '{}' not found",
                    export.external_id
                ));
                continue;
            };

            let latest_version = all_versions
                .iter()
                .filter(|v| v.category_id == category.id)
                .max_by_key(|v| v.version);

            let Some(version) = latest_version else {
                result.errors.push(format!(
                    "No version found for category '{}'",
                    export.external_id
                ));
                continue;
            };

            for locale_data in export.translations {
                if !is_valid_locale(&locale_data.locale) {
                    result.errors.push(format!(
                        "Invalid locale '{}' for category '{}'",
                        locale_data.locale, export.external_id
                    ));
                    continue;
                }

                let existing = all_translations.iter().find(|t| {
                    t.category_version_id == version.id
                        && t.tenant_id == tenant_id
                        && t.locale.to_lowercase() == locale_data.locale.to_lowercase()
                });

                if let Some(existing) = existing {
                    let mut updated = existing.clone();
                    updated.name = locale_data.name;
                    updated.description = locale_data.description;
                    updated.updated_at = Utc::now();

                    storage
                        .update_typed(
                            CategoryTranslation::collection_name(),
                            updated.id,
                            &updated,
                        )
                        .await?;
                } else {
                    let mut translation = CategoryTranslation::new(
                        tenant_id,
                        version.id,
                        locale_data.locale.to_lowercase(),
                        locale_data.name,
                    );
                    translation.description = locale_data.description;

                    storage
                        .create_typed(
                            CategoryTranslation::collection_name(),
                            translation.id,
                            &translation,
                        )
                        .await?;
                }

                result.categories_imported += 1;
            }
        }
    }

    Ok(Json(result))
}
