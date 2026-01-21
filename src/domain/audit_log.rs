use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

/// Audit log action types
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AuditAction {
    Create,
    Read,
    Update,
    Delete,
    Login,
    Logout,
    PasswordChange,
    PermissionChange,
    Export,
    Import,
}

impl std::fmt::Display for AuditAction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AuditAction::Create => write!(f, "create"),
            AuditAction::Read => write!(f, "read"),
            AuditAction::Update => write!(f, "update"),
            AuditAction::Delete => write!(f, "delete"),
            AuditAction::Login => write!(f, "login"),
            AuditAction::Logout => write!(f, "logout"),
            AuditAction::PasswordChange => write!(f, "password_change"),
            AuditAction::PermissionChange => write!(f, "permission_change"),
            AuditAction::Export => write!(f, "export"),
            AuditAction::Import => write!(f, "import"),
        }
    }
}

/// Audit log entry for tracking all operations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditLog {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub user_id: Option<Uuid>,
    pub user_email: Option<String>,
    pub action: AuditAction,
    pub resource_type: String,
    pub resource_id: Option<Uuid>,
    pub resource_name: Option<String>,
    pub old_value: Option<Value>,
    pub new_value: Option<Value>,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub metadata: Option<Value>,
    pub created_at: DateTime<Utc>,
}

impl AuditLog {
    pub fn collection_name() -> &'static str {
        "audit_logs"
    }

    /// Create a new audit log entry
    pub fn new(tenant_id: Uuid, action: AuditAction, resource_type: impl Into<String>) -> Self {
        Self {
            id: Uuid::new_v4(),
            tenant_id,
            user_id: None,
            user_email: None,
            action,
            resource_type: resource_type.into(),
            resource_id: None,
            resource_name: None,
            old_value: None,
            new_value: None,
            ip_address: None,
            user_agent: None,
            metadata: None,
            created_at: Utc::now(),
        }
    }

    /// Set the user who performed the action
    pub fn with_user(mut self, user_id: Uuid, email: impl Into<String>) -> Self {
        self.user_id = Some(user_id);
        self.user_email = Some(email.into());
        self
    }

    /// Set the resource details
    pub fn with_resource(mut self, id: Uuid, name: Option<String>) -> Self {
        self.resource_id = Some(id);
        self.resource_name = name;
        self
    }

    /// Set the old value (for updates)
    pub fn with_old_value(mut self, value: Value) -> Self {
        self.old_value = Some(value);
        self
    }

    /// Set the new value (for creates/updates)
    pub fn with_new_value(mut self, value: Value) -> Self {
        self.new_value = Some(value);
        self
    }

    /// Set the client IP address
    pub fn with_ip(mut self, ip: impl Into<String>) -> Self {
        self.ip_address = Some(ip.into());
        self
    }

    /// Set the client user agent
    pub fn with_user_agent(mut self, agent: impl Into<String>) -> Self {
        self.user_agent = Some(agent.into());
        self
    }

    /// Set additional metadata
    pub fn with_metadata(mut self, metadata: Value) -> Self {
        self.metadata = Some(metadata);
        self
    }
}

/// Parameters for querying audit logs
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AuditLogQuery {
    pub tenant_id: Option<Uuid>,
    pub user_id: Option<Uuid>,
    pub action: Option<AuditAction>,
    pub resource_type: Option<String>,
    pub resource_id: Option<Uuid>,
    pub from_date: Option<DateTime<Utc>>,
    pub to_date: Option<DateTime<Utc>>,
    pub limit: Option<usize>,
    pub offset: Option<usize>,
}

impl AuditLogQuery {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn for_tenant(tenant_id: Uuid) -> Self {
        Self {
            tenant_id: Some(tenant_id),
            ..Default::default()
        }
    }

    pub fn with_user(mut self, user_id: Uuid) -> Self {
        self.user_id = Some(user_id);
        self
    }

    pub fn with_action(mut self, action: AuditAction) -> Self {
        self.action = Some(action);
        self
    }

    pub fn with_resource_type(mut self, resource_type: impl Into<String>) -> Self {
        self.resource_type = Some(resource_type.into());
        self
    }

    pub fn with_resource_id(mut self, resource_id: Uuid) -> Self {
        self.resource_id = Some(resource_id);
        self
    }

    pub fn with_date_range(mut self, from: DateTime<Utc>, to: DateTime<Utc>) -> Self {
        self.from_date = Some(from);
        self.to_date = Some(to);
        self
    }

    pub fn with_pagination(mut self, limit: usize, offset: usize) -> Self {
        self.limit = Some(limit);
        self.offset = Some(offset);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_audit_log_new() {
        let tenant_id = Uuid::new_v4();
        let log = AuditLog::new(tenant_id, AuditAction::Create, "entities");

        assert_eq!(log.tenant_id, tenant_id);
        assert_eq!(log.action, AuditAction::Create);
        assert_eq!(log.resource_type, "entities");
        assert!(log.user_id.is_none());
    }

    #[test]
    fn test_audit_log_with_user() {
        let tenant_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();
        let log = AuditLog::new(tenant_id, AuditAction::Update, "entities")
            .with_user(user_id, "test@example.com");

        assert_eq!(log.user_id, Some(user_id));
        assert_eq!(log.user_email, Some("test@example.com".to_string()));
    }

    #[test]
    fn test_audit_log_with_resource() {
        let tenant_id = Uuid::new_v4();
        let resource_id = Uuid::new_v4();
        let log = AuditLog::new(tenant_id, AuditAction::Delete, "entities")
            .with_resource(resource_id, Some("my-entity".to_string()));

        assert_eq!(log.resource_id, Some(resource_id));
        assert_eq!(log.resource_name, Some("my-entity".to_string()));
    }

    #[test]
    fn test_audit_action_display() {
        assert_eq!(AuditAction::Create.to_string(), "create");
        assert_eq!(AuditAction::PasswordChange.to_string(), "password_change");
    }

    #[test]
    fn test_audit_log_query_builder() {
        let tenant_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();

        let query = AuditLogQuery::for_tenant(tenant_id)
            .with_user(user_id)
            .with_action(AuditAction::Create)
            .with_resource_type("entities")
            .with_pagination(10, 0);

        assert_eq!(query.tenant_id, Some(tenant_id));
        assert_eq!(query.user_id, Some(user_id));
        assert_eq!(query.action, Some(AuditAction::Create));
        assert_eq!(query.resource_type, Some("entities".to_string()));
        assert_eq!(query.limit, Some(10));
        assert_eq!(query.offset, Some(0));
    }
}
