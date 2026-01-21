use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Webhook event types
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WebhookEventType {
    // Entity events
    EntityCreated,
    EntityUpdated,
    EntityDeleted,
    EntityPublished,
    EntityUnpublished,
    EntityPromoted,
    EntityDemoted,

    // Category events
    CategoryCreated,
    CategoryUpdated,
    CategoryDeleted,

    // Entity type events
    EntityTypeCreated,
    EntityTypeUpdated,
    EntityTypeDeleted,

    // Tag events
    TagCreated,
    TagUpdated,
    TagDeleted,

    // User events
    UserCreated,
    UserUpdated,
    UserDeleted,
    UserLogin,
    UserLogout,

    // Attachment events
    AttachmentUploaded,
    AttachmentDeleted,

    // Workflow events
    WorkflowTransition,

    // Wildcard (all events)
    All,
}

impl std::fmt::Display for WebhookEventType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            Self::EntityCreated => "entity.created",
            Self::EntityUpdated => "entity.updated",
            Self::EntityDeleted => "entity.deleted",
            Self::EntityPublished => "entity.published",
            Self::EntityUnpublished => "entity.unpublished",
            Self::EntityPromoted => "entity.promoted",
            Self::EntityDemoted => "entity.demoted",
            Self::CategoryCreated => "category.created",
            Self::CategoryUpdated => "category.updated",
            Self::CategoryDeleted => "category.deleted",
            Self::EntityTypeCreated => "entity_type.created",
            Self::EntityTypeUpdated => "entity_type.updated",
            Self::EntityTypeDeleted => "entity_type.deleted",
            Self::TagCreated => "tag.created",
            Self::TagUpdated => "tag.updated",
            Self::TagDeleted => "tag.deleted",
            Self::UserCreated => "user.created",
            Self::UserUpdated => "user.updated",
            Self::UserDeleted => "user.deleted",
            Self::UserLogin => "user.login",
            Self::UserLogout => "user.logout",
            Self::AttachmentUploaded => "attachment.uploaded",
            Self::AttachmentDeleted => "attachment.deleted",
            Self::WorkflowTransition => "workflow.transition",
            Self::All => "*",
        };
        write!(f, "{}", s)
    }
}

/// Webhook configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Webhook {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub external_id: String,
    pub name: String,
    pub description: Option<String>,
    pub url: String,
    pub events: Vec<WebhookEventType>,
    pub secret: String,
    pub is_active: bool,
    pub headers: Option<serde_json::Value>,
    pub timeout_secs: u32,
    pub max_retries: u32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Default for Webhook {
    fn default() -> Self {
        let now = Utc::now();
        let id = Uuid::new_v4();

        Self {
            id,
            tenant_id: Uuid::nil(),
            external_id: id.to_string(),
            name: String::new(),
            description: None,
            url: String::new(),
            events: vec![],
            secret: generate_webhook_secret(),
            is_active: true,
            headers: None,
            timeout_secs: 30,
            max_retries: 3,
            created_at: now,
            updated_at: now,
        }
    }
}

impl Webhook {
    pub fn new(tenant_id: Uuid, name: String, url: String, events: Vec<WebhookEventType>) -> Self {
        Self {
            tenant_id,
            name,
            url,
            events,
            ..Default::default()
        }
    }

    pub fn matches_event(&self, event_type: &WebhookEventType) -> bool {
        self.events.contains(&WebhookEventType::All) || self.events.contains(event_type)
    }

    pub fn collection_name() -> &'static str {
        "webhooks"
    }
}

/// Webhook delivery status
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeliveryStatus {
    Pending,
    Success,
    Failed,
    Retrying,
}

/// Webhook delivery record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebhookDelivery {
    pub id: Uuid,
    pub webhook_id: Uuid,
    pub tenant_id: Uuid,
    pub event_type: WebhookEventType,
    pub payload: serde_json::Value,
    pub status: DeliveryStatus,
    pub attempt_count: u32,
    pub last_attempt_at: Option<DateTime<Utc>>,
    pub next_retry_at: Option<DateTime<Utc>>,
    pub response_status: Option<u16>,
    pub response_body: Option<String>,
    pub error_message: Option<String>,
    pub duration_ms: Option<u64>,
    pub created_at: DateTime<Utc>,
}

impl Default for WebhookDelivery {
    fn default() -> Self {
        Self {
            id: Uuid::new_v4(),
            webhook_id: Uuid::nil(),
            tenant_id: Uuid::nil(),
            event_type: WebhookEventType::All,
            payload: serde_json::Value::Null,
            status: DeliveryStatus::Pending,
            attempt_count: 0,
            last_attempt_at: None,
            next_retry_at: None,
            response_status: None,
            response_body: None,
            error_message: None,
            duration_ms: None,
            created_at: Utc::now(),
        }
    }
}

impl WebhookDelivery {
    pub fn new(
        webhook_id: Uuid,
        tenant_id: Uuid,
        event_type: WebhookEventType,
        payload: serde_json::Value,
    ) -> Self {
        Self {
            webhook_id,
            tenant_id,
            event_type,
            payload,
            ..Default::default()
        }
    }

    pub fn mark_success(&mut self, response_status: u16, response_body: Option<String>, duration_ms: u64) {
        self.status = DeliveryStatus::Success;
        self.response_status = Some(response_status);
        self.response_body = response_body;
        self.duration_ms = Some(duration_ms);
        self.last_attempt_at = Some(Utc::now());
        self.attempt_count += 1;
    }

    pub fn mark_failed(&mut self, error: String, response_status: Option<u16>) {
        self.status = DeliveryStatus::Failed;
        self.error_message = Some(error);
        self.response_status = response_status;
        self.last_attempt_at = Some(Utc::now());
        self.attempt_count += 1;
    }

    pub fn schedule_retry(&mut self, next_retry_at: DateTime<Utc>) {
        self.status = DeliveryStatus::Retrying;
        self.next_retry_at = Some(next_retry_at);
        self.last_attempt_at = Some(Utc::now());
        self.attempt_count += 1;
    }

    pub fn collection_name() -> &'static str {
        "webhook_deliveries"
    }
}

/// Webhook event payload sent to subscribers
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebhookPayload {
    pub id: Uuid,
    pub event: String,
    pub tenant_id: Uuid,
    pub resource_type: String,
    pub resource_id: Uuid,
    pub data: serde_json::Value,
    pub timestamp: DateTime<Utc>,
}

impl WebhookPayload {
    pub fn new(
        event_type: &WebhookEventType,
        tenant_id: Uuid,
        resource_type: &str,
        resource_id: Uuid,
        data: serde_json::Value,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            event: event_type.to_string(),
            tenant_id,
            resource_type: resource_type.to_string(),
            resource_id,
            data,
            timestamp: Utc::now(),
        }
    }
}

/// Query parameters for listing webhook deliveries
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct WebhookDeliveryQuery {
    pub webhook_id: Option<Uuid>,
    pub event_type: Option<WebhookEventType>,
    pub status: Option<DeliveryStatus>,
    pub from_date: Option<DateTime<Utc>>,
    pub to_date: Option<DateTime<Utc>>,
    pub limit: Option<usize>,
    pub offset: Option<usize>,
}

fn generate_webhook_secret() -> String {
    use rand::Rng;
    let mut rng = rand::rng();
    let bytes: [u8; 32] = rng.random();
    hex::encode(bytes)
}

/// Generate HMAC-SHA256 signature for webhook payload
pub fn generate_signature(secret: &str, payload: &[u8]) -> String {
    use sha2::Sha256;
    use hmac::{Hmac, Mac};

    type HmacSha256 = Hmac<Sha256>;

    let mut mac = HmacSha256::new_from_slice(secret.as_bytes())
        .expect("HMAC can take key of any size");
    mac.update(payload);
    let result = mac.finalize();

    format!("sha256={}", hex::encode(result.into_bytes()))
}

/// Verify webhook signature
pub fn verify_signature(secret: &str, payload: &[u8], signature: &str) -> bool {
    let expected = generate_signature(secret, payload);
    // Use constant-time comparison to prevent timing attacks
    constant_time_eq(expected.as_bytes(), signature.as_bytes())
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }

    let mut result = 0u8;

    for (x, y) in a.iter().zip(b.iter()) {
        result |= x ^ y;
    }

    result == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_webhook_event_type_display() {
        assert_eq!(WebhookEventType::EntityCreated.to_string(), "entity.created");
        assert_eq!(WebhookEventType::All.to_string(), "*");
    }

    #[test]
    fn test_webhook_matches_event() {
        let mut webhook = Webhook::default();
        webhook.events = vec![WebhookEventType::EntityCreated, WebhookEventType::EntityUpdated];

        assert!(webhook.matches_event(&WebhookEventType::EntityCreated));
        assert!(webhook.matches_event(&WebhookEventType::EntityUpdated));
        assert!(!webhook.matches_event(&WebhookEventType::EntityDeleted));
    }

    #[test]
    fn test_webhook_matches_all_events() {
        let mut webhook = Webhook::default();
        webhook.events = vec![WebhookEventType::All];

        assert!(webhook.matches_event(&WebhookEventType::EntityCreated));
        assert!(webhook.matches_event(&WebhookEventType::UserDeleted));
        assert!(webhook.matches_event(&WebhookEventType::AttachmentUploaded));
    }

    #[test]
    fn test_generate_signature() {
        let secret = "test_secret";
        let payload = b"test payload";
        let signature = generate_signature(secret, payload);

        assert!(signature.starts_with("sha256="));
        assert_eq!(signature.len(), 7 + 64); // "sha256=" + 64 hex chars
    }

    #[test]
    fn test_verify_signature() {
        let secret = "test_secret";
        let payload = b"test payload";
        let signature = generate_signature(secret, payload);

        assert!(verify_signature(secret, payload, &signature));
        assert!(!verify_signature("wrong_secret", payload, &signature));
        assert!(!verify_signature(secret, b"wrong payload", &signature));
    }

    #[test]
    fn test_webhook_delivery_lifecycle() {
        let mut delivery = WebhookDelivery::new(
            Uuid::new_v4(),
            Uuid::new_v4(),
            WebhookEventType::EntityCreated,
            serde_json::json!({"test": true}),
        );

        assert_eq!(delivery.status, DeliveryStatus::Pending);
        assert_eq!(delivery.attempt_count, 0);

        delivery.schedule_retry(Utc::now());
        assert_eq!(delivery.status, DeliveryStatus::Retrying);
        assert_eq!(delivery.attempt_count, 1);

        delivery.mark_success(200, Some("OK".to_string()), 150);
        assert_eq!(delivery.status, DeliveryStatus::Success);
        assert_eq!(delivery.attempt_count, 2);
    }
}
