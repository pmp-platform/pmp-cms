use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowStep {
    pub id: Uuid,
    pub name: String,
    pub status: String,
    pub order: i32,
    #[serde(default)]
    pub is_initial: bool,
    #[serde(default)]
    pub is_final: bool,
}

impl WorkflowStep {
    pub fn new(name: String, status: String, order: i32) -> Self {
        Self {
            id: Uuid::new_v4(),
            name,
            status,
            order,
            is_initial: false,
            is_final: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowTransition {
    pub id: Uuid,
    pub from_step_id: Uuid,
    pub to_step_id: Uuid,
    pub name: String,
    pub allowed_role_ids: Vec<Uuid>,
}

impl WorkflowTransition {
    pub fn new(from_step_id: Uuid, to_step_id: Uuid, name: String) -> Self {
        Self {
            id: Uuid::new_v4(),
            from_step_id,
            to_step_id,
            name,
            allowed_role_ids: Vec::new(),
        }
    }
}

/// Tracks the history of workflow transitions for an entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowHistory {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub entity_id: Uuid,
    pub workflow_id: Uuid,
    pub from_step_id: Option<Uuid>,
    pub to_step_id: Uuid,
    pub transition_id: Option<Uuid>,
    pub user_id: Option<Uuid>,
    pub comment: Option<String>,
    pub created_at: DateTime<Utc>,
}

impl WorkflowHistory {
    pub fn new(
        tenant_id: Uuid,
        entity_id: Uuid,
        workflow_id: Uuid,
        from_step_id: Option<Uuid>,
        to_step_id: Uuid,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            tenant_id,
            entity_id,
            workflow_id,
            from_step_id,
            to_step_id,
            transition_id: None,
            user_id: None,
            comment: None,
            created_at: Utc::now(),
        }
    }

    pub fn collection_name() -> &'static str {
        "workflow_history"
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Workflow {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub external_id: String,
    pub name: String,
    pub description: Option<String>,
    pub entity_type_id: Option<Uuid>,
    pub steps: Vec<WorkflowStep>,
    pub transitions: Vec<WorkflowTransition>,
    pub storage_id: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Workflow {
    pub fn new(tenant_id: Uuid, name: String) -> Self {
        let id = Uuid::new_v4();
        let now = Utc::now();
        Self {
            id,
            tenant_id,
            external_id: id.to_string(),
            name,
            description: None,
            entity_type_id: None,
            steps: Vec::new(),
            transitions: Vec::new(),
            storage_id: None,
            created_at: now,
            updated_at: now,
        }
    }

    pub fn collection_name() -> &'static str {
        "workflows"
    }
}
