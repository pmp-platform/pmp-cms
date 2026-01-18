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
        CreateTagRequest, PaginatedResponse, PaginationParams, TagAutocompleteParams,
        TagResponse, UpdateTagRequest,
    },
    domain::{Tag, Tenant},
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

pub async fn list_tags(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantPath>,
    Query(params): Query<PaginationParams>,
) -> AppResult<Json<PaginatedResponse<TagResponse>>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let query_params = QueryParams {
        limit: Some(params.limit()),
        offset: Some(params.offset()),
        order_by: params.order_by.clone(),
        order_desc: params.order_desc.unwrap_or(false),
        ..Default::default()
    };

    let tags: Vec<Tag> = storage
        .list_typed(Tag::collection_name(), &query_params)
        .await?;

    let tags: Vec<Tag> = tags
        .into_iter()
        .filter(|t| t.tenant_id == tenant_id)
        .collect();

    let total = tags.len();

    let response = tags.into_iter().map(TagResponse::from).collect();

    Ok(Json(PaginatedResponse::new(
        response,
        total,
        params.page.unwrap_or(1),
        params.limit(),
    )))
}

pub async fn get_tag(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantResourcePath>,
) -> AppResult<Json<TagResponse>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let tag: Tag = storage
        .read_typed(Tag::collection_name(), path.id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Tag {} not found", path.id)))?;

    if tag.tenant_id != tenant_id {
        return Err(AppError::NotFound(format!("Tag {} not found", path.id)));
    }

    Ok(Json(TagResponse::from(tag)))
}

pub async fn create_tag(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantPath>,
    Json(req): Json<CreateTagRequest>,
) -> AppResult<(StatusCode, Json<TagResponse>)> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let mut tag = Tag::new(tenant_id, req.name);

    if let Some(ref ext_id) = req.external_id {
        validate_external_id(ext_id)?;
        tag.external_id = ext_id.clone();
    }

    storage
        .create_typed(Tag::collection_name(), tag.id, &tag)
        .await?;

    Ok((StatusCode::CREATED, Json(TagResponse::from(tag))))
}

pub async fn update_tag(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantResourcePath>,
    Json(req): Json<UpdateTagRequest>,
) -> AppResult<Json<TagResponse>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let mut tag: Tag = storage
        .read_typed(Tag::collection_name(), path.id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Tag {} not found", path.id)))?;

    if tag.tenant_id != tenant_id {
        return Err(AppError::NotFound(format!("Tag {} not found", path.id)));
    }

    if let Some(ref ext_id) = req.external_id {
        validate_external_id(ext_id)?;
        tag.external_id = ext_id.clone();
    }

    if let Some(name) = req.name {
        tag.name = name;
    }

    tag.updated_at = Utc::now();

    storage
        .update_typed(Tag::collection_name(), path.id, &tag)
        .await?;

    Ok(Json(TagResponse::from(tag)))
}

pub async fn delete_tag(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantResourcePath>,
) -> AppResult<StatusCode> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let tag: Option<Tag> = storage.read_typed(Tag::collection_name(), path.id).await?;

    if let Some(tag) = tag {
        if tag.tenant_id != tenant_id {
            return Err(AppError::NotFound(format!("Tag {} not found", path.id)));
        }
    } else {
        return Err(AppError::NotFound(format!("Tag {} not found", path.id)));
    }

    let deleted = storage.delete(Tag::collection_name(), path.id).await?;

    if !deleted {
        return Err(AppError::NotFound(format!("Tag {} not found", path.id)));
    }

    Ok(StatusCode::NO_CONTENT)
}

/// Autocomplete endpoint for tags - searches by name prefix
pub async fn autocomplete_tags(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantPath>,
    Query(params): Query<TagAutocompleteParams>,
) -> AppResult<Json<Vec<TagResponse>>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let tags: Vec<Tag> = storage
        .list_typed(Tag::collection_name(), &QueryParams::default())
        .await?;

    let query_lower = params.q.to_lowercase();

    let mut matching_tags: Vec<Tag> = tags
        .into_iter()
        .filter(|t| t.tenant_id == tenant_id)
        .filter(|t| {
            t.name.to_lowercase().starts_with(&query_lower)
                || t.external_id.to_lowercase().starts_with(&query_lower)
        })
        .collect();

    matching_tags.sort_by(|a, b| a.name.cmp(&b.name));
    matching_tags.truncate(params.limit());

    let response: Vec<TagResponse> = matching_tags.into_iter().map(TagResponse::from).collect();

    Ok(Json(response))
}
