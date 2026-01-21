use std::sync::Arc;

use axum::{
    extract::{Path, Query, State},
    Json,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::api::services::AuditLogger;
use crate::domain::{AuditAction, AuditLog, AuditLogQuery, Tenant};
use crate::error::{AppError, AppResult};
use crate::storage::QueryParams;
use crate::AppState;

/// Query parameters for listing audit logs
#[derive(Debug, Deserialize)]
pub struct AuditLogParams {
    pub user_id: Option<Uuid>,
    pub action: Option<String>,
    pub resource_type: Option<String>,
    pub resource_id: Option<Uuid>,
    pub from_date: Option<String>,
    pub to_date: Option<String>,
    pub limit: Option<usize>,
    pub offset: Option<usize>,
}

/// Response for a single audit log entry
#[derive(Debug, Serialize)]
pub struct AuditLogResponse {
    pub id: Uuid,
    pub user_id: Option<Uuid>,
    pub user_email: Option<String>,
    pub action: String,
    pub resource_type: String,
    pub resource_id: Option<Uuid>,
    pub resource_name: Option<String>,
    pub ip_address: Option<String>,
    pub created_at: String,
}

impl From<AuditLog> for AuditLogResponse {
    fn from(log: AuditLog) -> Self {
        Self {
            id: log.id,
            user_id: log.user_id,
            user_email: log.user_email,
            action: log.action.to_string(),
            resource_type: log.resource_type,
            resource_id: log.resource_id,
            resource_name: log.resource_name,
            ip_address: log.ip_address,
            created_at: log.created_at.to_rfc3339(),
        }
    }
}

/// Response for listing audit logs
#[derive(Debug, Serialize)]
pub struct AuditLogListResponse {
    pub logs: Vec<AuditLogResponse>,
    pub total: usize,
}

/// List audit logs for a tenant
pub async fn list_audit_logs(
    State(state): State<Arc<AppState>>,
    Path(tenant_external_id): Path<String>,
    Query(params): Query<AuditLogParams>,
) -> AppResult<Json<AuditLogListResponse>> {
    // Get tenant ID
    let storage = state.storage.default_storage()?;
    let tenant_values = storage.list(Tenant::collection_name(), &QueryParams::default()).await?;

    let tenant: Tenant = tenant_values
        .into_iter()
        .filter_map(|v| serde_json::from_value(v).ok())
        .find(|t: &Tenant| t.external_id == tenant_external_id)
        .ok_or_else(|| AppError::NotFound("Tenant not found".into()))?;

    let action = params.action.and_then(|a| parse_action(&a));
    let from_date = params.from_date.and_then(|d| chrono::DateTime::parse_from_rfc3339(&d).ok().map(|dt| dt.with_timezone(&chrono::Utc)));
    let to_date = params.to_date.and_then(|d| chrono::DateTime::parse_from_rfc3339(&d).ok().map(|dt| dt.with_timezone(&chrono::Utc)));

    let mut query = AuditLogQuery::for_tenant(tenant.id)
        .with_pagination(params.limit.unwrap_or(100), params.offset.unwrap_or(0));

    if let Some(user_id) = params.user_id {
        query = query.with_user(user_id);
    }

    if let Some(action) = action {
        query = query.with_action(action);
    }

    if let Some(ref resource_type) = params.resource_type {
        query = query.with_resource_type(resource_type);
    }

    if let Some(resource_id) = params.resource_id {
        query = query.with_resource_id(resource_id);
    }

    if let (Some(from), Some(to)) = (from_date, to_date) {
        query = query.with_date_range(from, to);
    }

    let audit_logger = AuditLogger::new(&state);
    let logs = audit_logger.query(&query).await.map_err(|e| {
        AppError::Internal(format!("Failed to query audit logs: {}", e))
    })?;

    let total = logs.len();
    let responses: Vec<AuditLogResponse> = logs.into_iter().map(|l| l.into()).collect();

    Ok(Json(AuditLogListResponse {
        logs: responses,
        total,
    }))
}

/// Get a single audit log entry
pub async fn get_audit_log(
    State(state): State<Arc<AppState>>,
    Path((tenant_external_id, log_id)): Path<(String, Uuid)>,
) -> AppResult<Json<AuditLogResponse>> {
    // Get tenant ID
    let storage = state.storage.default_storage()?;
    let tenant_values = storage.list(Tenant::collection_name(), &QueryParams::default()).await?;

    let tenant: Tenant = tenant_values
        .into_iter()
        .filter_map(|v| serde_json::from_value(v).ok())
        .find(|t: &Tenant| t.external_id == tenant_external_id)
        .ok_or_else(|| AppError::NotFound("Tenant not found".into()))?;

    // Get the specific audit log
    let log_value = storage
        .read(AuditLog::collection_name(), log_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Audit log not found".into()))?;

    let log: AuditLog = serde_json::from_value(log_value)
        .map_err(|e| AppError::Internal(format!("Failed to parse audit log: {}", e)))?;

    // Verify tenant
    if log.tenant_id != tenant.id {
        return Err(AppError::NotFound("Audit log not found".into()));
    }

    Ok(Json(log.into()))
}

/// Parse action string to AuditAction
fn parse_action(action: &str) -> Option<AuditAction> {
    match action.to_lowercase().as_str() {
        "create" => Some(AuditAction::Create),
        "read" => Some(AuditAction::Read),
        "update" => Some(AuditAction::Update),
        "delete" => Some(AuditAction::Delete),
        "login" => Some(AuditAction::Login),
        "logout" => Some(AuditAction::Logout),
        "password_change" => Some(AuditAction::PasswordChange),
        "permission_change" => Some(AuditAction::PermissionChange),
        "export" => Some(AuditAction::Export),
        "import" => Some(AuditAction::Import),
        _ => None,
    }
}
