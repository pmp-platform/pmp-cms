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
        CreateUserGroupRequest, PaginatedResponse, PaginationParams, UpdateUserGroupRequest,
        UserGroupResponse,
    },
    domain::{Tenant, UserGroup},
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

async fn validate_parent_group(
    storage: &std::sync::Arc<dyn crate::storage::Storage>,
    tenant_id: Uuid,
    parent_id: Uuid,
) -> AppResult<()> {
    let parent: Option<UserGroup> = storage
        .read_typed(UserGroup::collection_name(), parent_id)
        .await?;

    match parent {
        Some(p) if p.tenant_id == tenant_id => Ok(()),
        Some(_) => Err(AppError::NotFound(format!(
            "Parent group {} not found",
            parent_id
        ))),
        None => Err(AppError::NotFound(format!(
            "Parent group {} not found",
            parent_id
        ))),
    }
}

async fn validate_no_circular_hierarchy(
    storage: &std::sync::Arc<dyn crate::storage::Storage>,
    group_id: Uuid,
    new_parent_id: Uuid,
) -> AppResult<()> {
    let mut current_id = Some(new_parent_id);
    let mut visited = std::collections::HashSet::new();
    visited.insert(group_id);

    while let Some(id) = current_id {
        if visited.contains(&id) {
            return Err(AppError::Validation(
                "Circular group hierarchy detected".to_string(),
            ));
        }
        visited.insert(id);

        let group: Option<UserGroup> = storage
            .read_typed(UserGroup::collection_name(), id)
            .await?;

        current_id = group.and_then(|g| g.parent_id);
    }

    Ok(())
}

pub async fn list_user_groups(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantPath>,
    Query(params): Query<PaginationParams>,
) -> AppResult<Json<PaginatedResponse<UserGroupResponse>>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let query_params = QueryParams {
        limit: Some(params.limit()),
        offset: Some(params.offset()),
        order_by: params.order_by.clone(),
        order_desc: params.order_desc.unwrap_or(false),
        ..Default::default()
    };

    let groups: Vec<UserGroup> = storage
        .list_typed(UserGroup::collection_name(), &query_params)
        .await?;

    let groups: Vec<UserGroup> = groups
        .into_iter()
        .filter(|g| g.tenant_id == tenant_id)
        .collect();

    let total = groups.len();

    let response = groups.into_iter().map(UserGroupResponse::from).collect();

    Ok(Json(PaginatedResponse::new(
        response,
        total,
        params.page.unwrap_or(1),
        params.limit(),
    )))
}

pub async fn get_user_group(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantResourcePath>,
) -> AppResult<Json<UserGroupResponse>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let group: UserGroup = storage
        .read_typed(UserGroup::collection_name(), path.id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("UserGroup {} not found", path.id)))?;

    if group.tenant_id != tenant_id {
        return Err(AppError::NotFound(format!("UserGroup {} not found", path.id)));
    }

    Ok(Json(UserGroupResponse::from(group)))
}

pub async fn create_user_group(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantPath>,
    Json(req): Json<CreateUserGroupRequest>,
) -> AppResult<(StatusCode, Json<UserGroupResponse>)> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    if let Some(parent_id) = req.parent_id {
        validate_parent_group(&storage, tenant_id, parent_id).await?;
    }

    let mut group = UserGroup::new(tenant_id, req.name);

    if let Some(ref ext_id) = req.external_id {
        validate_external_id(ext_id)?;
        group.external_id = ext_id.clone();
    }

    group.description = req.description;
    group.parent_id = req.parent_id;

    if let Some(role_ids) = req.role_ids {
        group.role_ids = role_ids;
    }

    storage
        .create_typed(UserGroup::collection_name(), group.id, &group)
        .await?;

    Ok((StatusCode::CREATED, Json(UserGroupResponse::from(group))))
}

pub async fn update_user_group(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantResourcePath>,
    Json(req): Json<UpdateUserGroupRequest>,
) -> AppResult<Json<UserGroupResponse>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let mut group: UserGroup = storage
        .read_typed(UserGroup::collection_name(), path.id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("UserGroup {} not found", path.id)))?;

    if group.tenant_id != tenant_id {
        return Err(AppError::NotFound(format!("UserGroup {} not found", path.id)));
    }

    if let Some(parent_id) = req.parent_id {
        if parent_id == path.id {
            return Err(AppError::Validation(
                "Group cannot be its own parent".to_string(),
            ));
        }
        validate_parent_group(&storage, tenant_id, parent_id).await?;
        validate_no_circular_hierarchy(&storage, path.id, parent_id).await?;
        group.parent_id = Some(parent_id);
    }

    if let Some(ref ext_id) = req.external_id {
        validate_external_id(ext_id)?;
        group.external_id = ext_id.clone();
    }

    if let Some(name) = req.name {
        group.name = name;
    }

    if let Some(description) = req.description {
        group.description = Some(description);
    }

    if let Some(role_ids) = req.role_ids {
        group.role_ids = role_ids;
    }

    group.updated_at = Utc::now();

    storage
        .update_typed(UserGroup::collection_name(), path.id, &group)
        .await?;

    Ok(Json(UserGroupResponse::from(group)))
}

pub async fn delete_user_group(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantResourcePath>,
) -> AppResult<StatusCode> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let group: Option<UserGroup> = storage
        .read_typed(UserGroup::collection_name(), path.id)
        .await?;

    if let Some(group) = group {
        if group.tenant_id != tenant_id {
            return Err(AppError::NotFound(format!("UserGroup {} not found", path.id)));
        }
    } else {
        return Err(AppError::NotFound(format!("UserGroup {} not found", path.id)));
    }

    let deleted = storage
        .delete(UserGroup::collection_name(), path.id)
        .await?;

    if !deleted {
        return Err(AppError::NotFound(format!("UserGroup {} not found", path.id)));
    }

    Ok(StatusCode::NO_CONTENT)
}
