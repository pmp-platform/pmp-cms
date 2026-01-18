use std::sync::Arc;

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use chrono::Utc;
use uuid::Uuid;

use super::paths::{TenantPath, TenantResourcePath, TenantVersionPath};
use crate::{
    api::dto::{
        CategoryResponse, CategoryVersionResponse, CreateCategoryRequest, DemoteRequest,
        EnvironmentQuery, PaginatedResponse, PaginationParams, PromoteRequest,
        UpdateCategoryRequest,
    },
    domain::{is_valid_locale, Category, CategoryTranslation, CategoryVersion, Tenant},
    error::{AppError, AppResult},
    storage::{QueryParams, StorageExt},
    validation::validate_external_id,
    AppState,
};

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

async fn get_latest_version(
    state: &AppState,
    category_id: Uuid,
    environment_id: Option<Uuid>,
) -> AppResult<Option<CategoryVersion>> {
    let storage = state.storage.default_storage()?;

    let versions: Vec<CategoryVersion> = storage
        .list_typed(CategoryVersion::collection_name(), &QueryParams::default())
        .await?;

    let mut versions: Vec<CategoryVersion> = versions
        .into_iter()
        .filter(|v| v.category_id == category_id)
        .collect();

    if let Some(env_id) = environment_id {
        versions.retain(|v| v.environment_ids.contains(&env_id));
    }

    Ok(versions.into_iter().max_by_key(|v| v.version))
}

async fn get_all_versions(state: &AppState, category_id: Uuid) -> AppResult<Vec<CategoryVersion>> {
    let storage = state.storage.default_storage()?;

    let versions: Vec<CategoryVersion> = storage
        .list_typed(CategoryVersion::collection_name(), &QueryParams::default())
        .await?;

    let versions: Vec<CategoryVersion> = versions
        .into_iter()
        .filter(|v| v.category_id == category_id)
        .collect();

    Ok(versions)
}

/// Validate that setting parent_id doesn't create a circular hierarchy
async fn validate_no_circular_hierarchy(
    state: &AppState,
    category_id: Uuid,
    new_parent_id: Uuid,
) -> AppResult<()> {
    let storage = state.storage.default_storage()?;
    let mut current_id = Some(new_parent_id);
    let mut visited = std::collections::HashSet::new();
    visited.insert(category_id);

    while let Some(id) = current_id {
        if visited.contains(&id) {
            return Err(AppError::Validation(
                "Circular category hierarchy detected".to_string(),
            ));
        }
        visited.insert(id);

        // Get the category and its latest version to find parent_id
        let category: Option<Category> = storage
            .read_typed(Category::collection_name(), id)
            .await?;

        if let Some(cat) = category {
            // Get latest version to find parent_id
            let versions: Vec<CategoryVersion> = storage
                .list_typed(CategoryVersion::collection_name(), &QueryParams::default())
                .await?;

            let latest_version = versions
                .into_iter()
                .filter(|v| v.category_id == cat.id)
                .max_by_key(|v| v.version);

            current_id = latest_version.and_then(|v| v.parent_id);
        } else {
            current_id = None;
        }
    }

    Ok(())
}

/// Fetch translation for a given category version and locale
async fn get_category_translation(
    state: &AppState,
    version_id: Uuid,
    tenant_id: Uuid,
    locale: &str,
) -> AppResult<Option<CategoryTranslation>> {
    let storage = state.storage.default_storage()?;

    let translations: Vec<CategoryTranslation> = storage
        .list_typed(
            CategoryTranslation::collection_name(),
            &QueryParams::default(),
        )
        .await?;

    Ok(translations.into_iter().find(|t| {
        t.category_version_id == version_id
            && t.tenant_id == tenant_id
            && t.locale.to_lowercase() == locale.to_lowercase()
    }))
}

/// Apply translation to a CategoryResponse if locale is provided and translation exists
async fn apply_category_translation(
    state: &AppState,
    response: CategoryResponse,
    tenant_id: Uuid,
    locale: Option<&str>,
) -> AppResult<CategoryResponse> {
    let Some(locale) = locale else {
        return Ok(response);
    };

    if !is_valid_locale(locale) {
        return Err(AppError::Validation(format!(
            "Invalid locale '{}'. Must be a valid ISO 639-1 code.",
            locale
        )));
    }

    if let Some(translation) =
        get_category_translation(state, response.version_id, tenant_id, locale).await?
    {
        Ok(response.with_translation(
            translation.name,
            translation.description,
            locale.to_lowercase(),
        ))
    } else {
        Ok(response)
    }
}

pub async fn list_categories(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantPath>,
    Query(params): Query<PaginationParams>,
    Query(env_query): Query<EnvironmentQuery>,
) -> AppResult<Json<PaginatedResponse<CategoryResponse>>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let categories: Vec<Category> = storage
        .list_typed(Category::collection_name(), &QueryParams::default())
        .await?;

    let categories: Vec<Category> = categories
        .into_iter()
        .filter(|c| c.tenant_id == tenant_id)
        .collect();

    let mut responses = Vec::new();

    for category in categories {
        if let Some(version) =
            get_latest_version(&state, category.id, env_query.environment_id).await?
        {
            let mut response = CategoryResponse::from_parts(&category, &version);

            // Apply translation if locale is provided
            if let Some(ref locale) = env_query.locale {
                response = apply_category_translation(
                    &state,
                    response,
                    tenant_id,
                    Some(locale.as_str()),
                )
                .await?;
            }

            responses.push(response);
        }
    }

    let total = responses.len();
    let offset = params.offset();
    let limit = params.limit();
    let responses: Vec<CategoryResponse> =
        responses.into_iter().skip(offset).take(limit).collect();

    Ok(Json(PaginatedResponse::new(
        responses,
        total,
        params.page.unwrap_or(1),
        limit,
    )))
}

pub async fn get_category(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantResourcePath>,
    Query(env_query): Query<EnvironmentQuery>,
) -> AppResult<Json<CategoryResponse>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let category: Category = storage
        .read_typed(Category::collection_name(), path.id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Category {} not found", path.id)))?;

    if category.tenant_id != tenant_id {
        return Err(AppError::NotFound(format!("Category {} not found", path.id)));
    }

    let version = get_latest_version(&state, category.id, env_query.environment_id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Category {} not found", path.id)))?;

    let response = CategoryResponse::from_parts(&category, &version);

    // Apply translation if locale is provided
    let response = apply_category_translation(
        &state,
        response,
        tenant_id,
        env_query.locale.as_deref(),
    )
    .await?;

    Ok(Json(response))
}

pub async fn create_category(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantPath>,
    Json(req): Json<CreateCategoryRequest>,
) -> AppResult<(StatusCode, Json<CategoryResponse>)> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let mut category = Category::new(tenant_id);

    if let Some(ref ext_id) = req.external_id {
        validate_external_id(ext_id)?;
        category.external_id = ext_id.clone();
    }

    storage
        .create_typed(Category::collection_name(), category.id, &category)
        .await?;

    let slug = req.slug.unwrap_or_else(|| slugify(&req.name));
    let mut version = CategoryVersion::new(tenant_id, category.id, 1, req.name, slug);

    version.description = req.description;
    version.parent_id = req.parent_id;

    if let Some(env_ids) = req.environment_ids {
        version.environment_ids = env_ids;
    }

    storage
        .create_typed(CategoryVersion::collection_name(), version.id, &version)
        .await?;

    Ok((StatusCode::CREATED, Json(CategoryResponse::from_parts(&category, &version))))
}

pub async fn update_category(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantResourcePath>,
    Json(req): Json<UpdateCategoryRequest>,
) -> AppResult<Json<CategoryResponse>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let mut category: Category = storage
        .read_typed(Category::collection_name(), path.id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Category {} not found", path.id)))?;

    if category.tenant_id != tenant_id {
        return Err(AppError::NotFound(format!("Category {} not found", path.id)));
    }

    // Validate circular reference if parent_id is being set
    if let Some(parent_id) = req.parent_id {
        // Check if setting to self
        if parent_id == path.id {
            return Err(AppError::Validation(
                "Category cannot be its own parent".to_string(),
            ));
        }

        validate_no_circular_hierarchy(&state, path.id, parent_id).await?;
    }

    if let Some(ref ext_id) = req.external_id {
        validate_external_id(ext_id)?;
        category.external_id = ext_id.clone();
    }

    category.updated_at = Utc::now();

    storage
        .update_typed(Category::collection_name(), path.id, &category)
        .await?;

    let current_version = get_latest_version(&state, category.id, None)
        .await?
        .ok_or_else(|| AppError::Internal("No version found for category".to_string()))?;

    let new_version_num = current_version.version + 1;

    let name = req.name.unwrap_or(current_version.name);
    let slug = req
        .slug
        .unwrap_or_else(|| current_version.slug.clone());

    let mut new_version = CategoryVersion::new(tenant_id, category.id, new_version_num, name, slug);

    new_version.description = req.description.or(current_version.description);
    new_version.parent_id = req.parent_id.or(current_version.parent_id);

    new_version.environment_ids = req
        .environment_ids
        .unwrap_or(current_version.environment_ids);

    storage
        .create_typed(
            CategoryVersion::collection_name(),
            new_version.id,
            &new_version,
        )
        .await?;

    Ok(Json(CategoryResponse::from_parts(&category, &new_version)))
}

pub async fn delete_category(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantResourcePath>,
) -> AppResult<StatusCode> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let category: Option<Category> = storage
        .read_typed(Category::collection_name(), path.id)
        .await?;

    if let Some(ref cat) = category {
        if cat.tenant_id != tenant_id {
            return Err(AppError::NotFound(format!("Category {} not found", path.id)));
        }
    } else {
        return Err(AppError::NotFound(format!("Category {} not found", path.id)));
    }

    let versions = get_all_versions(&state, path.id).await?;

    for version in versions {
        storage
            .delete(CategoryVersion::collection_name(), version.id)
            .await?;
    }

    let deleted = storage.delete(Category::collection_name(), path.id).await?;

    if !deleted {
        return Err(AppError::NotFound(format!("Category {} not found", path.id)));
    }

    Ok(StatusCode::NO_CONTENT)
}

pub async fn list_category_versions(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantResourcePath>,
) -> AppResult<Json<Vec<CategoryVersionResponse>>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let category: Category = storage
        .read_typed(Category::collection_name(), path.id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Category {} not found", path.id)))?;

    if category.tenant_id != tenant_id {
        return Err(AppError::NotFound(format!("Category {} not found", path.id)));
    }

    let mut versions = get_all_versions(&state, path.id).await?;
    versions.sort_by_key(|v| v.version);

    let responses: Vec<CategoryVersionResponse> =
        versions.into_iter().map(CategoryVersionResponse::from).collect();

    Ok(Json(responses))
}

pub async fn get_category_version(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantVersionPath>,
) -> AppResult<Json<CategoryVersionResponse>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let category: Category = storage
        .read_typed(Category::collection_name(), path.id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Category {} not found", path.id)))?;

    if category.tenant_id != tenant_id {
        return Err(AppError::NotFound(format!("Category {} not found", path.id)));
    }

    let versions = get_all_versions(&state, path.id).await?;

    let version = versions
        .into_iter()
        .find(|v| v.version == path.version)
        .ok_or_else(|| {
            AppError::NotFound(format!(
                "Category {} version {} not found",
                path.id, path.version
            ))
        })?;

    Ok(Json(CategoryVersionResponse::from(version)))
}

pub async fn promote_category(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantResourcePath>,
    Json(req): Json<PromoteRequest>,
) -> AppResult<Json<CategoryVersionResponse>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let category: Category = storage
        .read_typed(Category::collection_name(), path.id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Category {} not found", path.id)))?;

    if category.tenant_id != tenant_id {
        return Err(AppError::NotFound(format!("Category {} not found", path.id)));
    }

    let versions = get_all_versions(&state, path.id).await?;

    let mut version = versions
        .into_iter()
        .find(|v| v.version == req.version)
        .ok_or_else(|| {
            AppError::NotFound(format!(
                "Category {} version {} not found",
                path.id, req.version
            ))
        })?;

    if !version.environment_ids.contains(&req.environment_id) {
        version.environment_ids.push(req.environment_id);

        storage
            .update_typed(CategoryVersion::collection_name(), version.id, &version)
            .await?;
    }

    Ok(Json(CategoryVersionResponse::from(version)))
}

pub async fn demote_category(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantResourcePath>,
    Json(req): Json<DemoteRequest>,
) -> AppResult<Json<CategoryVersionResponse>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let category: Category = storage
        .read_typed(Category::collection_name(), path.id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Category {} not found", path.id)))?;

    if category.tenant_id != tenant_id {
        return Err(AppError::NotFound(format!("Category {} not found", path.id)));
    }

    let versions = get_all_versions(&state, path.id).await?;

    let mut version = versions
        .into_iter()
        .find(|v| v.version == req.version)
        .ok_or_else(|| {
            AppError::NotFound(format!(
                "Category {} version {} not found",
                path.id, req.version
            ))
        })?;

    version.environment_ids.retain(|&id| id != req.environment_id);

    storage
        .update_typed(CategoryVersion::collection_name(), version.id, &version)
        .await?;

    Ok(Json(CategoryVersionResponse::from(version)))
}

fn slugify(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}
