use std::sync::Arc;

use axum::{
    body::Body,
    extract::{Multipart, Path, Query, State},
    http::{header, StatusCode},
    response::Response,
    Json,
};
use chrono::Utc;
use uuid::Uuid;

use super::namespaces::resolve_namespace_ids;
use super::paths::{TenantPath, TenantResourcePath};
use crate::{
    api::dto::{
        AttachmentListParams, AttachmentResponse, AttachmentTypeResponse,
        CreateAttachmentTypeRequest, PaginatedResponse, PaginationParams, UpdateAttachmentRequest,
        UpdateAttachmentTypeRequest,
    },
    domain::{Attachment, AttachmentType, Namespace, Tenant},
    error::{AppError, AppResult},
    storage::{QueryParams, StorageExt},
    validation::validate_external_id,
    AppState,
};

// ============================================
// Helper Functions
// ============================================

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

// ============================================
// AttachmentType Handlers
// ============================================

pub async fn list_attachment_types(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantPath>,
    Query(params): Query<PaginationParams>,
) -> AppResult<Json<PaginatedResponse<AttachmentTypeResponse>>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let types: Vec<AttachmentType> = storage
        .list_typed(AttachmentType::collection_name(), &QueryParams::default())
        .await?;

    let types: Vec<AttachmentType> = types
        .into_iter()
        .filter(|t| t.tenant_id == tenant_id)
        .collect();

    let total = types.len();
    let offset = params.offset();
    let limit = params.limit();

    let responses: Vec<AttachmentTypeResponse> = types
        .into_iter()
        .skip(offset)
        .take(limit)
        .map(AttachmentTypeResponse::from)
        .collect();

    Ok(Json(PaginatedResponse::new(
        responses,
        total,
        params.page.unwrap_or(1),
        limit,
    )))
}

pub async fn get_attachment_type(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantResourcePath>,
) -> AppResult<Json<AttachmentTypeResponse>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let at: AttachmentType = storage
        .read_typed(AttachmentType::collection_name(), path.id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("AttachmentType {} not found", path.id)))?;

    if at.tenant_id != tenant_id {
        return Err(AppError::NotFound(format!(
            "AttachmentType {} not found",
            path.id
        )));
    }

    Ok(Json(AttachmentTypeResponse::from(at)))
}

pub async fn create_attachment_type(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantPath>,
    Json(req): Json<CreateAttachmentTypeRequest>,
) -> AppResult<(StatusCode, Json<AttachmentTypeResponse>)> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let mut at = AttachmentType::new(tenant_id, req.name);

    if let Some(ref ext_id) = req.external_id {
        validate_external_id(ext_id)?;
        at.external_id = ext_id.clone();
    }

    at.description = req.description;
    at.storage_id = req.storage_id;
    at.allowed_mime_types = req.allowed_mime_types.unwrap_or_default();
    at.max_file_size = req.max_file_size.unwrap_or(0);

    storage
        .create_typed(AttachmentType::collection_name(), at.id, &at)
        .await?;

    Ok((StatusCode::CREATED, Json(AttachmentTypeResponse::from(at))))
}

pub async fn update_attachment_type(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantResourcePath>,
    Json(req): Json<UpdateAttachmentTypeRequest>,
) -> AppResult<Json<AttachmentTypeResponse>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let mut at: AttachmentType = storage
        .read_typed(AttachmentType::collection_name(), path.id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("AttachmentType {} not found", path.id)))?;

    if at.tenant_id != tenant_id {
        return Err(AppError::NotFound(format!(
            "AttachmentType {} not found",
            path.id
        )));
    }

    if let Some(ref ext_id) = req.external_id {
        validate_external_id(ext_id)?;
        at.external_id = ext_id.clone();
    }

    if let Some(name) = req.name {
        at.name = name;
    }

    if let Some(description) = req.description {
        at.description = Some(description);
    }

    if let Some(storage_id) = req.storage_id {
        at.storage_id = Some(storage_id);
    }

    if let Some(mime_types) = req.allowed_mime_types {
        at.allowed_mime_types = mime_types;
    }

    if let Some(max_size) = req.max_file_size {
        at.max_file_size = max_size;
    }

    at.updated_at = Utc::now();

    storage
        .update_typed(AttachmentType::collection_name(), path.id, &at)
        .await?;

    Ok(Json(AttachmentTypeResponse::from(at)))
}

pub async fn delete_attachment_type(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantResourcePath>,
) -> AppResult<StatusCode> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let at: Option<AttachmentType> = storage
        .read_typed(AttachmentType::collection_name(), path.id)
        .await?;

    if let Some(ref t) = at {
        if t.tenant_id != tenant_id {
            return Err(AppError::NotFound(format!(
                "AttachmentType {} not found",
                path.id
            )));
        }
    } else {
        return Err(AppError::NotFound(format!(
            "AttachmentType {} not found",
            path.id
        )));
    }

    // Check if there are attachments using this type
    let attachments: Vec<Attachment> = storage
        .list_typed(Attachment::collection_name(), &QueryParams::default())
        .await?;

    let has_attachments = attachments
        .iter()
        .any(|a| a.attachment_type_id == path.id && a.tenant_id == tenant_id);

    if has_attachments {
        return Err(AppError::Validation(
            "Cannot delete attachment type that has attachments".to_string(),
        ));
    }

    storage
        .delete(AttachmentType::collection_name(), path.id)
        .await?;

    Ok(StatusCode::NO_CONTENT)
}

// ============================================
// Attachment Handlers
// ============================================

pub async fn list_attachments(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantPath>,
    Query(params): Query<AttachmentListParams>,
) -> AppResult<Json<PaginatedResponse<AttachmentResponse>>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let attachments: Vec<Attachment> = storage
        .list_typed(Attachment::collection_name(), &QueryParams::default())
        .await?;

    let mut attachments: Vec<Attachment> = attachments
        .into_iter()
        .filter(|a| a.tenant_id == tenant_id)
        .collect();

    // Apply filters
    if let Some(type_id) = params.attachment_type_id {
        attachments.retain(|a| a.attachment_type_id == type_id);
    }

    if let Some(ref mime_prefix) = params.mime_type {
        attachments.retain(|a| a.mime_type.starts_with(mime_prefix));
    }

    // Filter by namespace ID
    if let Some(namespace_id) = params.namespace_id {
        attachments.retain(|a| a.namespace_ids.contains(&namespace_id));
    }

    // Filter by namespace external_id
    if let Some(ref namespace_ext) = params.namespace {
        let namespaces: Vec<Namespace> = storage
            .list_typed(Namespace::collection_name(), &QueryParams::default())
            .await?;

        if let Some(ns) = namespaces
            .into_iter()
            .find(|ns| ns.external_id == *namespace_ext && ns.tenant_id == tenant_id)
        {
            attachments.retain(|a| a.namespace_ids.contains(&ns.id));
        } else {
            attachments.clear();
        }
    }

    let total = attachments.len();
    let offset = params.offset();
    let limit = params.limit();

    let responses: Vec<AttachmentResponse> = attachments
        .into_iter()
        .skip(offset)
        .take(limit)
        .map(|a| AttachmentResponse::from_attachment(a, &path.tenant_external_id))
        .collect();

    Ok(Json(PaginatedResponse::new(
        responses,
        total,
        params.page.unwrap_or(1),
        limit,
    )))
}

pub async fn get_attachment(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantResourcePath>,
) -> AppResult<Json<AttachmentResponse>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let attachment: Attachment = storage
        .read_typed(Attachment::collection_name(), path.id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Attachment {} not found", path.id)))?;

    if attachment.tenant_id != tenant_id {
        return Err(AppError::NotFound(format!(
            "Attachment {} not found",
            path.id
        )));
    }

    Ok(Json(AttachmentResponse::from_attachment(
        attachment,
        &path.tenant_external_id,
    )))
}

pub async fn upload_attachment(
    State(state): State<Arc<AppState>>,
    Path((tenant_external_id, attachment_type_id)): Path<(String, Uuid)>,
    mut multipart: Multipart,
) -> AppResult<Json<AttachmentResponse>> {
    let tenant_id = resolve_tenant_id(&state, &tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    // Get attachment type for validation
    let at: AttachmentType = storage
        .read_typed(AttachmentType::collection_name(), attachment_type_id)
        .await?
        .ok_or_else(|| {
            AppError::NotFound(format!("AttachmentType {} not found", attachment_type_id))
        })?;

    if at.tenant_id != tenant_id {
        return Err(AppError::NotFound(format!(
            "AttachmentType {} not found",
            attachment_type_id
        )));
    }

    // Get file storage for this attachment type
    let file_storage = state
        .storage
        .resolve_file_storage(at.storage_id.as_deref())?;

    // Process the multipart form
    let mut filename: Option<String> = None;
    let mut mime_type: Option<String> = None;
    let mut file_data: Option<Vec<u8>> = None;

    while let Some(field) = multipart.next_field().await.map_err(|e| {
        AppError::Validation(format!("Failed to process upload: {}", e))
    })? {
        let name = field.name().unwrap_or("").to_string();

        if name == "file" {
            filename = field.file_name().map(|s| s.to_string());
            mime_type = field.content_type().map(|s| s.to_string());

            file_data = Some(field.bytes().await.map_err(|e| {
                AppError::Validation(format!("Failed to read file: {}", e))
            })?.to_vec());
        }
    }

    let filename = filename.ok_or_else(|| AppError::Validation("No file provided".to_string()))?;
    let mime_type = mime_type.unwrap_or_else(|| "application/octet-stream".to_string());
    let file_data = file_data.ok_or_else(|| AppError::Validation("No file data".to_string()))?;
    let file_size = file_data.len() as u64;

    // Validate MIME type
    if !at.is_mime_type_allowed(&mime_type) {
        return Err(AppError::Validation(format!(
            "MIME type '{}' is not allowed for this attachment type",
            mime_type
        )));
    }

    // Validate file size
    if !at.is_file_size_allowed(file_size) {
        return Err(AppError::Validation(format!(
            "File size {} exceeds maximum allowed size of {} bytes",
            file_size, at.max_file_size
        )));
    }

    // Store file using file storage backend
    let storage_path = file_storage
        .store_file(&tenant_id.to_string(), &filename, &file_data)
        .await?;

    // Create attachment record
    let attachment = Attachment::new(
        tenant_id,
        attachment_type_id,
        filename,
        mime_type,
        file_size,
        storage_path,
    );

    storage
        .create_typed(Attachment::collection_name(), attachment.id, &attachment)
        .await?;

    Ok(Json(AttachmentResponse::from_attachment(
        attachment,
        &tenant_external_id,
    )))
}

pub async fn download_attachment(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantResourcePath>,
) -> AppResult<Response> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let attachment: Attachment = storage
        .read_typed(Attachment::collection_name(), path.id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Attachment {} not found", path.id)))?;

    if attachment.tenant_id != tenant_id {
        return Err(AppError::NotFound(format!(
            "Attachment {} not found",
            path.id
        )));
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

    // Build response with appropriate headers
    let response = Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, &attachment.mime_type)
        .header(
            header::CONTENT_DISPOSITION,
            format!("attachment; filename=\"{}\"", attachment.filename),
        )
        .header(header::CONTENT_LENGTH, file_data.len())
        .body(Body::from(file_data))
        .map_err(|e| AppError::Internal(format!("Failed to build response: {}", e)))?;

    Ok(response)
}

pub async fn update_attachment(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantResourcePath>,
    Json(req): Json<UpdateAttachmentRequest>,
) -> AppResult<Json<AttachmentResponse>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let mut attachment: Attachment = storage
        .read_typed(Attachment::collection_name(), path.id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Attachment {} not found", path.id)))?;

    if attachment.tenant_id != tenant_id {
        return Err(AppError::NotFound(format!(
            "Attachment {} not found",
            path.id
        )));
    }

    if let Some(ref ext_id) = req.external_id {
        validate_external_id(ext_id)?;
        attachment.external_id = ext_id.clone();
    }

    // Resolve and update namespace_ids
    if let Some(ref ns_ids) = req.namespace_ids {
        attachment.namespace_ids = resolve_namespace_ids(&state, tenant_id, ns_ids).await?;
    }

    if let Some(metadata) = req.metadata {
        attachment.metadata = metadata;
    }

    attachment.updated_at = Utc::now();

    storage
        .update_typed(Attachment::collection_name(), path.id, &attachment)
        .await?;

    Ok(Json(AttachmentResponse::from_attachment(
        attachment,
        &path.tenant_external_id,
    )))
}

pub async fn delete_attachment(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantResourcePath>,
) -> AppResult<StatusCode> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let attachment: Attachment = storage
        .read_typed(Attachment::collection_name(), path.id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Attachment {} not found", path.id)))?;

    if attachment.tenant_id != tenant_id {
        return Err(AppError::NotFound(format!(
            "Attachment {} not found",
            path.id
        )));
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

    // Delete file from storage backend
    if let Err(e) = file_storage.delete_file(&attachment.storage_path).await {
        tracing::warn!("Failed to delete file {}: {}", attachment.storage_path, e);
    }

    // Delete record
    storage
        .delete(Attachment::collection_name(), path.id)
        .await?;

    Ok(StatusCode::NO_CONTENT)
}
