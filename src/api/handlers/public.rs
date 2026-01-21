//! Public API handlers for content delivery without authentication.
//! Only serves content from environments where is_public: true.

use std::sync::Arc;

use axum::{
    body::Body,
    extract::{Path, Query, State},
    http::{header, HeaderMap, StatusCode},
    response::Response,
};
use serde::Deserialize;
use utoipa::IntoParams;
use uuid::Uuid;

use super::paths::TenantPath;
use crate::{
    api::{
        dto::{
            CategoryResponse, EntityResponse, PaginatedResponse, PaginationParams, TagResponse,
            ViewOutputResponse,
        },
        middleware::{etag_matches, generate_etag},
        services::ViewGenerator,
    },
    domain::{
        Attachment, AttachmentType, Category, CategoryVersion, Entity, EntityStatus,
        EntityVersion, Environment, ScheduledStatus, Tag, Tenant, View, ViewField, ViewOutput,
    },
    error::{AppError, AppResult},
    storage::{QueryParams, Storage, StorageExt},
    AppState,
};

// ============================================
// Path extractors
// ============================================

#[derive(Debug, Deserialize, IntoParams)]
pub struct PublicResourcePath {
    pub tenant_external_id: String,
    pub id: Uuid,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct PublicViewPath {
    pub tenant_external_id: String,
    pub view_id: Uuid,
}

// ============================================
// Query parameters
// ============================================

#[derive(Debug, Deserialize, IntoParams)]
pub struct PublicEntityListParams {
    /// Environment external_id to filter by
    pub environment: Option<String>,
    /// Entity type ID filter
    pub entity_type_id: Option<Uuid>,
    /// Category IDs filter (comma-separated)
    pub category_ids: Option<String>,
    /// Search query
    pub q: Option<String>,
    /// Locale for translations
    pub locale: Option<String>,
    /// Page number
    pub page: Option<usize>,
    /// Items per page
    pub per_page: Option<usize>,
}

impl PublicEntityListParams {
    fn offset(&self) -> usize {
        (self.page.unwrap_or(1).max(1) - 1) * self.limit()
    }

    fn limit(&self) -> usize {
        self.per_page.unwrap_or(20).min(100)
    }

    fn parse_category_ids(&self) -> Vec<Uuid> {
        self.category_ids
            .as_ref()
            .map(|s| {
                s.split(',')
                    .filter_map(|id| Uuid::parse_str(id.trim()).ok())
                    .collect()
            })
            .unwrap_or_default()
    }
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct PublicCategoryListParams {
    /// Environment external_id to filter by
    pub environment: Option<String>,
    /// Locale for translations
    pub locale: Option<String>,
    /// Page number
    pub page: Option<usize>,
    /// Items per page
    pub per_page: Option<usize>,
}

impl PublicCategoryListParams {
    fn offset(&self) -> usize {
        (self.page.unwrap_or(1).max(1) - 1) * self.limit()
    }

    fn limit(&self) -> usize {
        self.per_page.unwrap_or(20).min(100)
    }
}

// ============================================
// Helper functions
// ============================================

async fn resolve_tenant(state: &AppState, tenant_external_id: &str) -> AppResult<Tenant> {
    let storage = state.storage.default_storage()?;

    let tenants: Vec<Tenant> = storage
        .list_typed(Tenant::collection_name(), &QueryParams::default())
        .await?;

    tenants
        .into_iter()
        .find(|t| t.external_id == tenant_external_id)
        .ok_or_else(|| AppError::NotFound(format!("Tenant '{}' not found", tenant_external_id)))
}

async fn get_public_environments(
    storage: &Arc<dyn Storage>,
    tenant_id: Uuid,
) -> AppResult<Vec<Environment>> {
    let environments: Vec<Environment> = storage
        .list_typed(Environment::collection_name(), &QueryParams::default())
        .await?;

    Ok(environments
        .into_iter()
        .filter(|e| e.tenant_id == tenant_id && e.is_public)
        .collect())
}

async fn get_latest_entity_version(
    storage: &Arc<dyn Storage>,
    entity_id: Uuid,
    public_env_ids: &[Uuid],
) -> AppResult<Option<EntityVersion>> {
    let versions: Vec<EntityVersion> = storage
        .list_typed(EntityVersion::collection_name(), &QueryParams::default())
        .await?;

    let mut versions: Vec<EntityVersion> = versions
        .into_iter()
        .filter(|v| v.entity_id == entity_id)
        .filter(|v| v.environment_ids.iter().any(|id| public_env_ids.contains(id)))
        .collect();

    // Filter to only published, non-scheduled, non-expired content
    versions.retain(|v| {
        v.status == EntityStatus::Published && v.scheduled_status() == ScheduledStatus::Published
    });

    Ok(versions.into_iter().max_by_key(|v| v.version))
}

async fn get_latest_category_version(
    storage: &Arc<dyn Storage>,
    category_id: Uuid,
    public_env_ids: &[Uuid],
) -> AppResult<Option<CategoryVersion>> {
    let versions: Vec<CategoryVersion> = storage
        .list_typed(CategoryVersion::collection_name(), &QueryParams::default())
        .await?;

    let versions: Vec<CategoryVersion> = versions
        .into_iter()
        .filter(|v| v.category_id == category_id)
        .filter(|v| v.environment_ids.iter().any(|id| public_env_ids.contains(id)))
        .collect();

    Ok(versions.into_iter().max_by_key(|v| v.version))
}

fn build_conditional_response(
    headers: &HeaderMap,
    content: &[u8],
) -> Option<Response<Body>> {
    let etag = generate_etag(content);
    let if_none_match = headers.get(header::IF_NONE_MATCH).and_then(|v| v.to_str().ok());

    if etag_matches(if_none_match, &etag) {
        return Some(
            Response::builder()
                .status(StatusCode::NOT_MODIFIED)
                .header(header::ETAG, &etag)
                .body(Body::empty())
                .unwrap(),
        );
    }

    None
}

fn json_response_with_etag<T: serde::Serialize>(data: &T) -> AppResult<Response<Body>> {
    let content = serde_json::to_vec(data)
        .map_err(|e| AppError::Internal(format!("Serialization error: {}", e)))?;
    let etag = generate_etag(&content);

    Ok(Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::ETAG, etag)
        .body(Body::from(content))
        .unwrap())
}

// ============================================
// Entity handlers
// ============================================

pub async fn public_list_entities(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantPath>,
    Query(params): Query<PublicEntityListParams>,
    headers: HeaderMap,
) -> AppResult<Response<Body>> {
    let tenant = resolve_tenant(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let public_envs = get_public_environments(&storage, tenant.id).await?;

    if public_envs.is_empty() {
        return Err(AppError::NotFound("No public environments available".to_string()));
    }

    let public_env_ids: Vec<Uuid> = if let Some(ref env_ext_id) = params.environment {
        public_envs
            .iter()
            .filter(|e| e.external_id == *env_ext_id)
            .map(|e| e.id)
            .collect()
    } else {
        public_envs.iter().map(|e| e.id).collect()
    };

    if public_env_ids.is_empty() {
        return Err(AppError::NotFound("Environment not found or not public".to_string()));
    }

    let entities: Vec<Entity> = storage
        .list_typed(Entity::collection_name(), &QueryParams::default())
        .await?;

    let entities: Vec<Entity> = entities
        .into_iter()
        .filter(|e| e.tenant_id == tenant.id)
        .filter(|e| {
            params.entity_type_id.map_or(true, |tid| e.entity_type_id == tid)
        })
        .collect();

    let category_filter = params.parse_category_ids();
    let mut responses = Vec::new();

    for entity in entities {
        if let Some(version) = get_latest_entity_version(&storage, entity.id, &public_env_ids).await? {
            // Apply category filter
            if !category_filter.is_empty()
                && !version.category_ids.iter().any(|cid| category_filter.contains(cid))
            {
                continue;
            }

            // Apply search filter
            if let Some(ref q) = params.q {
                let q_lower = q.to_lowercase();
                let matches = entity.external_id.to_lowercase().contains(&q_lower)
                    || search_in_json(&version.data, &q_lower);

                if !matches {
                    continue;
                }
            }

            responses.push(EntityResponse::from_parts(&entity, &version));
        }
    }

    let total = responses.len();
    let offset = params.offset();
    let limit = params.limit();
    let responses: Vec<EntityResponse> = responses.into_iter().skip(offset).take(limit).collect();

    let paginated = PaginatedResponse::new(responses, total, params.page.unwrap_or(1), limit);

    // Check conditional request
    let content = serde_json::to_vec(&paginated)
        .map_err(|e| AppError::Internal(format!("Serialization error: {}", e)))?;

    if let Some(not_modified) = build_conditional_response(&headers, &content) {
        return Ok(not_modified);
    }

    json_response_with_etag(&paginated)
}

pub async fn public_get_entity(
    State(state): State<Arc<AppState>>,
    Path(path): Path<PublicResourcePath>,
    headers: HeaderMap,
) -> AppResult<Response<Body>> {
    let tenant = resolve_tenant(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let public_envs = get_public_environments(&storage, tenant.id).await?;

    if public_envs.is_empty() {
        return Err(AppError::NotFound("No public environments available".to_string()));
    }

    let public_env_ids: Vec<Uuid> = public_envs.iter().map(|e| e.id).collect();

    let entity: Entity = storage
        .read_typed(Entity::collection_name(), path.id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Entity {} not found", path.id)))?;

    if entity.tenant_id != tenant.id {
        return Err(AppError::NotFound(format!("Entity {} not found", path.id)));
    }

    let version = get_latest_entity_version(&storage, entity.id, &public_env_ids)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Entity {} not found", path.id)))?;

    let response = EntityResponse::from_parts(&entity, &version);

    // Check conditional request
    let content = serde_json::to_vec(&response)
        .map_err(|e| AppError::Internal(format!("Serialization error: {}", e)))?;

    if let Some(not_modified) = build_conditional_response(&headers, &content) {
        return Ok(not_modified);
    }

    json_response_with_etag(&response)
}

// ============================================
// Category handlers
// ============================================

pub async fn public_list_categories(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantPath>,
    Query(params): Query<PublicCategoryListParams>,
    headers: HeaderMap,
) -> AppResult<Response<Body>> {
    let tenant = resolve_tenant(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let public_envs = get_public_environments(&storage, tenant.id).await?;

    if public_envs.is_empty() {
        return Err(AppError::NotFound("No public environments available".to_string()));
    }

    let public_env_ids: Vec<Uuid> = if let Some(ref env_ext_id) = params.environment {
        public_envs
            .iter()
            .filter(|e| e.external_id == *env_ext_id)
            .map(|e| e.id)
            .collect()
    } else {
        public_envs.iter().map(|e| e.id).collect()
    };

    if public_env_ids.is_empty() {
        return Err(AppError::NotFound("Environment not found or not public".to_string()));
    }

    let categories: Vec<Category> = storage
        .list_typed(Category::collection_name(), &QueryParams::default())
        .await?;

    let categories: Vec<Category> = categories
        .into_iter()
        .filter(|c| c.tenant_id == tenant.id)
        .collect();

    let mut responses = Vec::new();

    for category in categories {
        if let Some(version) =
            get_latest_category_version(&storage, category.id, &public_env_ids).await?
        {
            responses.push(CategoryResponse::from_parts(&category, &version));
        }
    }

    let total = responses.len();
    let offset = params.offset();
    let limit = params.limit();
    let responses: Vec<CategoryResponse> = responses.into_iter().skip(offset).take(limit).collect();

    let paginated = PaginatedResponse::new(responses, total, params.page.unwrap_or(1), limit);

    // Check conditional request
    let content = serde_json::to_vec(&paginated)
        .map_err(|e| AppError::Internal(format!("Serialization error: {}", e)))?;

    if let Some(not_modified) = build_conditional_response(&headers, &content) {
        return Ok(not_modified);
    }

    json_response_with_etag(&paginated)
}

pub async fn public_get_category(
    State(state): State<Arc<AppState>>,
    Path(path): Path<PublicResourcePath>,
    headers: HeaderMap,
) -> AppResult<Response<Body>> {
    let tenant = resolve_tenant(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let public_envs = get_public_environments(&storage, tenant.id).await?;

    if public_envs.is_empty() {
        return Err(AppError::NotFound("No public environments available".to_string()));
    }

    let public_env_ids: Vec<Uuid> = public_envs.iter().map(|e| e.id).collect();

    let category: Category = storage
        .read_typed(Category::collection_name(), path.id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Category {} not found", path.id)))?;

    if category.tenant_id != tenant.id {
        return Err(AppError::NotFound(format!("Category {} not found", path.id)));
    }

    let version = get_latest_category_version(&storage, category.id, &public_env_ids)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Category {} not found", path.id)))?;

    let response = CategoryResponse::from_parts(&category, &version);

    // Check conditional request
    let content = serde_json::to_vec(&response)
        .map_err(|e| AppError::Internal(format!("Serialization error: {}", e)))?;

    if let Some(not_modified) = build_conditional_response(&headers, &content) {
        return Ok(not_modified);
    }

    json_response_with_etag(&response)
}

// ============================================
// Tag handlers
// ============================================

pub async fn public_list_tags(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantPath>,
    Query(params): Query<PaginationParams>,
    headers: HeaderMap,
) -> AppResult<Response<Body>> {
    let tenant = resolve_tenant(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    // Check that tenant has at least one public environment
    let public_envs = get_public_environments(&storage, tenant.id).await?;

    if public_envs.is_empty() {
        return Err(AppError::NotFound("No public environments available".to_string()));
    }

    let tags: Vec<Tag> = storage
        .list_typed(Tag::collection_name(), &QueryParams::default())
        .await?;

    let tags: Vec<Tag> = tags.into_iter().filter(|t| t.tenant_id == tenant.id).collect();

    let total = tags.len();
    let offset = params.offset();
    let limit = params.limit();

    let responses: Vec<TagResponse> = tags
        .into_iter()
        .skip(offset)
        .take(limit)
        .map(TagResponse::from)
        .collect();

    let paginated = PaginatedResponse::new(responses, total, params.page.unwrap_or(1), limit);

    // Check conditional request
    let content = serde_json::to_vec(&paginated)
        .map_err(|e| AppError::Internal(format!("Serialization error: {}", e)))?;

    if let Some(not_modified) = build_conditional_response(&headers, &content) {
        return Ok(not_modified);
    }

    json_response_with_etag(&paginated)
}

pub async fn public_get_tag(
    State(state): State<Arc<AppState>>,
    Path(path): Path<PublicResourcePath>,
    headers: HeaderMap,
) -> AppResult<Response<Body>> {
    let tenant = resolve_tenant(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    // Check that tenant has at least one public environment
    let public_envs = get_public_environments(&storage, tenant.id).await?;

    if public_envs.is_empty() {
        return Err(AppError::NotFound("No public environments available".to_string()));
    }

    let tag: Tag = storage
        .read_typed(Tag::collection_name(), path.id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Tag {} not found", path.id)))?;

    if tag.tenant_id != tenant.id {
        return Err(AppError::NotFound(format!("Tag {} not found", path.id)));
    }

    let response = TagResponse::from(tag);

    // Check conditional request
    let content = serde_json::to_vec(&response)
        .map_err(|e| AppError::Internal(format!("Serialization error: {}", e)))?;

    if let Some(not_modified) = build_conditional_response(&headers, &content) {
        return Ok(not_modified);
    }

    json_response_with_etag(&response)
}

// ============================================
// Attachment handlers
// ============================================

pub async fn public_download_attachment(
    State(state): State<Arc<AppState>>,
    Path(path): Path<PublicResourcePath>,
) -> AppResult<Response<Body>> {
    let tenant = resolve_tenant(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    // Check that tenant has at least one public environment
    let public_envs = get_public_environments(&storage, tenant.id).await?;

    if public_envs.is_empty() {
        return Err(AppError::NotFound("No public environments available".to_string()));
    }

    let attachment: Attachment = storage
        .read_typed(Attachment::collection_name(), path.id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Attachment {} not found", path.id)))?;

    if attachment.tenant_id != tenant.id {
        return Err(AppError::NotFound(format!("Attachment {} not found", path.id)));
    }

    // Get attachment type to resolve file storage
    let at: AttachmentType = storage
        .read_typed(AttachmentType::collection_name(), attachment.attachment_type_id)
        .await?
        .ok_or_else(|| {
            AppError::NotFound(format!(
                "AttachmentType {} not found",
                attachment.attachment_type_id
            ))
        })?;

    // Get file storage for this attachment type
    let file_storage = state
        .storage
        .resolve_file_storage(at.storage_id.as_deref())?;

    // Read file from storage backend
    let file_data = file_storage.get_file(&attachment.storage_path).await?;

    // Generate ETag from file content
    let etag = generate_etag(&file_data);

    // Build response with appropriate headers
    let response = Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, &attachment.mime_type)
        .header(
            header::CONTENT_DISPOSITION,
            format!("inline; filename=\"{}\"", attachment.filename),
        )
        .header(header::CONTENT_LENGTH, file_data.len())
        .header(header::ETAG, etag)
        .header(header::CACHE_CONTROL, "public, max-age=31536000, immutable")
        .body(Body::from(file_data))
        .map_err(|e| AppError::Internal(format!("Failed to build response: {}", e)))?;

    Ok(response)
}

// ============================================
// View handlers
// ============================================

pub async fn public_get_view_output(
    State(state): State<Arc<AppState>>,
    Path(path): Path<PublicViewPath>,
    headers: HeaderMap,
) -> AppResult<Response<Body>> {
    let tenant = resolve_tenant(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    // Check that tenant has at least one public environment
    let public_envs = get_public_environments(&storage, tenant.id).await?;

    if public_envs.is_empty() {
        return Err(AppError::NotFound("No public environments available".to_string()));
    }

    let view: View = storage
        .read_typed(View::collection_name(), path.view_id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("View {} not found", path.view_id)))?;

    if view.tenant_id != tenant.id {
        return Err(AppError::NotFound(format!("View {} not found", path.view_id)));
    }

    if !view.is_active {
        return Err(AppError::NotFound(format!("View {} not found", path.view_id)));
    }

    // Try to find existing output
    let outputs: Vec<ViewOutput> = storage
        .list_typed(ViewOutput::collection_name(), &QueryParams::default())
        .await?;

    let existing_output = outputs
        .into_iter()
        .find(|o| o.view_id == view.id && o.tenant_id == tenant.id);

    let output = if let Some(output) = existing_output {
        if output.is_expired() {
            regenerate_view_output(&state, &storage, &view, tenant.id).await?
        } else {
            output
        }
    } else {
        regenerate_view_output(&state, &storage, &view, tenant.id).await?
    };

    let response = ViewOutputResponse::from(output);

    // Check conditional request
    let content = serde_json::to_vec(&response)
        .map_err(|e| AppError::Internal(format!("Serialization error: {}", e)))?;

    if let Some(not_modified) = build_conditional_response(&headers, &content) {
        return Ok(not_modified);
    }

    json_response_with_etag(&response)
}

async fn regenerate_view_output(
    _state: &AppState,
    storage: &Arc<dyn Storage>,
    view: &View,
    tenant_id: Uuid,
) -> AppResult<ViewOutput> {
    let fields: Vec<ViewField> = storage
        .list_typed(ViewField::collection_name(), &QueryParams::default())
        .await?;

    let fields: Vec<ViewField> = fields
        .into_iter()
        .filter(|f| f.tenant_id == tenant_id && f.view_id == view.id)
        .collect();

    let generator = ViewGenerator::new(storage.clone());
    let output = generator
        .generate(view, &fields)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to generate view: {}", e)))?;

    // Store the output
    storage
        .create_typed(ViewOutput::collection_name(), output.id, &output)
        .await?;

    Ok(output)
}

// ============================================
// Utility functions
// ============================================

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
