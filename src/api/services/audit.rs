use serde_json::Value;
use uuid::Uuid;

use crate::domain::{AuditAction, AuditLog, AuditLogQuery};
use crate::storage::QueryParams;
use crate::AppState;

/// Audit logger service for recording operations
pub struct AuditLogger<'a> {
    state: &'a AppState,
}

impl<'a> AuditLogger<'a> {
    pub fn new(state: &'a AppState) -> Self {
        Self { state }
    }

    /// Log an audit event
    pub async fn log(&self, log: AuditLog) -> Result<(), String> {
        let storage = self
            .state
            .storage
            .default_storage()
            .map_err(|e| e.to_string())?;

        let value = serde_json::to_value(&log).map_err(|e| e.to_string())?;

        storage
            .create(AuditLog::collection_name(), log.id, value)
            .await
            .map_err(|e| e.to_string())
    }

    /// Log a create operation
    pub async fn log_create(
        &self,
        tenant_id: Uuid,
        user_id: Option<Uuid>,
        user_email: Option<&str>,
        resource_type: &str,
        resource_id: Uuid,
        resource_name: Option<String>,
        new_value: Value,
        ip: Option<&str>,
    ) -> Result<(), String> {
        let mut log = AuditLog::new(tenant_id, AuditAction::Create, resource_type)
            .with_resource(resource_id, resource_name)
            .with_new_value(new_value);

        if let (Some(uid), Some(email)) = (user_id, user_email) {
            log = log.with_user(uid, email);
        }

        if let Some(ip) = ip {
            log = log.with_ip(ip);
        }

        self.log(log).await
    }

    /// Log an update operation
    pub async fn log_update(
        &self,
        tenant_id: Uuid,
        user_id: Option<Uuid>,
        user_email: Option<&str>,
        resource_type: &str,
        resource_id: Uuid,
        resource_name: Option<String>,
        old_value: Option<Value>,
        new_value: Value,
        ip: Option<&str>,
    ) -> Result<(), String> {
        let mut log = AuditLog::new(tenant_id, AuditAction::Update, resource_type)
            .with_resource(resource_id, resource_name)
            .with_new_value(new_value);

        if let Some(old) = old_value {
            log = log.with_old_value(old);
        }

        if let (Some(uid), Some(email)) = (user_id, user_email) {
            log = log.with_user(uid, email);
        }

        if let Some(ip) = ip {
            log = log.with_ip(ip);
        }

        self.log(log).await
    }

    /// Log a delete operation
    pub async fn log_delete(
        &self,
        tenant_id: Uuid,
        user_id: Option<Uuid>,
        user_email: Option<&str>,
        resource_type: &str,
        resource_id: Uuid,
        resource_name: Option<String>,
        old_value: Option<Value>,
        ip: Option<&str>,
    ) -> Result<(), String> {
        let mut log = AuditLog::new(tenant_id, AuditAction::Delete, resource_type)
            .with_resource(resource_id, resource_name);

        if let Some(old) = old_value {
            log = log.with_old_value(old);
        }

        if let (Some(uid), Some(email)) = (user_id, user_email) {
            log = log.with_user(uid, email);
        }

        if let Some(ip) = ip {
            log = log.with_ip(ip);
        }

        self.log(log).await
    }

    /// Log a login event
    pub async fn log_login(
        &self,
        tenant_id: Uuid,
        user_id: Uuid,
        user_email: &str,
        ip: Option<&str>,
        success: bool,
    ) -> Result<(), String> {
        let mut log = AuditLog::new(tenant_id, AuditAction::Login, "auth")
            .with_user(user_id, user_email)
            .with_metadata(serde_json::json!({ "success": success }));

        if let Some(ip) = ip {
            log = log.with_ip(ip);
        }

        self.log(log).await
    }

    /// Log a logout event
    pub async fn log_logout(
        &self,
        tenant_id: Uuid,
        user_id: Uuid,
        user_email: &str,
        ip: Option<&str>,
    ) -> Result<(), String> {
        let mut log = AuditLog::new(tenant_id, AuditAction::Logout, "auth")
            .with_user(user_id, user_email);

        if let Some(ip) = ip {
            log = log.with_ip(ip);
        }

        self.log(log).await
    }

    /// Query audit logs
    pub async fn query(&self, query: &AuditLogQuery) -> Result<Vec<AuditLog>, String> {
        let storage = self
            .state
            .storage
            .default_storage()
            .map_err(|e| e.to_string())?;

        let params = QueryParams {
            limit: query.limit,
            offset: query.offset,
            order_by: Some("created_at".to_string()),
            order_desc: true,
            ..Default::default()
        };

        let values = storage
            .list(AuditLog::collection_name(), &params)
            .await
            .map_err(|e| e.to_string())?;

        let logs: Vec<AuditLog> = values
            .into_iter()
            .filter_map(|v| serde_json::from_value(v).ok())
            .filter(|log: &AuditLog| filter_audit_log(log, query))
            .collect();

        Ok(logs)
    }
}

/// Filter audit log entries based on query parameters
fn filter_audit_log(log: &AuditLog, query: &AuditLogQuery) -> bool {
    if let Some(tenant_id) = query.tenant_id {
        if log.tenant_id != tenant_id {
            return false;
        }
    }

    if let Some(user_id) = query.user_id {
        if log.user_id != Some(user_id) {
            return false;
        }
    }

    if let Some(ref action) = query.action {
        if &log.action != action {
            return false;
        }
    }

    if let Some(ref resource_type) = query.resource_type {
        if &log.resource_type != resource_type {
            return false;
        }
    }

    if let Some(resource_id) = query.resource_id {
        if log.resource_id != Some(resource_id) {
            return false;
        }
    }

    if let Some(from_date) = query.from_date {
        if log.created_at < from_date {
            return false;
        }
    }

    if let Some(to_date) = query.to_date {
        if log.created_at > to_date {
            return false;
        }
    }

    true
}
