use std::sync::Arc;

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use chrono::Utc;

use crate::{
    api::dto::{
        CreateTenantRequest, PaginatedResponse, PaginationParams, TenantResponse,
        UpdateTenantRequest,
    },
    domain::Tenant,
    error::{AppError, AppResult},
    storage::{QueryParams, StorageExt},
    validation::validate_external_id,
    AppState,
};

pub async fn list_tenants(
    State(state): State<Arc<AppState>>,
    Query(params): Query<PaginationParams>,
) -> AppResult<Json<PaginatedResponse<TenantResponse>>> {
    let storage = state.storage.default_storage()?;

    let query_params = QueryParams {
        limit: Some(params.limit()),
        offset: Some(params.offset()),
        order_by: params.order_by.clone(),
        order_desc: params.order_desc.unwrap_or(false),
        ..Default::default()
    };

    let tenants: Vec<Tenant> = storage
        .list_typed(Tenant::collection_name(), &query_params)
        .await?;

    let total = storage
        .count(Tenant::collection_name(), &QueryParams::default())
        .await?;

    let response = tenants.into_iter().map(TenantResponse::from).collect();

    Ok(Json(PaginatedResponse::new(
        response,
        total,
        params.page.unwrap_or(1),
        params.limit(),
    )))
}

pub async fn get_tenant(
    State(state): State<Arc<AppState>>,
    Path(tenant_external_id): Path<String>,
) -> AppResult<Json<TenantResponse>> {
    let storage = state.storage.default_storage()?;
    let tenant = find_tenant_by_external_id(storage.as_ref(), &tenant_external_id).await?;

    Ok(Json(TenantResponse::from(tenant)))
}

pub async fn create_tenant(
    State(state): State<Arc<AppState>>,
    Json(req): Json<CreateTenantRequest>,
) -> AppResult<(StatusCode, Json<TenantResponse>)> {
    let storage = state.storage.default_storage()?;

    let mut tenant = Tenant::new(req.name);

    if let Some(ref ext_id) = req.external_id {
        validate_external_id(ext_id)?;
        tenant.external_id = ext_id.clone();
    }

    tenant.description = req.description;

    storage
        .create_typed(Tenant::collection_name(), tenant.id, &tenant)
        .await?;

    Ok((StatusCode::CREATED, Json(TenantResponse::from(tenant))))
}

pub async fn update_tenant(
    State(state): State<Arc<AppState>>,
    Path(tenant_external_id): Path<String>,
    Json(req): Json<UpdateTenantRequest>,
) -> AppResult<Json<TenantResponse>> {
    let storage = state.storage.default_storage()?;

    let mut tenant = find_tenant_by_external_id(storage.as_ref(), &tenant_external_id).await?;

    if let Some(ref ext_id) = req.external_id {
        validate_external_id(ext_id)?;
        tenant.external_id = ext_id.clone();
    }

    if let Some(name) = req.name {
        tenant.name = name;
    }

    if let Some(description) = req.description {
        tenant.description = Some(description);
    }

    tenant.updated_at = Utc::now();

    storage
        .update_typed(Tenant::collection_name(), tenant.id, &tenant)
        .await?;

    Ok(Json(TenantResponse::from(tenant)))
}

pub async fn delete_tenant(
    State(state): State<Arc<AppState>>,
    Path(tenant_external_id): Path<String>,
) -> AppResult<StatusCode> {
    let storage = state.storage.default_storage()?;

    let tenant = find_tenant_by_external_id(storage.as_ref(), &tenant_external_id).await?;
    let deleted = storage.delete(Tenant::collection_name(), tenant.id).await?;

    if !deleted {
        return Err(AppError::NotFound(format!(
            "Tenant {} not found",
            tenant_external_id
        )));
    }

    Ok(StatusCode::NO_CONTENT)
}

async fn find_tenant_by_external_id(
    storage: &dyn crate::storage::Storage,
    external_id: &str,
) -> AppResult<Tenant> {
    let tenants: Vec<Tenant> = storage
        .list_typed(Tenant::collection_name(), &QueryParams::default())
        .await?;

    tenants
        .into_iter()
        .find(|t| t.external_id == external_id)
        .ok_or_else(|| AppError::NotFound(format!("Tenant '{}' not found", external_id)))
}
