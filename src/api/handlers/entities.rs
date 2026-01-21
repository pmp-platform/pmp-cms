use std::sync::Arc;

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use chrono::{Duration, Utc};
use uuid::Uuid;

use std::sync::Arc as StdArc;

use super::namespaces::resolve_namespace_ids;
use super::paths::{TenantPath, TenantResourcePath, TenantVersionPath};
use crate::{
    api::dto::{
        BulkScheduleRequest, BulkScheduleResponse, CreateEntityRequest, EntityDemoteRequest,
        EntityListParams, EntityPromoteRequest, EntityResponse, EntityScheduleRequest,
        EntityVersionResponse, ExpiringEntitiesParams, PaginatedResponse, UpdateEntityRequest,
    },
    domain::{
        is_valid_locale, Category, Entity, EntityStatus, EntityTranslation, EntityType,
        EntityTypeVersion, EntityVersion, Environment, Namespace, ScheduledStatus, Tenant,
    },
    error::{AppError, AppResult},
    schema::validate_against_schema,
    storage::{QueryParams, Storage, StorageExt},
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
    entity_id: Uuid,
    environment_id: Option<Uuid>,
) -> AppResult<Option<EntityVersion>> {
    let storage = state.storage.default_storage()?;

    let versions: Vec<EntityVersion> = storage
        .list_typed(EntityVersion::collection_name(), &QueryParams::default())
        .await?;

    let mut versions: Vec<EntityVersion> = versions
        .into_iter()
        .filter(|v| v.entity_id == entity_id)
        .collect();

    if let Some(env_id) = environment_id {
        versions.retain(|v| v.environment_ids.contains(&env_id));
    }

    Ok(versions.into_iter().max_by_key(|v| v.version))
}

async fn get_all_versions(state: &AppState, entity_id: Uuid) -> AppResult<Vec<EntityVersion>> {
    let storage = state.storage.default_storage()?;

    let versions: Vec<EntityVersion> = storage
        .list_typed(EntityVersion::collection_name(), &QueryParams::default())
        .await?;

    let versions: Vec<EntityVersion> = versions
        .into_iter()
        .filter(|v| v.entity_id == entity_id)
        .collect();

    Ok(versions)
}

/// Get the latest EntityTypeVersion schema for validation
async fn get_entity_type_schema(
    state: &AppState,
    entity_type_id: Uuid,
) -> AppResult<serde_json::Value> {
    let storage = state.storage.default_storage()?;

    let versions: Vec<EntityTypeVersion> = storage
        .list_typed(
            EntityTypeVersion::collection_name(),
            &QueryParams::default(),
        )
        .await?;

    let latest = versions
        .into_iter()
        .filter(|v| v.entity_type_id == entity_type_id)
        .max_by_key(|v| v.version);

    match latest {
        Some(version) => Ok(version.schema),
        None => Ok(serde_json::Value::Null),
    }
}

/// Get the storage backend for entities of a given EntityType
/// Falls back to default storage if EntityType has no storage_id set
async fn get_entity_storage(
    state: &AppState,
    entity_type_id: Uuid,
) -> AppResult<StdArc<dyn Storage>> {
    let default_storage = state.storage.default_storage()?;

    let entity_type: Option<EntityType> = default_storage
        .read_typed(EntityType::collection_name(), entity_type_id)
        .await?;

    match entity_type {
        Some(et) => state.storage.resolve(et.storage_id.as_deref()),
        None => Ok(default_storage),
    }
}

/// Fetch translation for a given entity version and locale
async fn get_entity_translation(
    state: &AppState,
    version_id: Uuid,
    tenant_id: Uuid,
    locale: &str,
) -> AppResult<Option<EntityTranslation>> {
    let storage = state.storage.default_storage()?;

    let translations: Vec<EntityTranslation> = storage
        .list_typed(
            EntityTranslation::collection_name(),
            &QueryParams::default(),
        )
        .await?;

    Ok(translations.into_iter().find(|t| {
        t.entity_version_id == version_id
            && t.tenant_id == tenant_id
            && t.locale.to_lowercase() == locale.to_lowercase()
    }))
}

/// Apply translation to an EntityResponse if locale is provided and translation exists
async fn apply_entity_translation(
    state: &AppState,
    response: EntityResponse,
    tenant_id: Uuid,
    locale: Option<&str>,
) -> AppResult<EntityResponse> {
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
        get_entity_translation(state, response.version_id, tenant_id, locale).await?
    {
        Ok(response.with_translation(translation.data, locale.to_lowercase()))
    } else {
        Ok(response)
    }
}

pub async fn list_entities(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantPath>,
    Query(params): Query<EntityListParams>,
) -> AppResult<Json<PaginatedResponse<EntityResponse>>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let entities: Vec<Entity> = storage
        .list_typed(Entity::collection_name(), &QueryParams::default())
        .await?;

    let entities: Vec<Entity> = entities
        .into_iter()
        .filter(|e| e.tenant_id == tenant_id)
        .collect();

    let mut responses = Vec::new();

    for entity in entities {
        if let Some(version) =
            get_latest_version(&state, entity.id, params.environment_id).await?
        {
            if should_include_entity(&state, &entity, &version, &params).await? {
                let mut response = EntityResponse::from_parts(&entity, &version);

                // Apply translation if locale is provided
                if let Some(ref locale) = params.locale {
                    response = apply_entity_translation(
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
    }

    let total = responses.len();
    let offset = params.offset();
    let limit = params.limit();
    let responses: Vec<EntityResponse> =
        responses.into_iter().skip(offset).take(limit).collect();

    Ok(Json(PaginatedResponse::new(
        responses,
        total,
        params.page.unwrap_or(1),
        limit,
    )))
}

async fn should_include_entity(
    state: &AppState,
    entity: &Entity,
    version: &EntityVersion,
    params: &EntityListParams,
) -> AppResult<bool> {
    let storage = state.storage.default_storage()?;

    // Filter by namespace
    if let Some(namespace_id) = params.namespace_id {
        if !entity.namespace_ids.contains(&namespace_id) {
            return Ok(false);
        }
    }

    // Filter by namespace external_id
    if let Some(ref namespace_ext) = params.namespace {
        let namespaces: Vec<Namespace> = storage
            .list_typed(Namespace::collection_name(), &QueryParams::default())
            .await?;

        let ns = namespaces
            .into_iter()
            .find(|ns| ns.external_id == *namespace_ext && ns.tenant_id == entity.tenant_id);

        match ns {
            Some(ns) => {
                if !entity.namespace_ids.contains(&ns.id) {
                    return Ok(false);
                }
            }
            None => return Ok(false),
        }
    }

    // Filter by status
    if let Some(ref status_filter) = params.status {
        let entity_status = version.status.to_string();
        if !entity_status.eq_ignore_ascii_case(status_filter) {
            return Ok(false);
        }
    }

    // Filter by scheduled status
    if let Some(ref scheduled_status_filter) = params.scheduled_status {
        let scheduled_status = version.scheduled_status();
        if !scheduled_status.to_string().eq_ignore_ascii_case(scheduled_status_filter) {
            return Ok(false);
        }
    }

    // Handle include_scheduled and include_expired flags
    let scheduled_status = version.scheduled_status();
    let include_scheduled = params.include_scheduled.unwrap_or(true);
    let include_expired = params.include_expired.unwrap_or(true);

    if !include_scheduled && scheduled_status == ScheduledStatus::Scheduled {
        return Ok(false);
    }

    if !include_expired && scheduled_status == ScheduledStatus::Expired {
        return Ok(false);
    }

    // Filter by expiring_days - only include entities expiring within N days
    if let Some(days) = params.expiring_days {
        let now = Utc::now();
        let cutoff = now + Duration::days(days as i64);

        match version.unpublish_at {
            Some(unpublish_at) if unpublish_at > now && unpublish_at <= cutoff => {}
            _ => return Ok(false),
        }
    }

    // Full-text search
    if let Some(ref query) = params.q {
        let query_lower = query.to_lowercase();
        let mut matches = false;

        // Search in external_id
        if entity.external_id.to_lowercase().contains(&query_lower) {
            matches = true;
        }

        // Search in data (JSON)
        if !matches {
            matches = search_in_json(&version.data, &query_lower);
        }

        if !matches {
            return Ok(false);
        }
    }

    let external_ids = params.parse_external_ids();

    if !external_ids.is_empty() && !external_ids.contains(&entity.external_id) {
        return Ok(false);
    }

    let mut category_ids = params.parse_category_ids();
    let category_external_ids = params.parse_category_external_ids();
    let had_category_external_ids = !category_external_ids.is_empty();
    let initial_category_ids_count = category_ids.len();

    if had_category_external_ids {
        let categories: Vec<Category> = storage
            .list_typed(Category::collection_name(), &QueryParams::default())
            .await?;

        for cat in categories {
            if category_external_ids.contains(&cat.external_id) && !category_ids.contains(&cat.id) {
                category_ids.push(cat.id);
            }
        }

        // If category_external_ids was specified but no matching categories were found,
        // this entity should not match (unless category_ids were also provided)
        if category_ids.len() == initial_category_ids_count {
            return Ok(false);
        }
    }

    if !category_ids.is_empty()
        && !version
            .category_ids
            .iter()
            .any(|cid| category_ids.contains(cid))
    {
        return Ok(false);
    }

    Ok(true)
}

/// Recursively search for a query string within JSON data
fn search_in_json(value: &serde_json::Value, query: &str) -> bool {
    match value {
        serde_json::Value::String(s) => s.to_lowercase().contains(query),
        serde_json::Value::Number(n) => n.to_string().contains(query),
        serde_json::Value::Bool(b) => b.to_string().contains(query),
        serde_json::Value::Array(arr) => arr.iter().any(|v| search_in_json(v, query)),
        serde_json::Value::Object(obj) => {
            obj.keys().any(|k| k.to_lowercase().contains(query))
                || obj.values().any(|v| search_in_json(v, query))
        }
        serde_json::Value::Null => false,
    }
}

pub async fn get_entity(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantResourcePath>,
    Query(params): Query<EntityListParams>,
) -> AppResult<Json<EntityResponse>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let entity: Entity = storage
        .read_typed(Entity::collection_name(), path.id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Entity {} not found", path.id)))?;

    if entity.tenant_id != tenant_id {
        return Err(AppError::NotFound(format!("Entity {} not found", path.id)));
    }

    let version = get_latest_version(&state, entity.id, params.environment_id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Entity {} not found", path.id)))?;

    let response = EntityResponse::from_parts(&entity, &version);

    // Apply translation if locale is provided
    let response = apply_entity_translation(
        &state,
        response,
        tenant_id,
        params.locale.as_deref(),
    )
    .await?;

    Ok(Json(response))
}

pub async fn create_entity(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantPath>,
    Json(req): Json<CreateEntityRequest>,
) -> AppResult<(StatusCode, Json<EntityResponse>)> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let default_storage = state.storage.default_storage()?;

    let entity_type: EntityType = default_storage
        .read_typed(EntityType::collection_name(), req.entity_type_id)
        .await?
        .ok_or_else(|| {
            AppError::Validation(format!("EntityType {} not found", req.entity_type_id))
        })?;

    if entity_type.tenant_id != tenant_id {
        return Err(AppError::Validation(format!(
            "EntityType {} not found",
            req.entity_type_id
        )));
    }

    let schema = get_entity_type_schema(&state, req.entity_type_id).await?;
    validate_against_schema(&schema, &req.data)?;

    let entity_storage = get_entity_storage(&state, req.entity_type_id).await?;

    let mut entity = Entity::new(tenant_id, req.entity_type_id);

    if let Some(ref ext_id) = req.external_id {
        validate_external_id(ext_id)?;
        entity.external_id = ext_id.clone();
    }

    // Resolve namespace_ids from external_ids or UUIDs
    if let Some(ref ns_ids) = req.namespace_ids {
        entity.namespace_ids = resolve_namespace_ids(&state, tenant_id, ns_ids).await?;
    }

    entity_storage
        .create_typed(Entity::collection_name(), entity.id, &entity)
        .await?;

    let mut version = EntityVersion::new(tenant_id, entity.id, 1, req.data);

    if let Some(status) = req.status {
        version.status = status;
    }

    if let Some(category_ids) = req.category_ids {
        version.category_ids = category_ids;
    }

    if let Some(tag_ids) = req.tag_ids {
        version.tag_ids = tag_ids;
    }

    if let Some(attachment_ids) = req.attachment_ids {
        version.attachment_ids = attachment_ids;
    }

    if let Some(env_ids) = req.environment_ids {
        version.environment_ids = env_ids;
    }

    // Handle scheduling fields
    version.publish_at = req.publish_at;
    version.unpublish_at = req.unpublish_at;

    // Validate schedule
    version.validate_schedule().map_err(AppError::Validation)?;

    entity_storage
        .create_typed(EntityVersion::collection_name(), version.id, &version)
        .await?;

    Ok((StatusCode::CREATED, Json(EntityResponse::from_parts(&entity, &version))))
}

pub async fn update_entity(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantResourcePath>,
    Json(req): Json<UpdateEntityRequest>,
) -> AppResult<Json<EntityResponse>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let mut entity: Entity = storage
        .read_typed(Entity::collection_name(), path.id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Entity {} not found", path.id)))?;

    if entity.tenant_id != tenant_id {
        return Err(AppError::NotFound(format!("Entity {} not found", path.id)));
    }

    if let Some(ref ext_id) = req.external_id {
        validate_external_id(ext_id)?;
        entity.external_id = ext_id.clone();
    }

    // Resolve and update namespace_ids
    if let Some(ref ns_ids) = req.namespace_ids {
        entity.namespace_ids = resolve_namespace_ids(&state, tenant_id, ns_ids).await?;
    }

    entity.updated_at = Utc::now();

    storage
        .update_typed(Entity::collection_name(), path.id, &entity)
        .await?;

    let current_version = get_latest_version(&state, entity.id, None)
        .await?
        .ok_or_else(|| AppError::Internal("No version found for entity".to_string()))?;

    let new_version_num = current_version.version + 1;

    let data = if let Some(new_data) = req.data {
        let schema = get_entity_type_schema(&state, entity.entity_type_id).await?;
        validate_against_schema(&schema, &new_data)?;
        new_data
    } else {
        current_version.data
    };

    let mut new_version = EntityVersion::new(tenant_id, entity.id, new_version_num, data);

    new_version.status = req.status.unwrap_or(current_version.status);

    new_version.category_ids = req.category_ids.unwrap_or(current_version.category_ids);

    new_version.tag_ids = req.tag_ids.unwrap_or(current_version.tag_ids);

    new_version.attachment_ids = req
        .attachment_ids
        .unwrap_or(current_version.attachment_ids);

    new_version.environment_ids = req
        .environment_ids
        .unwrap_or(current_version.environment_ids);

    new_version.author_id = current_version.author_id;

    if new_version.status == EntityStatus::Published && current_version.published_at.is_some() {
        new_version.published_at = current_version.published_at;
    } else if new_version.status == EntityStatus::Published {
        new_version.published_at = Some(Utc::now());
    }

    // Handle scheduling fields - inherit from current version if not explicitly set
    new_version.publish_at = req.publish_at.or(current_version.publish_at);
    new_version.unpublish_at = req.unpublish_at.or(current_version.unpublish_at);

    // Validate schedule
    new_version
        .validate_schedule()
        .map_err(AppError::Validation)?;

    storage
        .create_typed(EntityVersion::collection_name(), new_version.id, &new_version)
        .await?;

    Ok(Json(EntityResponse::from_parts(&entity, &new_version)))
}

pub async fn delete_entity(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantResourcePath>,
) -> AppResult<StatusCode> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let entity: Option<Entity> = storage
        .read_typed(Entity::collection_name(), path.id)
        .await?;

    if let Some(ref e) = entity {
        if e.tenant_id != tenant_id {
            return Err(AppError::NotFound(format!("Entity {} not found", path.id)));
        }
    } else {
        return Err(AppError::NotFound(format!("Entity {} not found", path.id)));
    }

    let versions = get_all_versions(&state, path.id).await?;

    for version in versions {
        storage
            .delete(EntityVersion::collection_name(), version.id)
            .await?;
    }

    let deleted = storage.delete(Entity::collection_name(), path.id).await?;

    if !deleted {
        return Err(AppError::NotFound(format!("Entity {} not found", path.id)));
    }

    Ok(StatusCode::NO_CONTENT)
}

pub async fn list_entity_versions(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantResourcePath>,
) -> AppResult<Json<Vec<EntityVersionResponse>>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let entity: Entity = storage
        .read_typed(Entity::collection_name(), path.id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Entity {} not found", path.id)))?;

    if entity.tenant_id != tenant_id {
        return Err(AppError::NotFound(format!("Entity {} not found", path.id)));
    }

    let mut versions = get_all_versions(&state, path.id).await?;
    versions.sort_by_key(|v| v.version);

    let responses: Vec<EntityVersionResponse> = versions
        .into_iter()
        .map(EntityVersionResponse::from)
        .collect();

    Ok(Json(responses))
}

pub async fn get_entity_version(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantVersionPath>,
) -> AppResult<Json<EntityVersionResponse>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let entity: Entity = storage
        .read_typed(Entity::collection_name(), path.id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Entity {} not found", path.id)))?;

    if entity.tenant_id != tenant_id {
        return Err(AppError::NotFound(format!("Entity {} not found", path.id)));
    }

    let versions = get_all_versions(&state, path.id).await?;

    let version = versions
        .into_iter()
        .find(|v| v.version == path.version)
        .ok_or_else(|| {
            AppError::NotFound(format!(
                "Entity {} version {} not found",
                path.id, path.version
            ))
        })?;

    Ok(Json(EntityVersionResponse::from(version)))
}

pub async fn promote_entity(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantResourcePath>,
    Json(req): Json<EntityPromoteRequest>,
) -> AppResult<Json<EntityVersionResponse>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    // Validate environment exists
    let environment: Option<Environment> = storage
        .read_typed(Environment::collection_name(), req.environment_id)
        .await?;

    let environment =
        environment.ok_or_else(|| AppError::NotFound("Environment not found".to_string()))?;

    if environment.tenant_id != tenant_id {
        return Err(AppError::NotFound("Environment not found".to_string()));
    }

    let entity: Entity = storage
        .read_typed(Entity::collection_name(), path.id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Entity {} not found", path.id)))?;

    if entity.tenant_id != tenant_id {
        return Err(AppError::NotFound(format!("Entity {} not found", path.id)));
    }

    let versions = get_all_versions(&state, path.id).await?;

    let mut version = versions
        .into_iter()
        .find(|v| v.version == req.version)
        .ok_or_else(|| {
            AppError::NotFound(format!(
                "Entity {} version {} not found",
                path.id, req.version
            ))
        })?;

    if !version.environment_ids.contains(&req.environment_id) {
        version.environment_ids.push(req.environment_id);

        storage
            .update_typed(EntityVersion::collection_name(), version.id, &version)
            .await?;
    }

    Ok(Json(EntityVersionResponse::from(version)))
}

pub async fn demote_entity(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantResourcePath>,
    Json(req): Json<EntityDemoteRequest>,
) -> AppResult<Json<EntityVersionResponse>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    // Validate environment exists
    let environment: Option<Environment> = storage
        .read_typed(Environment::collection_name(), req.environment_id)
        .await?;

    let environment =
        environment.ok_or_else(|| AppError::NotFound("Environment not found".to_string()))?;

    if environment.tenant_id != tenant_id {
        return Err(AppError::NotFound("Environment not found".to_string()));
    }

    let entity: Entity = storage
        .read_typed(Entity::collection_name(), path.id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Entity {} not found", path.id)))?;

    if entity.tenant_id != tenant_id {
        return Err(AppError::NotFound(format!("Entity {} not found", path.id)));
    }

    let versions = get_all_versions(&state, path.id).await?;

    let mut version = versions
        .into_iter()
        .find(|v| v.version == req.version)
        .ok_or_else(|| {
            AppError::NotFound(format!(
                "Entity {} version {} not found",
                path.id, req.version
            ))
        })?;

    version
        .environment_ids
        .retain(|&id| id != req.environment_id);

    storage
        .update_typed(EntityVersion::collection_name(), version.id, &version)
        .await?;

    Ok(Json(EntityVersionResponse::from(version)))
}

// Schedule management endpoints

/// Set or update schedule for an entity
pub async fn set_entity_schedule(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantResourcePath>,
    Json(req): Json<EntityScheduleRequest>,
) -> AppResult<Json<EntityResponse>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let entity: Entity = storage
        .read_typed(Entity::collection_name(), path.id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Entity {} not found", path.id)))?;

    if entity.tenant_id != tenant_id {
        return Err(AppError::NotFound(format!("Entity {} not found", path.id)));
    }

    let mut version = get_latest_version(&state, entity.id, None)
        .await?
        .ok_or_else(|| AppError::Internal("No version found for entity".to_string()))?;

    // Update schedule
    version.publish_at = req.publish_at;
    version.unpublish_at = req.unpublish_at;

    // Validate schedule
    version.validate_schedule().map_err(AppError::Validation)?;

    storage
        .update_typed(EntityVersion::collection_name(), version.id, &version)
        .await?;

    Ok(Json(EntityResponse::from_parts(&entity, &version)))
}

/// Clear schedule for an entity
pub async fn clear_entity_schedule(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantResourcePath>,
) -> AppResult<Json<EntityResponse>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let entity: Entity = storage
        .read_typed(Entity::collection_name(), path.id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Entity {} not found", path.id)))?;

    if entity.tenant_id != tenant_id {
        return Err(AppError::NotFound(format!("Entity {} not found", path.id)));
    }

    let mut version = get_latest_version(&state, entity.id, None)
        .await?
        .ok_or_else(|| AppError::Internal("No version found for entity".to_string()))?;

    // Clear schedule
    version.publish_at = None;
    version.unpublish_at = None;

    storage
        .update_typed(EntityVersion::collection_name(), version.id, &version)
        .await?;

    Ok(Json(EntityResponse::from_parts(&entity, &version)))
}

/// List all scheduled entities (those with publish_at or unpublish_at set)
pub async fn list_scheduled_entities(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantPath>,
    Query(params): Query<EntityListParams>,
) -> AppResult<Json<PaginatedResponse<EntityResponse>>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let entities: Vec<Entity> = storage
        .list_typed(Entity::collection_name(), &QueryParams::default())
        .await?;

    let entities: Vec<Entity> = entities
        .into_iter()
        .filter(|e| e.tenant_id == tenant_id)
        .collect();

    let mut responses = Vec::new();

    for entity in entities {
        if let Some(version) =
            get_latest_version(&state, entity.id, params.environment_id).await?
        {
            // Only include entities with scheduling set
            if version.publish_at.is_some() || version.unpublish_at.is_some() {
                let response = EntityResponse::from_parts(&entity, &version);
                responses.push(response);
            }
        }
    }

    let total = responses.len();
    let offset = params.offset();
    let limit = params.limit();
    let responses: Vec<EntityResponse> =
        responses.into_iter().skip(offset).take(limit).collect();

    Ok(Json(PaginatedResponse::new(
        responses,
        total,
        params.page.unwrap_or(1),
        limit,
    )))
}

/// List entities expiring within N days
pub async fn list_expiring_entities(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantPath>,
    Query(params): Query<ExpiringEntitiesParams>,
) -> AppResult<Json<PaginatedResponse<EntityResponse>>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let days = params.days.unwrap_or(7);
    let now = Utc::now();
    let cutoff = now + Duration::days(days as i64);

    let entities: Vec<Entity> = storage
        .list_typed(Entity::collection_name(), &QueryParams::default())
        .await?;

    let entities: Vec<Entity> = entities
        .into_iter()
        .filter(|e| e.tenant_id == tenant_id)
        .collect();

    let mut responses = Vec::new();

    for entity in entities {
        if let Some(version) = get_latest_version(&state, entity.id, None).await? {
            // Include entities with unpublish_at within the specified days
            if let Some(unpublish_at) = version.unpublish_at {
                if unpublish_at > now && unpublish_at <= cutoff {
                    let response = EntityResponse::from_parts(&entity, &version);
                    responses.push(response);
                }
            }
        }
    }

    // Sort by unpublish_at ascending
    responses.sort_by(|a, b| a.unpublish_at.cmp(&b.unpublish_at));

    let total = responses.len();
    let page = params.page.unwrap_or(1);
    let per_page = params.per_page.unwrap_or(20).min(100);
    let offset = (page.max(1) - 1) * per_page;
    let responses: Vec<EntityResponse> =
        responses.into_iter().skip(offset).take(per_page).collect();

    Ok(Json(PaginatedResponse::new(responses, total, page, per_page)))
}

/// Set schedule for multiple entities at once
pub async fn bulk_schedule_entities(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantPath>,
    Json(req): Json<BulkScheduleRequest>,
) -> AppResult<Json<BulkScheduleResponse>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let mut updated_ids = Vec::new();
    let mut failed_ids = Vec::new();

    for entity_id in req.entity_ids {
        let entity_result: Option<Entity> = storage
            .read_typed(Entity::collection_name(), entity_id)
            .await
            .ok()
            .flatten();

        let Some(entity) = entity_result else {
            failed_ids.push(entity_id);
            continue;
        };

        if entity.tenant_id != tenant_id {
            failed_ids.push(entity_id);
            continue;
        }

        let version_result = get_latest_version(&state, entity.id, None).await;

        let Ok(Some(mut version)) = version_result else {
            failed_ids.push(entity_id);
            continue;
        };

        if req.clear {
            version.publish_at = None;
            version.unpublish_at = None;
        } else {
            version.publish_at = req.publish_at;
            version.unpublish_at = req.unpublish_at;

            if version.validate_schedule().is_err() {
                failed_ids.push(entity_id);
                continue;
            }
        }

        if storage
            .update_typed(EntityVersion::collection_name(), version.id, &version)
            .await
            .is_ok()
        {
            updated_ids.push(entity_id);
        } else {
            failed_ids.push(entity_id);
        }
    }

    Ok(Json(BulkScheduleResponse {
        updated: updated_ids.len(),
        updated_ids,
        failed_ids,
    }))
}
