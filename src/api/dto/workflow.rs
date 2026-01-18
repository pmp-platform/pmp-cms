use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::domain::{Workflow, WorkflowHistory, WorkflowStep, WorkflowTransition};

// Step DTOs

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct WorkflowStepDto {
    /// Optional step ID (auto-generated if not provided)
    pub id: Option<Uuid>,
    /// Step name
    pub name: String,
    /// Status associated with this step
    pub status: String,
    /// Display order
    pub order: i32,
    /// Whether this is the initial step
    #[serde(default)]
    pub is_initial: bool,
    /// Whether this is a final step
    #[serde(default)]
    pub is_final: bool,
}

impl From<WorkflowStepDto> for WorkflowStep {
    fn from(dto: WorkflowStepDto) -> Self {
        Self {
            id: dto.id.unwrap_or_else(Uuid::new_v4),
            name: dto.name,
            status: dto.status,
            order: dto.order,
            is_initial: dto.is_initial,
            is_final: dto.is_final,
        }
    }
}

// Transition DTOs

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct WorkflowTransitionDto {
    /// Optional transition ID (auto-generated if not provided)
    pub id: Option<Uuid>,
    /// Source step ID
    pub from_step_id: Uuid,
    /// Target step ID
    pub to_step_id: Uuid,
    /// Transition name
    pub name: String,
    /// Role IDs allowed to perform this transition
    #[serde(default)]
    pub allowed_role_ids: Vec<Uuid>,
}

impl From<WorkflowTransitionDto> for WorkflowTransition {
    fn from(dto: WorkflowTransitionDto) -> Self {
        Self {
            id: dto.id.unwrap_or_else(Uuid::new_v4),
            from_step_id: dto.from_step_id,
            to_step_id: dto.to_step_id,
            name: dto.name,
            allowed_role_ids: dto.allowed_role_ids,
        }
    }
}

// Workflow Request DTOs

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateWorkflowRequest {
    /// Workflow name
    pub name: String,
    /// Optional external ID
    pub external_id: Option<String>,
    /// Optional description
    pub description: Option<String>,
    /// Entity type ID this workflow applies to
    pub entity_type_id: Option<Uuid>,
    /// Workflow steps
    #[serde(default)]
    pub steps: Vec<WorkflowStepDto>,
    /// Workflow transitions
    #[serde(default)]
    pub transitions: Vec<WorkflowTransitionDto>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateWorkflowRequest {
    /// New workflow name
    pub name: Option<String>,
    /// New external ID
    pub external_id: Option<String>,
    /// New description
    pub description: Option<String>,
    /// New entity type ID
    pub entity_type_id: Option<Uuid>,
    /// New workflow steps
    pub steps: Option<Vec<WorkflowStepDto>>,
    /// New workflow transitions
    pub transitions: Option<Vec<WorkflowTransitionDto>>,
}

// Workflow Response DTOs

#[derive(Debug, Serialize, ToSchema)]
pub struct WorkflowStepResponse {
    /// Step ID
    pub id: Uuid,
    /// Step name
    pub name: String,
    /// Status associated with this step
    pub status: String,
    /// Display order
    pub order: i32,
    /// Whether this is the initial step
    pub is_initial: bool,
    /// Whether this is a final step
    pub is_final: bool,
}

impl From<WorkflowStep> for WorkflowStepResponse {
    fn from(step: WorkflowStep) -> Self {
        Self {
            id: step.id,
            name: step.name,
            status: step.status,
            order: step.order,
            is_initial: step.is_initial,
            is_final: step.is_final,
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct WorkflowTransitionResponse {
    /// Transition ID
    pub id: Uuid,
    /// Source step ID
    pub from_step_id: Uuid,
    /// Target step ID
    pub to_step_id: Uuid,
    /// Transition name
    pub name: String,
    /// Role IDs allowed to perform this transition
    pub allowed_role_ids: Vec<Uuid>,
}

impl From<WorkflowTransition> for WorkflowTransitionResponse {
    fn from(t: WorkflowTransition) -> Self {
        Self {
            id: t.id,
            from_step_id: t.from_step_id,
            to_step_id: t.to_step_id,
            name: t.name,
            allowed_role_ids: t.allowed_role_ids,
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct WorkflowResponse {
    /// Unique identifier
    pub id: Uuid,
    /// External identifier
    pub external_id: String,
    /// Workflow name
    pub name: String,
    /// Optional description
    pub description: Option<String>,
    /// Entity type ID this workflow applies to
    pub entity_type_id: Option<Uuid>,
    /// Workflow steps
    pub steps: Vec<WorkflowStepResponse>,
    /// Workflow transitions
    pub transitions: Vec<WorkflowTransitionResponse>,
    /// Creation timestamp
    pub created_at: DateTime<Utc>,
    /// Last update timestamp
    pub updated_at: DateTime<Utc>,
}

impl From<Workflow> for WorkflowResponse {
    fn from(w: Workflow) -> Self {
        Self {
            id: w.id,
            external_id: w.external_id,
            name: w.name,
            description: w.description,
            entity_type_id: w.entity_type_id,
            steps: w.steps.into_iter().map(Into::into).collect(),
            transitions: w.transitions.into_iter().map(Into::into).collect(),
            created_at: w.created_at,
            updated_at: w.updated_at,
        }
    }
}

// Entity Transition DTOs

#[derive(Debug, Deserialize, ToSchema)]
pub struct TransitionEntityRequest {
    /// Transition ID to execute
    pub transition_id: Uuid,
    /// Optional comment for the transition
    pub comment: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct WorkflowHistoryResponse {
    /// History entry ID
    pub id: Uuid,
    /// Entity ID
    pub entity_id: Uuid,
    /// Workflow ID
    pub workflow_id: Uuid,
    /// Source step ID (None if initial)
    pub from_step_id: Option<Uuid>,
    /// Target step ID
    pub to_step_id: Uuid,
    /// Transition ID used
    pub transition_id: Option<Uuid>,
    /// User who performed the transition
    pub user_id: Option<Uuid>,
    /// Optional comment
    pub comment: Option<String>,
    /// Timestamp of the transition
    pub created_at: DateTime<Utc>,
}

impl From<WorkflowHistory> for WorkflowHistoryResponse {
    fn from(h: WorkflowHistory) -> Self {
        Self {
            id: h.id,
            entity_id: h.entity_id,
            workflow_id: h.workflow_id,
            from_step_id: h.from_step_id,
            to_step_id: h.to_step_id,
            transition_id: h.transition_id,
            user_id: h.user_id,
            comment: h.comment,
            created_at: h.created_at,
        }
    }
}

/// Response for available transitions for an entity
#[derive(Debug, Serialize, ToSchema)]
pub struct AvailableTransitionsResponse {
    /// Current workflow step (None if entity not in workflow)
    pub current_step: Option<WorkflowStepResponse>,
    /// Available transitions from current step
    pub available_transitions: Vec<AvailableTransition>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AvailableTransition {
    /// The transition
    pub transition: WorkflowTransitionResponse,
    /// The target step
    pub to_step: WorkflowStepResponse,
}
