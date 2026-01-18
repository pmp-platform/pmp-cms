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
        AvailableTransition, AvailableTransitionsResponse, CreateWorkflowRequest,
        PaginatedResponse, PaginationParams, TransitionEntityRequest, UpdateWorkflowRequest,
        WorkflowHistoryResponse, WorkflowResponse, WorkflowStepResponse,
        WorkflowTransitionResponse,
    },
    domain::{Entity, EntityVersion, Tenant, Workflow, WorkflowHistory},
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

// Workflow CRUD

pub async fn list_workflows(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantPath>,
    Query(params): Query<PaginationParams>,
) -> AppResult<Json<PaginatedResponse<WorkflowResponse>>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let query_params = QueryParams {
        limit: Some(params.limit()),
        offset: Some(params.offset()),
        order_by: params.order_by.clone(),
        order_desc: params.order_desc.unwrap_or(false),
        ..Default::default()
    };

    let workflows: Vec<Workflow> = storage
        .list_typed(Workflow::collection_name(), &query_params)
        .await?;

    let workflows: Vec<Workflow> = workflows
        .into_iter()
        .filter(|w| w.tenant_id == tenant_id)
        .collect();

    let total = workflows.len();
    let response = workflows.into_iter().map(WorkflowResponse::from).collect();

    Ok(Json(PaginatedResponse::new(
        response,
        total,
        params.page.unwrap_or(1),
        params.limit(),
    )))
}

pub async fn get_workflow(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantResourcePath>,
) -> AppResult<Json<WorkflowResponse>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let workflow: Workflow = storage
        .read_typed(Workflow::collection_name(), path.id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Workflow {} not found", path.id)))?;

    if workflow.tenant_id != tenant_id {
        return Err(AppError::NotFound(format!("Workflow {} not found", path.id)));
    }

    Ok(Json(WorkflowResponse::from(workflow)))
}

pub async fn create_workflow(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantPath>,
    Json(req): Json<CreateWorkflowRequest>,
) -> AppResult<(StatusCode, Json<WorkflowResponse>)> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let mut workflow = Workflow::new(tenant_id, req.name);

    if let Some(ref ext_id) = req.external_id {
        validate_external_id(ext_id)?;
        workflow.external_id = ext_id.clone();
    }

    workflow.description = req.description;
    workflow.entity_type_id = req.entity_type_id;
    workflow.steps = req.steps.into_iter().map(Into::into).collect();
    workflow.transitions = req.transitions.into_iter().map(Into::into).collect();

    // Validate transitions reference valid steps
    let step_ids: Vec<Uuid> = workflow.steps.iter().map(|s| s.id).collect();

    for transition in &workflow.transitions {
        if !step_ids.contains(&transition.from_step_id) {
            return Err(AppError::Validation(format!(
                "Transition references unknown from_step_id: {}",
                transition.from_step_id
            )));
        }

        if !step_ids.contains(&transition.to_step_id) {
            return Err(AppError::Validation(format!(
                "Transition references unknown to_step_id: {}",
                transition.to_step_id
            )));
        }
    }

    storage
        .create_typed(Workflow::collection_name(), workflow.id, &workflow)
        .await?;

    Ok((StatusCode::CREATED, Json(WorkflowResponse::from(workflow))))
}

pub async fn update_workflow(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantResourcePath>,
    Json(req): Json<UpdateWorkflowRequest>,
) -> AppResult<Json<WorkflowResponse>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let mut workflow: Workflow = storage
        .read_typed(Workflow::collection_name(), path.id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Workflow {} not found", path.id)))?;

    if workflow.tenant_id != tenant_id {
        return Err(AppError::NotFound(format!("Workflow {} not found", path.id)));
    }

    if let Some(ref ext_id) = req.external_id {
        validate_external_id(ext_id)?;
        workflow.external_id = ext_id.clone();
    }

    if let Some(name) = req.name {
        workflow.name = name;
    }

    if let Some(description) = req.description {
        workflow.description = Some(description);
    }

    if let Some(entity_type_id) = req.entity_type_id {
        workflow.entity_type_id = Some(entity_type_id);
    }

    if let Some(steps) = req.steps {
        workflow.steps = steps.into_iter().map(Into::into).collect();
    }

    if let Some(transitions) = req.transitions {
        workflow.transitions = transitions.into_iter().map(Into::into).collect();
    }

    // Validate transitions reference valid steps
    let step_ids: Vec<Uuid> = workflow.steps.iter().map(|s| s.id).collect();

    for transition in &workflow.transitions {
        if !step_ids.contains(&transition.from_step_id) {
            return Err(AppError::Validation(format!(
                "Transition references unknown from_step_id: {}",
                transition.from_step_id
            )));
        }

        if !step_ids.contains(&transition.to_step_id) {
            return Err(AppError::Validation(format!(
                "Transition references unknown to_step_id: {}",
                transition.to_step_id
            )));
        }
    }

    workflow.updated_at = Utc::now();

    storage
        .update_typed(Workflow::collection_name(), path.id, &workflow)
        .await?;

    Ok(Json(WorkflowResponse::from(workflow)))
}

pub async fn delete_workflow(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantResourcePath>,
) -> AppResult<StatusCode> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    let workflow: Option<Workflow> = storage
        .read_typed(Workflow::collection_name(), path.id)
        .await?;

    if let Some(workflow) = workflow {
        if workflow.tenant_id != tenant_id {
            return Err(AppError::NotFound(format!("Workflow {} not found", path.id)));
        }
    } else {
        return Err(AppError::NotFound(format!("Workflow {} not found", path.id)));
    }

    let deleted = storage.delete(Workflow::collection_name(), path.id).await?;

    if !deleted {
        return Err(AppError::NotFound(format!("Workflow {} not found", path.id)));
    }

    Ok(StatusCode::NO_CONTENT)
}

// Entity Workflow Operations

/// Get available transitions for an entity based on its current workflow state
pub async fn get_entity_transitions(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantResourcePath>,
) -> AppResult<Json<AvailableTransitionsResponse>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    // Get the entity
    let entity: Entity = storage
        .read_typed(Entity::collection_name(), path.id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Entity {} not found", path.id)))?;

    if entity.tenant_id != tenant_id {
        return Err(AppError::NotFound(format!("Entity {} not found", path.id)));
    }

    // Get the latest version
    let versions: Vec<EntityVersion> = storage
        .list_typed(EntityVersion::collection_name(), &QueryParams::default())
        .await?;

    let version = versions
        .into_iter()
        .filter(|v| v.entity_id == entity.id)
        .max_by_key(|v| v.version)
        .ok_or_else(|| AppError::NotFound("No version found for entity".to_string()))?;

    // Find workflow for this entity type
    let workflows: Vec<Workflow> = storage
        .list_typed(Workflow::collection_name(), &QueryParams::default())
        .await?;

    let workflow = workflows
        .into_iter()
        .find(|w| w.tenant_id == tenant_id && w.entity_type_id == Some(entity.entity_type_id))
        .ok_or_else(|| {
            AppError::NotFound("No workflow found for this entity type".to_string())
        })?;

    // Find current step based on entity status
    let current_step = workflow
        .steps
        .iter()
        .find(|s| s.status == version.status.to_string());

    let current_step_response = current_step.map(|s| WorkflowStepResponse::from(s.clone()));

    // Get available transitions from current step
    let available_transitions = if let Some(step) = current_step {
        workflow
            .transitions
            .iter()
            .filter(|t| t.from_step_id == step.id)
            .filter_map(|t| {
                workflow
                    .steps
                    .iter()
                    .find(|s| s.id == t.to_step_id)
                    .map(|to_step| AvailableTransition {
                        transition: WorkflowTransitionResponse::from(t.clone()),
                        to_step: WorkflowStepResponse::from(to_step.clone()),
                    })
            })
            .collect()
    } else {
        // If no current step, show transitions from initial step
        workflow
            .steps
            .iter()
            .find(|s| s.is_initial)
            .map(|initial| {
                workflow
                    .transitions
                    .iter()
                    .filter(|t| t.from_step_id == initial.id)
                    .filter_map(|t| {
                        workflow
                            .steps
                            .iter()
                            .find(|s| s.id == t.to_step_id)
                            .map(|to_step| AvailableTransition {
                                transition: WorkflowTransitionResponse::from(t.clone()),
                                to_step: WorkflowStepResponse::from(to_step.clone()),
                            })
                    })
                    .collect()
            })
            .unwrap_or_default()
    };

    Ok(Json(AvailableTransitionsResponse {
        current_step: current_step_response,
        available_transitions,
    }))
}

/// Transition an entity to a new workflow state
pub async fn transition_entity(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantResourcePath>,
    Json(req): Json<TransitionEntityRequest>,
) -> AppResult<Json<WorkflowHistoryResponse>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    // Get the entity
    let entity: Entity = storage
        .read_typed(Entity::collection_name(), path.id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Entity {} not found", path.id)))?;

    if entity.tenant_id != tenant_id {
        return Err(AppError::NotFound(format!("Entity {} not found", path.id)));
    }

    // Get the latest version
    let versions: Vec<EntityVersion> = storage
        .list_typed(EntityVersion::collection_name(), &QueryParams::default())
        .await?;

    let mut version = versions
        .into_iter()
        .filter(|v| v.entity_id == entity.id)
        .max_by_key(|v| v.version)
        .ok_or_else(|| AppError::NotFound("No version found for entity".to_string()))?;

    // Find workflow for this entity type
    let workflows: Vec<Workflow> = storage
        .list_typed(Workflow::collection_name(), &QueryParams::default())
        .await?;

    let workflow = workflows
        .into_iter()
        .find(|w| w.tenant_id == tenant_id && w.entity_type_id == Some(entity.entity_type_id))
        .ok_or_else(|| {
            AppError::NotFound("No workflow found for this entity type".to_string())
        })?;

    // Find the transition
    let transition = workflow
        .transitions
        .iter()
        .find(|t| t.id == req.transition_id)
        .ok_or_else(|| AppError::NotFound("Transition not found".to_string()))?;

    // Find current step
    let current_step = workflow
        .steps
        .iter()
        .find(|s| s.status == version.status.to_string());

    // Validate transition is valid from current step
    if let Some(step) = current_step {
        if transition.from_step_id != step.id {
            return Err(AppError::Validation(
                "Invalid transition from current state".to_string(),
            ));
        }
    }

    // Get the target step
    let to_step = workflow
        .steps
        .iter()
        .find(|s| s.id == transition.to_step_id)
        .ok_or_else(|| AppError::NotFound("Target step not found".to_string()))?;

    // Update entity status
    let new_status = to_step.status.parse().unwrap_or(version.status.clone());
    version.status = new_status;

    storage
        .update_typed(EntityVersion::collection_name(), version.id, &version)
        .await?;

    // Create history entry
    let mut history = WorkflowHistory::new(
        tenant_id,
        entity.id,
        workflow.id,
        current_step.map(|s| s.id),
        to_step.id,
    );
    history.transition_id = Some(transition.id);
    history.comment = req.comment;

    storage
        .create_typed(WorkflowHistory::collection_name(), history.id, &history)
        .await?;

    Ok(Json(WorkflowHistoryResponse::from(history)))
}

/// Get workflow history for an entity
pub async fn get_entity_workflow_history(
    State(state): State<Arc<AppState>>,
    Path(path): Path<TenantResourcePath>,
) -> AppResult<Json<Vec<WorkflowHistoryResponse>>> {
    let tenant_id = resolve_tenant_id(&state, &path.tenant_external_id).await?;
    let storage = state.storage.default_storage()?;

    // Verify entity exists and belongs to tenant
    let entity: Entity = storage
        .read_typed(Entity::collection_name(), path.id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Entity {} not found", path.id)))?;

    if entity.tenant_id != tenant_id {
        return Err(AppError::NotFound(format!("Entity {} not found", path.id)));
    }

    // Get history
    let history: Vec<WorkflowHistory> = storage
        .list_typed(WorkflowHistory::collection_name(), &QueryParams::default())
        .await?;

    let history: Vec<WorkflowHistoryResponse> = history
        .into_iter()
        .filter(|h| h.entity_id == path.id && h.tenant_id == tenant_id)
        .map(WorkflowHistoryResponse::from)
        .collect();

    Ok(Json(history))
}
