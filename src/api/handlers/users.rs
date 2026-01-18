use std::sync::Arc;

use argon2::{
    password_hash::{rand_core::OsRng, SaltString},
    Argon2, PasswordHasher,
};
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
        CreateUserRequest, PaginatedResponse, PaginationParams, UpdateUserRequest, UserResponse,
    },
    domain::{Tenant, User},
    error::{AppError, AppResult},
    storage::{QueryParams, StorageExt},
    validation::{validate_email, validate_external_id, validate_name, validate_password},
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

pub async fn list_users(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantPath>,
    Query(params): Query<PaginationParams>,
) -> AppResult<Json<PaginatedResponse<UserResponse>>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let query_params = QueryParams {
        limit: Some(params.limit()),
        offset: Some(params.offset()),
        order_by: params.order_by.clone(),
        order_desc: params.order_desc.unwrap_or(false),
        ..Default::default()
    };

    let users: Vec<User> = storage
        .list_typed(User::collection_name(), &query_params)
        .await?;

    let users: Vec<User> = users
        .into_iter()
        .filter(|u| u.tenant_id == tenant_id)
        .collect();

    let total = users.len();

    let response = users.into_iter().map(UserResponse::from).collect();

    Ok(Json(PaginatedResponse::new(
        response,
        total,
        params.page.unwrap_or(1),
        params.limit(),
    )))
}

pub async fn get_user(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantResourcePath>,
) -> AppResult<Json<UserResponse>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let user: User = storage
        .read_typed(User::collection_name(), path.id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("User {} not found", path.id)))?;

    if user.tenant_id != tenant_id {
        return Err(AppError::NotFound(format!("User {} not found", path.id)));
    }

    Ok(Json(UserResponse::from(user)))
}

pub async fn create_user(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantPath>,
    Json(req): Json<CreateUserRequest>,
) -> AppResult<(StatusCode, Json<UserResponse>)> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    validate_email(&req.email)?;
    validate_password(&req.password)?;
    validate_name(&req.name)?;

    let password_hash = hash_password(&req.password)?;
    let mut user = User::new(tenant_id, req.email, password_hash, req.name);

    if let Some(ref ext_id) = req.external_id {
        validate_external_id(ext_id)?;
        user.external_id = ext_id.clone();
    }

    if let Some(role_ids) = req.role_ids {
        user.role_ids = role_ids;
    }

    if let Some(group_ids) = req.group_ids {
        user.group_ids = group_ids;
    }

    storage
        .create_typed(User::collection_name(), user.id, &user)
        .await?;

    Ok((StatusCode::CREATED, Json(UserResponse::from(user))))
}

pub async fn update_user(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantResourcePath>,
    Json(req): Json<UpdateUserRequest>,
) -> AppResult<Json<UserResponse>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let mut user: User = storage
        .read_typed(User::collection_name(), path.id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("User {} not found", path.id)))?;

    if user.tenant_id != tenant_id {
        return Err(AppError::NotFound(format!("User {} not found", path.id)));
    }

    if let Some(ref ext_id) = req.external_id {
        validate_external_id(ext_id)?;
        user.external_id = ext_id.clone();
    }

    if let Some(ref email) = req.email {
        validate_email(email)?;
        user.email = email.clone();
    }

    if let Some(ref password) = req.password {
        validate_password(password)?;
        user.password_hash = hash_password(password)?;
    }

    if let Some(ref name) = req.name {
        validate_name(name)?;
        user.name = name.clone();
    }

    if let Some(role_ids) = req.role_ids {
        user.role_ids = role_ids;
    }

    if let Some(group_ids) = req.group_ids {
        user.group_ids = group_ids;
    }

    user.updated_at = Utc::now();

    storage
        .update_typed(User::collection_name(), path.id, &user)
        .await?;

    Ok(Json(UserResponse::from(user)))
}

pub async fn delete_user(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantResourcePath>,
) -> AppResult<StatusCode> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let user: Option<User> = storage.read_typed(User::collection_name(), path.id).await?;

    if let Some(user) = user {
        if user.tenant_id != tenant_id {
            return Err(AppError::NotFound(format!("User {} not found", path.id)));
        }
    } else {
        return Err(AppError::NotFound(format!("User {} not found", path.id)));
    }

    let deleted = storage.delete(User::collection_name(), path.id).await?;

    if !deleted {
        return Err(AppError::NotFound(format!("User {} not found", path.id)));
    }

    Ok(StatusCode::NO_CONTENT)
}

fn hash_password(password: &str) -> AppResult<String> {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();

    argon2
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| AppError::Internal(format!("Password hashing failed: {}", e)))
}
