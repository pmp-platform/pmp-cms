use std::sync::Arc;

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use chrono::Utc;
use serde::Deserialize;
use utoipa::IntoParams;
use uuid::Uuid;

use super::namespaces::resolve_namespace_ids;
use super::paths::TenantPath;
use crate::{
    api::{
        dto::{
            CreateViewFieldRequest, CreateViewRequest, CreateViewTriggerRequest,
            PaginatedResponse, RegenerateViewRequest, UpdateViewFieldRequest,
            UpdateViewRequest, UpdateViewTriggerRequest, ViewFieldResponse, ViewListParams,
            ViewOutputResponse, ViewResponse, ViewTriggerResponse,
        },
        services::ViewGenerator,
    },
    domain::{Namespace, Tenant, View, ViewField, ViewOutput, ViewTrigger, ViewTriggerType},
    error::{AppError, AppResult},
    storage::{QueryParams, Storage, StorageExt},
    validation::validate_external_id,
    AppState,
};

// ============================================
// Path extractors
// ============================================

#[derive(Debug, Deserialize, IntoParams)]
pub struct ViewPath {
    pub tenant_external_id: String,
    pub view_id: Uuid,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct ViewFieldPath {
    pub tenant_external_id: String,
    pub view_id: Uuid,
    pub field_id: Uuid,
}

#[derive(Debug, Deserialize, IntoParams)]
pub struct ViewTriggerPath {
    pub tenant_external_id: String,
    pub view_id: Uuid,
    pub trigger_id: Uuid,
}

// ============================================
// Helper functions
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

async fn get_view_by_id(storage: &Arc<dyn Storage>, tenant_id: Uuid, view_id: Uuid) -> AppResult<View> {
    let view: View = storage
        .read_typed(View::collection_name(), view_id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("View {} not found", view_id)))?;

    if view.tenant_id != tenant_id {
        return Err(AppError::NotFound(format!("View {} not found", view_id)));
    }

    Ok(view)
}

async fn get_view_fields(storage: &Arc<dyn Storage>, tenant_id: Uuid, view_id: Uuid) -> AppResult<Vec<ViewField>> {
    let fields: Vec<ViewField> = storage
        .list_typed(ViewField::collection_name(), &QueryParams::default())
        .await?;

    Ok(fields
        .into_iter()
        .filter(|f| f.tenant_id == tenant_id && f.view_id == view_id)
        .collect())
}

async fn get_view_triggers(storage: &Arc<dyn Storage>, tenant_id: Uuid, view_id: Uuid) -> AppResult<Vec<ViewTrigger>> {
    let triggers: Vec<ViewTrigger> = storage
        .list_typed(ViewTrigger::collection_name(), &QueryParams::default())
        .await?;

    Ok(triggers
        .into_iter()
        .filter(|t| t.tenant_id == tenant_id && t.view_id == view_id)
        .collect())
}

// ============================================
// View CRUD handlers
// ============================================

pub async fn list_views(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantPath>,
    Query(params): Query<ViewListParams>,
) -> AppResult<Json<PaginatedResponse<ViewResponse>>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let views: Vec<View> = storage
        .list_typed(View::collection_name(), &QueryParams::default())
        .await?;

    let mut views: Vec<View> = views
        .into_iter()
        .filter(|v| v.tenant_id == tenant_id)
        .filter(|v| params.is_active.map_or(true, |active| v.is_active == active))
        .collect();

    // Filter by namespace ID
    if let Some(namespace_id) = params.namespace_id {
        views.retain(|v| v.namespace_ids.contains(&namespace_id));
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
            views.retain(|v| v.namespace_ids.contains(&ns.id));
        } else {
            views.clear();
        }
    }

    views.sort_by(|a, b| b.created_at.cmp(&a.created_at));

    let total = views.len();

    if let Some(offset) = params.offset {
        views = views.into_iter().skip(offset).collect();
    }

    if let Some(limit) = params.limit {
        views.truncate(limit);
    }

    let response: Vec<ViewResponse> = views.into_iter().map(ViewResponse::from).collect();

    Ok(Json(PaginatedResponse::new(response, total, 1, total)))
}

pub async fn get_view(
    State(state): State<Arc<AppState>>,
    Path(path): Path<ViewPath>,
) -> AppResult<Json<ViewResponse>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let view = get_view_by_id(&storage, tenant_id, path.view_id).await?;

    Ok(Json(ViewResponse::from(view)))
}

pub async fn create_view(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantPath>,
    Json(req): Json<CreateViewRequest>,
) -> AppResult<(StatusCode, Json<ViewResponse>)> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let mut view = View::new(tenant_id, req.name);

    if let Some(ref ext_id) = req.external_id {
        validate_external_id(ext_id)?;
        view.external_id = ext_id.clone();
    }

    if let Some(desc) = req.description {
        view.description = Some(desc);
    }

    // Resolve namespace_ids from external_ids or UUIDs
    if let Some(ref ns_ids) = req.namespace_ids {
        view.namespace_ids = resolve_namespace_ids(&state, tenant_id, ns_ids).await?;
    }

    if let Some(is_active) = req.is_active {
        view.is_active = is_active;
    }

    storage
        .create_typed(View::collection_name(), view.id, &view)
        .await?;

    Ok((StatusCode::CREATED, Json(ViewResponse::from(view))))
}

pub async fn update_view(
    State(state): State<Arc<AppState>>,
    Path(path): Path<ViewPath>,
    Json(req): Json<UpdateViewRequest>,
) -> AppResult<Json<ViewResponse>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let mut view = get_view_by_id(&storage, tenant_id, path.view_id).await?;

    if let Some(ref ext_id) = req.external_id {
        validate_external_id(ext_id)?;
        view.external_id = ext_id.clone();
    }

    if let Some(name) = req.name {
        view.name = name;
    }

    if let Some(desc) = req.description {
        view.description = Some(desc);
    }

    // Resolve and update namespace_ids
    if let Some(ref ns_ids) = req.namespace_ids {
        view.namespace_ids = resolve_namespace_ids(&state, tenant_id, ns_ids).await?;
    }

    if let Some(is_active) = req.is_active {
        view.is_active = is_active;
    }

    view.updated_at = Utc::now();

    storage
        .update_typed(View::collection_name(), path.view_id, &view)
        .await?;

    Ok(Json(ViewResponse::from(view)))
}

pub async fn delete_view(
    State(state): State<Arc<AppState>>,
    Path(path): Path<ViewPath>,
) -> AppResult<StatusCode> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let _view = get_view_by_id(&storage, tenant_id, path.view_id).await?;

    // Delete associated fields
    let fields = get_view_fields(&storage, tenant_id, path.view_id).await?;

    for field in fields {
        storage.delete(ViewField::collection_name(), field.id).await?;
    }

    // Delete associated triggers
    let triggers = get_view_triggers(&storage, tenant_id, path.view_id).await?;

    for trigger in triggers {
        storage.delete(ViewTrigger::collection_name(), trigger.id).await?;
    }

    // Delete associated outputs
    let outputs: Vec<ViewOutput> = storage
        .list_typed(ViewOutput::collection_name(), &QueryParams::default())
        .await?;

    for output in outputs.into_iter().filter(|o| o.view_id == path.view_id) {
        storage.delete(ViewOutput::collection_name(), output.id).await?;
    }

    // Delete the view
    storage.delete(View::collection_name(), path.view_id).await?;

    Ok(StatusCode::NO_CONTENT)
}

// ============================================
// ViewField CRUD handlers
// ============================================

pub async fn list_view_fields(
    State(state): State<Arc<AppState>>,
    Path(path): Path<ViewPath>,
) -> AppResult<Json<Vec<ViewFieldResponse>>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let _view = get_view_by_id(&storage, tenant_id, path.view_id).await?;
    let mut fields = get_view_fields(&storage, tenant_id, path.view_id).await?;

    fields.sort_by_key(|f| f.order);

    let response: Vec<ViewFieldResponse> = fields.into_iter().map(ViewFieldResponse::from).collect();

    Ok(Json(response))
}

pub async fn create_view_field(
    State(state): State<Arc<AppState>>,
    Path(path): Path<ViewPath>,
    Json(req): Json<CreateViewFieldRequest>,
) -> AppResult<(StatusCode, Json<ViewFieldResponse>)> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let _view = get_view_by_id(&storage, tenant_id, path.view_id).await?;

    // Check for duplicate key
    let existing_fields = get_view_fields(&storage, tenant_id, path.view_id).await?;

    if existing_fields.iter().any(|f| f.key == req.key) {
        return Err(AppError::Validation(format!(
            "Field with key '{}' already exists",
            req.key
        )));
    }

    let mut field = ViewField::new(tenant_id, path.view_id, req.key, req.name);
    field.query = req.query.into();

    if let Some(desc) = req.description {
        field.description = Some(desc);
    }

    if let Some(order) = req.order {
        field.order = order;
    }

    if let Some(deps) = req.depends_on {
        field.depends_on = deps;
    }

    storage
        .create_typed(ViewField::collection_name(), field.id, &field)
        .await?;

    Ok((StatusCode::CREATED, Json(ViewFieldResponse::from(field))))
}

pub async fn update_view_field(
    State(state): State<Arc<AppState>>,
    Path(path): Path<ViewFieldPath>,
    Json(req): Json<UpdateViewFieldRequest>,
) -> AppResult<Json<ViewFieldResponse>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let _view = get_view_by_id(&storage, tenant_id, path.view_id).await?;

    let mut field: ViewField = storage
        .read_typed(ViewField::collection_name(), path.field_id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Field {} not found", path.field_id)))?;

    if field.tenant_id != tenant_id || field.view_id != path.view_id {
        return Err(AppError::NotFound(format!("Field {} not found", path.field_id)));
    }

    // Check for duplicate key if changing
    if let Some(ref new_key) = req.key {
        if new_key != &field.key {
            let existing_fields = get_view_fields(&storage, tenant_id, path.view_id).await?;

            if existing_fields.iter().any(|f| &f.key == new_key && f.id != path.field_id) {
                return Err(AppError::Validation(format!(
                    "Field with key '{}' already exists",
                    new_key
                )));
            }

            field.key = new_key.clone();
        }
    }

    if let Some(name) = req.name {
        field.name = name;
    }

    if let Some(desc) = req.description {
        field.description = Some(desc);
    }

    if let Some(query) = req.query {
        field.query = query.into();
    }

    if let Some(order) = req.order {
        field.order = order;
    }

    if let Some(deps) = req.depends_on {
        field.depends_on = deps;
    }

    field.updated_at = Utc::now();

    storage
        .update_typed(ViewField::collection_name(), path.field_id, &field)
        .await?;

    Ok(Json(ViewFieldResponse::from(field)))
}

pub async fn delete_view_field(
    State(state): State<Arc<AppState>>,
    Path(path): Path<ViewFieldPath>,
) -> AppResult<StatusCode> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let _view = get_view_by_id(&storage, tenant_id, path.view_id).await?;

    let field: Option<ViewField> = storage
        .read_typed(ViewField::collection_name(), path.field_id)
        .await?;

    if let Some(field) = field {
        if field.tenant_id != tenant_id || field.view_id != path.view_id {
            return Err(AppError::NotFound(format!("Field {} not found", path.field_id)));
        }
    } else {
        return Err(AppError::NotFound(format!("Field {} not found", path.field_id)));
    }

    storage.delete(ViewField::collection_name(), path.field_id).await?;

    Ok(StatusCode::NO_CONTENT)
}

// ============================================
// ViewTrigger CRUD handlers
// ============================================

pub async fn list_view_triggers(
    State(state): State<Arc<AppState>>,
    Path(path): Path<ViewPath>,
) -> AppResult<Json<Vec<ViewTriggerResponse>>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let _view = get_view_by_id(&storage, tenant_id, path.view_id).await?;
    let triggers = get_view_triggers(&storage, tenant_id, path.view_id).await?;

    let response: Vec<ViewTriggerResponse> = triggers.into_iter().map(ViewTriggerResponse::from).collect();

    Ok(Json(response))
}

pub async fn create_view_trigger(
    State(state): State<Arc<AppState>>,
    Path(path): Path<ViewPath>,
    Json(req): Json<CreateViewTriggerRequest>,
) -> AppResult<(StatusCode, Json<ViewTriggerResponse>)> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let _view = get_view_by_id(&storage, tenant_id, path.view_id).await?;

    // Validate trigger config
    match req.trigger_type {
        ViewTriggerType::Event => {
            if req.event_config.is_none() {
                return Err(AppError::Validation(
                    "event_config is required for event triggers".to_string(),
                ));
            }
        }
        ViewTriggerType::Schedule => {
            if req.schedule_config.is_none() {
                return Err(AppError::Validation(
                    "schedule_config is required for schedule triggers".to_string(),
                ));
            }
        }
    }

    let mut trigger = match req.trigger_type {
        ViewTriggerType::Event => ViewTrigger::new_event(
            tenant_id,
            path.view_id,
            req.event_config.unwrap().into(),
        ),
        ViewTriggerType::Schedule => ViewTrigger::new_schedule(
            tenant_id,
            path.view_id,
            req.schedule_config.unwrap().into(),
        ),
    };

    if let Some(is_active) = req.is_active {
        trigger.is_active = is_active;
    }

    // For schedule triggers, calculate next_run_at
    if trigger.trigger_type == ViewTriggerType::Schedule {
        if let Some(ref config) = trigger.schedule_config {
            trigger.next_run_at = calculate_next_run(&config.cron_expression);
        }
    }

    storage
        .create_typed(ViewTrigger::collection_name(), trigger.id, &trigger)
        .await?;

    Ok((StatusCode::CREATED, Json(ViewTriggerResponse::from(trigger))))
}

pub async fn update_view_trigger(
    State(state): State<Arc<AppState>>,
    Path(path): Path<ViewTriggerPath>,
    Json(req): Json<UpdateViewTriggerRequest>,
) -> AppResult<Json<ViewTriggerResponse>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let _view = get_view_by_id(&storage, tenant_id, path.view_id).await?;

    let mut trigger: ViewTrigger = storage
        .read_typed(ViewTrigger::collection_name(), path.trigger_id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Trigger {} not found", path.trigger_id)))?;

    if trigger.tenant_id != tenant_id || trigger.view_id != path.view_id {
        return Err(AppError::NotFound(format!("Trigger {} not found", path.trigger_id)));
    }

    if let Some(is_active) = req.is_active {
        trigger.is_active = is_active;
    }

    if let Some(event_config) = req.event_config {
        trigger.event_config = Some(event_config.into());
    }

    if let Some(schedule_config) = req.schedule_config {
        trigger.schedule_config = Some(schedule_config.into());

        // Recalculate next_run_at
        if trigger.trigger_type == ViewTriggerType::Schedule {
            if let Some(ref config) = trigger.schedule_config {
                trigger.next_run_at = calculate_next_run(&config.cron_expression);
            }
        }
    }

    trigger.updated_at = Utc::now();

    storage
        .update_typed(ViewTrigger::collection_name(), path.trigger_id, &trigger)
        .await?;

    Ok(Json(ViewTriggerResponse::from(trigger)))
}

pub async fn delete_view_trigger(
    State(state): State<Arc<AppState>>,
    Path(path): Path<ViewTriggerPath>,
) -> AppResult<StatusCode> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let _view = get_view_by_id(&storage, tenant_id, path.view_id).await?;

    let trigger: Option<ViewTrigger> = storage
        .read_typed(ViewTrigger::collection_name(), path.trigger_id)
        .await?;

    if let Some(trigger) = trigger {
        if trigger.tenant_id != tenant_id || trigger.view_id != path.view_id {
            return Err(AppError::NotFound(format!("Trigger {} not found", path.trigger_id)));
        }
    } else {
        return Err(AppError::NotFound(format!("Trigger {} not found", path.trigger_id)));
    }

    storage.delete(ViewTrigger::collection_name(), path.trigger_id).await?;

    Ok(StatusCode::NO_CONTENT)
}

// ============================================
// ViewOutput handlers
// ============================================

pub async fn get_view_output(
    State(state): State<Arc<AppState>>,
    Path(path): Path<ViewPath>,
) -> AppResult<Json<ViewOutputResponse>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let view = get_view_by_id(&storage, tenant_id, path.view_id).await?;

    // Try to find existing output
    let outputs: Vec<ViewOutput> = storage
        .list_typed(ViewOutput::collection_name(), &QueryParams::default())
        .await?;

    let existing_output = outputs
        .into_iter()
        .find(|o| o.view_id == view.id && o.tenant_id == tenant_id);

    if let Some(output) = existing_output {
        if !output.is_expired() {
            return Ok(Json(ViewOutputResponse::from(output)));
        }
    }

    // Generate new output
    let fields = get_view_fields(&storage, tenant_id, path.view_id).await?;
    let generator = ViewGenerator::new(storage.clone());
    let output = generator
        .generate(&view, &fields)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to generate view: {}", e)))?;

    // Store the output
    storage
        .create_typed(ViewOutput::collection_name(), output.id, &output)
        .await?;

    Ok(Json(ViewOutputResponse::from(output)))
}

pub async fn regenerate_view(
    State(state): State<Arc<AppState>>,
    Path(path): Path<ViewPath>,
    Json(_req): Json<RegenerateViewRequest>,
) -> AppResult<Json<ViewOutputResponse>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let view = get_view_by_id(&storage, tenant_id, path.view_id).await?;

    // Delete existing outputs
    let outputs: Vec<ViewOutput> = storage
        .list_typed(ViewOutput::collection_name(), &QueryParams::default())
        .await?;

    for output in outputs.into_iter().filter(|o| o.view_id == view.id) {
        storage.delete(ViewOutput::collection_name(), output.id).await?;
    }

    // Generate new output
    let fields = get_view_fields(&storage, tenant_id, path.view_id).await?;
    let generator = ViewGenerator::new(storage.clone());
    let output = generator
        .generate(&view, &fields)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to generate view: {}", e)))?;

    // Store the output
    storage
        .create_typed(ViewOutput::collection_name(), output.id, &output)
        .await?;

    Ok(Json(ViewOutputResponse::from(output)))
}

// ============================================
// Helper functions
// ============================================

fn calculate_next_run(cron_expression: &str) -> Option<chrono::DateTime<Utc>> {
    crate::view_scheduler::calculate_next_run(cron_expression, &Utc::now())
}
