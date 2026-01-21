use std::sync::Arc;

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use chrono::Utc;
use uuid::Uuid;

use super::paths::{TenantPath, TenantResourcePath};
use crate::{
    api::dto::{
        CreateEnvironmentRequest, EnvironmentResponse, PaginatedResponse, PaginationParams,
        UpdateEnvironmentRequest,
    },
    domain::{Environment, Tenant},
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

pub async fn list_environments(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantPath>,
    Query(params): Query<PaginationParams>,
) -> AppResult<Json<PaginatedResponse<EnvironmentResponse>>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let query_params = QueryParams {
        limit: Some(params.limit()),
        offset: Some(params.offset()),
        order_by: params.order_by.clone(),
        order_desc: params.order_desc.unwrap_or(false),
        ..Default::default()
    };

    let environments: Vec<Environment> = storage
        .list_typed(Environment::collection_name(), &query_params)
        .await?;

    let environments: Vec<Environment> = environments
        .into_iter()
        .filter(|e| e.tenant_id == tenant_id)
        .collect();

    let total = environments.len();

    let response = environments
        .into_iter()
        .map(EnvironmentResponse::from)
        .collect();

    Ok(Json(PaginatedResponse::new(
        response,
        total,
        params.page.unwrap_or(1),
        params.limit(),
    )))
}

pub async fn get_environment(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantResourcePath>,
) -> AppResult<Json<EnvironmentResponse>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let environment: Environment = storage
        .read_typed(Environment::collection_name(), path.id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Environment {} not found", path.id)))?;

    if environment.tenant_id != tenant_id {
        return Err(AppError::NotFound(format!(
            "Environment {} not found",
            path.id
        )));
    }

    Ok(Json(EnvironmentResponse::from(environment)))
}

pub async fn create_environment(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantPath>,
    Json(req): Json<CreateEnvironmentRequest>,
) -> AppResult<(StatusCode, Json<EnvironmentResponse>)> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let mut environment = Environment::new(tenant_id, req.name);

    if let Some(ref ext_id) = req.external_id {
        validate_external_id(ext_id)?;
        environment.external_id = ext_id.clone();
    }

    environment.description = req.description;

    if let Some(is_public) = req.is_public {
        environment.is_public = is_public;
    }

    storage
        .create_typed(Environment::collection_name(), environment.id, &environment)
        .await?;

    Ok((StatusCode::CREATED, Json(EnvironmentResponse::from(environment))))
}

pub async fn update_environment(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantResourcePath>,
    Json(req): Json<UpdateEnvironmentRequest>,
) -> AppResult<Json<EnvironmentResponse>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let mut environment: Environment = storage
        .read_typed(Environment::collection_name(), path.id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Environment {} not found", path.id)))?;

    if environment.tenant_id != tenant_id {
        return Err(AppError::NotFound(format!(
            "Environment {} not found",
            path.id
        )));
    }

    if let Some(ref ext_id) = req.external_id {
        validate_external_id(ext_id)?;
        environment.external_id = ext_id.clone();
    }

    if let Some(name) = req.name {
        environment.name = name;
    }

    if let Some(description) = req.description {
        environment.description = Some(description);
    }

    if let Some(is_public) = req.is_public {
        environment.is_public = is_public;
    }

    environment.updated_at = Utc::now();

    storage
        .update_typed(Environment::collection_name(), path.id, &environment)
        .await?;

    Ok(Json(EnvironmentResponse::from(environment)))
}

pub async fn delete_environment(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantResourcePath>,
) -> AppResult<StatusCode> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let environment: Option<Environment> = storage
        .read_typed(Environment::collection_name(), path.id)
        .await?;

    if let Some(environment) = environment {
        if environment.tenant_id != tenant_id {
            return Err(AppError::NotFound(format!(
                "Environment {} not found",
                path.id
            )));
        }
    } else {
        return Err(AppError::NotFound(format!(
            "Environment {} not found",
            path.id
        )));
    }

    let deleted = storage
        .delete(Environment::collection_name(), path.id)
        .await?;

    if !deleted {
        return Err(AppError::NotFound(format!(
            "Environment {} not found",
            path.id
        )));
    }

    Ok(StatusCode::NO_CONTENT)
}
