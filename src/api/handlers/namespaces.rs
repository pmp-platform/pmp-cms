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
        CreateNamespaceRequest, NamespaceResponse, PaginatedResponse, PaginationParams,
        UpdateNamespaceRequest,
    },
    domain::{Namespace, Tenant},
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

pub async fn list_namespaces(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantPath>,
    Query(params): Query<PaginationParams>,
) -> AppResult<Json<PaginatedResponse<NamespaceResponse>>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let query_params = QueryParams {
        limit: Some(params.limit()),
        offset: Some(params.offset()),
        order_by: params.order_by.clone(),
        order_desc: params.order_desc.unwrap_or(false),
        ..Default::default()
    };

    let namespaces: Vec<Namespace> = storage
        .list_typed(Namespace::collection_name(), &query_params)
        .await?;

    let namespaces: Vec<Namespace> = namespaces
        .into_iter()
        .filter(|ns| ns.tenant_id == tenant_id)
        .collect();

    let total = namespaces.len();
    let response = namespaces.into_iter().map(NamespaceResponse::from).collect();

    Ok(Json(PaginatedResponse::new(
        response,
        total,
        params.page.unwrap_or(1),
        params.limit(),
    )))
}

pub async fn get_namespace(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantResourcePath>,
) -> AppResult<Json<NamespaceResponse>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;

    let namespace =
        find_namespace_by_id_or_external(&state, tenant_id, &path.id.to_string()).await?;

    if namespace.tenant_id != tenant_id {
        return Err(AppError::NotFound(format!(
            "Namespace {} not found",
            path.id
        )));
    }

    Ok(Json(NamespaceResponse::from(namespace)))
}

pub async fn create_namespace(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantPath>,
    Json(req): Json<CreateNamespaceRequest>,
) -> AppResult<(StatusCode, Json<NamespaceResponse>)> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let mut namespace = Namespace::new(tenant_id, req.name);

    if let Some(ref ext_id) = req.external_id {
        validate_external_id(ext_id)?;
        namespace.external_id = ext_id.clone();
    }

    if let Some(description) = req.description {
        namespace.description = Some(description);
    }

    storage
        .create_typed(Namespace::collection_name(), namespace.id, &namespace)
        .await?;

    Ok((StatusCode::CREATED, Json(NamespaceResponse::from(namespace))))
}

pub async fn update_namespace(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantResourcePath>,
    Json(req): Json<UpdateNamespaceRequest>,
) -> AppResult<Json<NamespaceResponse>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let mut namespace =
        find_namespace_by_id_or_external(&state, tenant_id, &path.id.to_string()).await?;

    if namespace.tenant_id != tenant_id {
        return Err(AppError::NotFound(format!(
            "Namespace {} not found",
            path.id
        )));
    }

    if let Some(ref ext_id) = req.external_id {
        validate_external_id(ext_id)?;
        namespace.external_id = ext_id.clone();
    }

    if let Some(name) = req.name {
        namespace.name = name;
    }

    if let Some(description) = req.description {
        namespace.description = Some(description);
    }

    namespace.updated_at = Utc::now();

    storage
        .update_typed(Namespace::collection_name(), namespace.id, &namespace)
        .await?;

    Ok(Json(NamespaceResponse::from(namespace)))
}

pub async fn delete_namespace(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantResourcePath>,
) -> AppResult<StatusCode> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let namespace =
        find_namespace_by_id_or_external(&state, tenant_id, &path.id.to_string()).await?;

    if namespace.tenant_id != tenant_id {
        return Err(AppError::NotFound(format!(
            "Namespace {} not found",
            path.id
        )));
    }

    let deleted = storage
        .delete(Namespace::collection_name(), namespace.id)
        .await?;

    if !deleted {
        return Err(AppError::NotFound(format!(
            "Namespace {} not found",
            path.id
        )));
    }

    Ok(StatusCode::NO_CONTENT)
}

/// Find namespace by ID (UUID) or external_id (String)
async fn find_namespace_by_id_or_external(
    state: &AppState,
    tenant_id: Uuid,
    id_or_external: &str,
) -> AppResult<Namespace> {
    let storage = state.storage.default_storage()?;

    // Try parsing as UUID first
    if let Ok(uuid) = Uuid::parse_str(id_or_external) {
        if let Some(namespace) = storage
            .read_typed::<Namespace>(Namespace::collection_name(), uuid)
            .await?
        {
            if namespace.tenant_id == tenant_id {
                return Ok(namespace);
            }
        }
    }

    // Fall back to external_id lookup
    let namespaces: Vec<Namespace> = storage
        .list_typed(Namespace::collection_name(), &QueryParams::default())
        .await?;

    namespaces
        .into_iter()
        .find(|ns| ns.tenant_id == tenant_id && ns.external_id == id_or_external)
        .ok_or_else(|| AppError::NotFound(format!("Namespace '{}' not found", id_or_external)))
}

/// Resolve namespace external_ids to UUIDs
pub async fn resolve_namespace_ids(
    state: &AppState,
    tenant_id: Uuid,
    external_ids: &[String],
) -> AppResult<Vec<Uuid>> {
    if external_ids.is_empty() {
        return Ok(Vec::new());
    }

    let storage = state.storage.default_storage()?;

    let namespaces: Vec<Namespace> = storage
        .list_typed(Namespace::collection_name(), &QueryParams::default())
        .await?;

    let mut result = Vec::new();

    for ext_id in external_ids {
        // Try parsing as UUID first
        if let Ok(uuid) = Uuid::parse_str(ext_id) {
            if namespaces
                .iter()
                .any(|ns| ns.id == uuid && ns.tenant_id == tenant_id)
            {
                result.push(uuid);
                continue;
            }
        }

        // Fall back to external_id lookup
        if let Some(ns) = namespaces
            .iter()
            .find(|ns| ns.tenant_id == tenant_id && ns.external_id == *ext_id)
        {
            result.push(ns.id);
        } else {
            return Err(AppError::NotFound(format!(
                "Namespace '{}' not found",
                ext_id
            )));
        }
    }

    Ok(result)
}
