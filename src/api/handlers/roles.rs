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
        CreateRoleRequest, PaginatedResponse, PaginationParams, RoleResponse, UpdateRoleRequest,
    },
    domain::{create_default_roles, Role, Tenant},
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

pub async fn list_roles(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantPath>,
    Query(params): Query<PaginationParams>,
) -> AppResult<Json<PaginatedResponse<RoleResponse>>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let query_params = QueryParams {
        limit: Some(params.limit()),
        offset: Some(params.offset()),
        order_by: params.order_by.clone(),
        order_desc: params.order_desc.unwrap_or(false),
        ..Default::default()
    };

    let roles: Vec<Role> = storage
        .list_typed(Role::collection_name(), &query_params)
        .await?;

    let roles: Vec<Role> = roles
        .into_iter()
        .filter(|r| r.tenant_id == tenant_id)
        .collect();

    let total = roles.len();

    let response = roles.into_iter().map(RoleResponse::from).collect();

    Ok(Json(PaginatedResponse::new(
        response,
        total,
        params.page.unwrap_or(1),
        params.limit(),
    )))
}

pub async fn get_role(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantResourcePath>,
) -> AppResult<Json<RoleResponse>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let role: Role = storage
        .read_typed(Role::collection_name(), path.id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Role {} not found", path.id)))?;

    if role.tenant_id != tenant_id {
        return Err(AppError::NotFound(format!("Role {} not found", path.id)));
    }

    Ok(Json(RoleResponse::from(role)))
}

pub async fn create_role(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantPath>,
    Json(req): Json<CreateRoleRequest>,
) -> AppResult<(StatusCode, Json<RoleResponse>)> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let mut role = Role::new(tenant_id, req.name);

    if let Some(ref ext_id) = req.external_id {
        validate_external_id(ext_id)?;
        role.external_id = ext_id.clone();
    }

    role.description = req.description;

    if let Some(permissions) = req.permissions {
        role.permissions = permissions.into_iter().map(Into::into).collect();
    }

    storage
        .create_typed(Role::collection_name(), role.id, &role)
        .await?;

    Ok((StatusCode::CREATED, Json(RoleResponse::from(role))))
}

pub async fn update_role(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantResourcePath>,
    Json(req): Json<UpdateRoleRequest>,
) -> AppResult<Json<RoleResponse>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let mut role: Role = storage
        .read_typed(Role::collection_name(), path.id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Role {} not found", path.id)))?;

    if role.tenant_id != tenant_id {
        return Err(AppError::NotFound(format!("Role {} not found", path.id)));
    }

    if let Some(ref ext_id) = req.external_id {
        validate_external_id(ext_id)?;
        role.external_id = ext_id.clone();
    }

    if let Some(name) = req.name {
        role.name = name;
    }

    if let Some(description) = req.description {
        role.description = Some(description);
    }

    if let Some(permissions) = req.permissions {
        role.permissions = permissions.into_iter().map(Into::into).collect();
    }

    role.updated_at = Utc::now();

    storage
        .update_typed(Role::collection_name(), path.id, &role)
        .await?;

    Ok(Json(RoleResponse::from(role)))
}

pub async fn delete_role(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantResourcePath>,
) -> AppResult<StatusCode> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let role: Option<Role> = storage.read_typed(Role::collection_name(), path.id).await?;

    if let Some(role) = role {
        if role.tenant_id != tenant_id {
            return Err(AppError::NotFound(format!("Role {} not found", path.id)));
        }
    } else {
        return Err(AppError::NotFound(format!("Role {} not found", path.id)));
    }

    let deleted = storage.delete(Role::collection_name(), path.id).await?;

    if !deleted {
        return Err(AppError::NotFound(format!("Role {} not found", path.id)));
    }

    Ok(StatusCode::NO_CONTENT)
}

/// Initialize default roles (admin, editor, author, viewer) for a tenant
pub async fn initialize_default_roles(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantPath>,
) -> AppResult<Json<serde_json::Value>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let existing_roles: Vec<Role> = storage
        .list_typed(Role::collection_name(), &QueryParams::default())
        .await?;

    let tenant_roles: Vec<&Role> = existing_roles
        .iter()
        .filter(|r| r.tenant_id == tenant_id)
        .collect();

    let existing_external_ids: Vec<&str> = tenant_roles
        .iter()
        .map(|r| r.external_id.as_str())
        .collect();

    let mut created = Vec::new();
    let mut skipped = Vec::new();

    let default_roles = create_default_roles(tenant_id);

    for role in default_roles {
        if existing_external_ids.contains(&role.external_id.as_str()) {
            skipped.push(role.external_id.clone());
        } else {
            storage
                .create_typed(Role::collection_name(), role.id, &role)
                .await?;
            created.push(role.external_id.clone());
        }
    }

    Ok(Json(serde_json::json!({
        "created": created,
        "skipped": skipped,
        "message": format!(
            "Created {} default roles, skipped {} (already exist)",
            created.len(),
            skipped.len()
        )
    })))
}
