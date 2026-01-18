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
        CreateEntityTypeRequest, EntityTypeDemoteRequest, EntityTypePromoteRequest,
        EntityTypeResponse, EntityTypeVersionResponse, EnvironmentQuery, PaginatedResponse,
        PaginationParams, UpdateEntityTypeRequest,
    },
    domain::{EntityType, EntityTypeVersion, Environment, Tenant},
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
    entity_type_id: Uuid,
    environment_id: Option<Uuid>,
) -> AppResult<Option<EntityTypeVersion>> {
    let storage = state.storage.default_storage()?;

    let versions: Vec<EntityTypeVersion> = storage
        .list_typed(
            EntityTypeVersion::collection_name(),
            &QueryParams::default(),
        )
        .await?;

    let mut versions: Vec<EntityTypeVersion> = versions
        .into_iter()
        .filter(|v| v.entity_type_id == entity_type_id)
        .collect();

    if let Some(env_id) = environment_id {
        versions.retain(|v| v.environment_ids.contains(&env_id));
    }

    Ok(versions.into_iter().max_by_key(|v| v.version))
}

async fn get_all_versions(
    state: &AppState,
    entity_type_id: Uuid,
) -> AppResult<Vec<EntityTypeVersion>> {
    let storage = state.storage.default_storage()?;

    let versions: Vec<EntityTypeVersion> = storage
        .list_typed(
            EntityTypeVersion::collection_name(),
            &QueryParams::default(),
        )
        .await?;

    let versions: Vec<EntityTypeVersion> = versions
        .into_iter()
        .filter(|v| v.entity_type_id == entity_type_id)
        .collect();

    Ok(versions)
}

pub async fn list_entity_types(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantPath>,
    Query(params): Query<PaginationParams>,
    Query(env_query): Query<EnvironmentQuery>,
) -> AppResult<Json<PaginatedResponse<EntityTypeResponse>>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let entity_types: Vec<EntityType> = storage
        .list_typed(EntityType::collection_name(), &QueryParams::default())
        .await?;

    let entity_types: Vec<EntityType> = entity_types
        .into_iter()
        .filter(|et| et.tenant_id == tenant_id)
        .collect();

    let mut responses = Vec::new();

    for entity_type in entity_types {
        if let Some(version) =
            get_latest_version(&state, entity_type.id, env_query.environment_id).await?
        {
            responses.push(EntityTypeResponse::from_parts(&entity_type, &version));
        }
    }

    let total = responses.len();
    let offset = params.offset();
    let limit = params.limit();
    let responses: Vec<EntityTypeResponse> =
        responses.into_iter().skip(offset).take(limit).collect();

    Ok(Json(PaginatedResponse::new(
        responses,
        total,
        params.page.unwrap_or(1),
        limit,
    )))
}

pub async fn get_entity_type(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantResourcePath>,
    Query(env_query): Query<EnvironmentQuery>,
) -> AppResult<Json<EntityTypeResponse>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let entity_type: EntityType = storage
        .read_typed(EntityType::collection_name(), path.id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("EntityType {} not found", path.id)))?;

    if entity_type.tenant_id != tenant_id {
        return Err(AppError::NotFound(format!(
            "EntityType {} not found",
            path.id
        )));
    }

    let version = get_latest_version(&state, entity_type.id, env_query.environment_id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("EntityType {} not found", path.id)))?;

    Ok(Json(EntityTypeResponse::from_parts(&entity_type, &version)))
}

pub async fn create_entity_type(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantPath>,
    Json(req): Json<CreateEntityTypeRequest>,
) -> AppResult<(StatusCode, Json<EntityTypeResponse>)> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    // Validate that schema is a JSON object
    if !req.schema.is_object() {
        return Err(AppError::Validation(
            "Schema must be a valid JSON object".to_string(),
        ));
    }

    let mut entity_type = EntityType::new(tenant_id);

    if let Some(ref ext_id) = req.external_id {
        validate_external_id(ext_id)?;
        entity_type.external_id = ext_id.clone();
    }

    storage
        .create_typed(EntityType::collection_name(), entity_type.id, &entity_type)
        .await?;

    let slug = req.slug.unwrap_or_else(|| slugify(&req.name));
    let mut version =
        EntityTypeVersion::new(tenant_id, entity_type.id, 1, req.name, slug, req.schema);

    version.description = req.description;
    version.form_schema = req.form_schema;
    version.relations = req.relations.unwrap_or_default();

    if let Some(env_ids) = req.environment_ids {
        version.environment_ids = env_ids;
    }

    storage
        .create_typed(
            EntityTypeVersion::collection_name(),
            version.id,
            &version,
        )
        .await?;

    Ok((StatusCode::CREATED, Json(EntityTypeResponse::from_parts(&entity_type, &version))))
}

pub async fn update_entity_type(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantResourcePath>,
    Json(req): Json<UpdateEntityTypeRequest>,
) -> AppResult<Json<EntityTypeResponse>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let mut entity_type: EntityType = storage
        .read_typed(EntityType::collection_name(), path.id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("EntityType {} not found", path.id)))?;

    if entity_type.tenant_id != tenant_id {
        return Err(AppError::NotFound(format!(
            "EntityType {} not found",
            path.id
        )));
    }

    if let Some(ref ext_id) = req.external_id {
        validate_external_id(ext_id)?;
        entity_type.external_id = ext_id.clone();
    }

    entity_type.updated_at = Utc::now();

    storage
        .update_typed(EntityType::collection_name(), path.id, &entity_type)
        .await?;

    let current_version = get_latest_version(&state, entity_type.id, None)
        .await?
        .ok_or_else(|| AppError::Internal("No version found for entity type".to_string()))?;

    let new_version_num = current_version.version + 1;

    let name = req.name.unwrap_or(current_version.name);
    let slug = req.slug.unwrap_or_else(|| current_version.slug.clone());
    let schema = req.schema.unwrap_or(current_version.schema);

    let mut new_version =
        EntityTypeVersion::new(tenant_id, entity_type.id, new_version_num, name, slug, schema);

    new_version.description = req.description.or(current_version.description);
    new_version.form_schema = req.form_schema.or(current_version.form_schema);
    new_version.relations = req.relations.unwrap_or(current_version.relations);

    new_version.environment_ids = req
        .environment_ids
        .unwrap_or(current_version.environment_ids);

    storage
        .create_typed(
            EntityTypeVersion::collection_name(),
            new_version.id,
            &new_version,
        )
        .await?;

    Ok(Json(EntityTypeResponse::from_parts(
        &entity_type,
        &new_version,
    )))
}

pub async fn delete_entity_type(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantResourcePath>,
) -> AppResult<StatusCode> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let entity_type: Option<EntityType> = storage
        .read_typed(EntityType::collection_name(), path.id)
        .await?;

    if let Some(ref et) = entity_type {
        if et.tenant_id != tenant_id {
            return Err(AppError::NotFound(format!(
                "EntityType {} not found",
                path.id
            )));
        }
    } else {
        return Err(AppError::NotFound(format!(
            "EntityType {} not found",
            path.id
        )));
    }

    let versions = get_all_versions(&state, path.id).await?;

    for version in versions {
        storage
            .delete(EntityTypeVersion::collection_name(), version.id)
            .await?;
    }

    let deleted = storage
        .delete(EntityType::collection_name(), path.id)
        .await?;

    if !deleted {
        return Err(AppError::NotFound(format!(
            "EntityType {} not found",
            path.id
        )));
    }

    Ok(StatusCode::NO_CONTENT)
}

pub async fn list_entity_type_versions(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantResourcePath>,
) -> AppResult<Json<Vec<EntityTypeVersionResponse>>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let entity_type: EntityType = storage
        .read_typed(EntityType::collection_name(), path.id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("EntityType {} not found", path.id)))?;

    if entity_type.tenant_id != tenant_id {
        return Err(AppError::NotFound(format!(
            "EntityType {} not found",
            path.id
        )));
    }

    let mut versions = get_all_versions(&state, path.id).await?;
    versions.sort_by_key(|v| v.version);

    let responses: Vec<EntityTypeVersionResponse> = versions
        .into_iter()
        .map(EntityTypeVersionResponse::from)
        .collect();

    Ok(Json(responses))
}

pub async fn get_entity_type_version(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantVersionPath>,
) -> AppResult<Json<EntityTypeVersionResponse>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let entity_type: EntityType = storage
        .read_typed(EntityType::collection_name(), path.id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("EntityType {} not found", path.id)))?;

    if entity_type.tenant_id != tenant_id {
        return Err(AppError::NotFound(format!(
            "EntityType {} not found",
            path.id
        )));
    }

    let versions = get_all_versions(&state, path.id).await?;

    let version = versions
        .into_iter()
        .find(|v| v.version == path.version)
        .ok_or_else(|| {
            AppError::NotFound(format!(
                "EntityType {} version {} not found",
                path.id, path.version
            ))
        })?;

    Ok(Json(EntityTypeVersionResponse::from(version)))
}

pub async fn promote_entity_type(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantResourcePath>,
    Json(req): Json<EntityTypePromoteRequest>,
) -> AppResult<Json<EntityTypeVersionResponse>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let entity_type: EntityType = storage
        .read_typed(EntityType::collection_name(), path.id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("EntityType {} not found", path.id)))?;

    if entity_type.tenant_id != tenant_id {
        return Err(AppError::NotFound(format!(
            "EntityType {} not found",
            path.id
        )));
    }

    // Validate environment exists
    let environment: Option<Environment> = storage
        .read_typed(Environment::collection_name(), req.environment_id)
        .await?;

    let environment =
        environment.ok_or_else(|| AppError::NotFound("Environment not found".to_string()))?;

    if environment.tenant_id != tenant_id {
        return Err(AppError::NotFound("Environment not found".to_string()));
    }

    let versions = get_all_versions(&state, path.id).await?;

    let mut version = versions
        .into_iter()
        .find(|v| v.version == req.version)
        .ok_or_else(|| {
            AppError::NotFound(format!(
                "EntityType {} version {} not found",
                path.id, req.version
            ))
        })?;

    if !version.environment_ids.contains(&req.environment_id) {
        version.environment_ids.push(req.environment_id);

        storage
            .update_typed(EntityTypeVersion::collection_name(), version.id, &version)
            .await?;
    }

    Ok(Json(EntityTypeVersionResponse::from(version)))
}

pub async fn demote_entity_type(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantResourcePath>,
    Json(req): Json<EntityTypeDemoteRequest>,
) -> AppResult<Json<EntityTypeVersionResponse>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let entity_type: EntityType = storage
        .read_typed(EntityType::collection_name(), path.id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("EntityType {} not found", path.id)))?;

    if entity_type.tenant_id != tenant_id {
        return Err(AppError::NotFound(format!(
            "EntityType {} not found",
            path.id
        )));
    }

    // Validate environment exists
    let environment: Option<Environment> = storage
        .read_typed(Environment::collection_name(), req.environment_id)
        .await?;

    let environment =
        environment.ok_or_else(|| AppError::NotFound("Environment not found".to_string()))?;

    if environment.tenant_id != tenant_id {
        return Err(AppError::NotFound("Environment not found".to_string()));
    }

    let versions = get_all_versions(&state, path.id).await?;

    let mut version = versions
        .into_iter()
        .find(|v| v.version == req.version)
        .ok_or_else(|| {
            AppError::NotFound(format!(
                "EntityType {} version {} not found",
                path.id, req.version
            ))
        })?;

    version
        .environment_ids
        .retain(|&id| id != req.environment_id);

    storage
        .update_typed(EntityTypeVersion::collection_name(), version.id, &version)
        .await?;

    Ok(Json(EntityTypeVersionResponse::from(version)))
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
