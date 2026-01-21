use std::sync::Arc;

use axum::{
    extract::{Path, Query, State},
    Json,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::domain::{
    DeliveryStatus, Tenant, Webhook, WebhookDelivery, WebhookEventType, WebhookPayload,
};
use crate::error::{AppError, AppResult};
use crate::storage::QueryParams;
use crate::AppState;

/// Request to create a new webhook
#[derive(Debug, Deserialize)]
pub struct CreateWebhookRequest {
    pub external_id: Option<String>,
    pub name: String,
    pub description: Option<String>,
    pub url: String,
    pub events: Vec<String>,
    pub headers: Option<serde_json::Value>,
    pub timeout_secs: Option<u32>,
    pub max_retries: Option<u32>,
    pub is_active: Option<bool>,
}

/// Response for webhook
#[derive(Debug, Serialize)]
pub struct WebhookResponse {
    pub id: Uuid,
    pub external_id: String,
    pub name: String,
    pub description: Option<String>,
    pub url: String,
    pub events: Vec<String>,
    pub secret: String,
    pub is_active: bool,
    pub headers: Option<serde_json::Value>,
    pub timeout_secs: u32,
    pub max_retries: u32,
    pub created_at: String,
    pub updated_at: String,
}

impl From<Webhook> for WebhookResponse {
    fn from(w: Webhook) -> Self {
        Self {
            id: w.id,
            external_id: w.external_id,
            name: w.name,
            description: w.description,
            url: w.url,
            events: w.events.iter().map(|e| e.to_string()).collect(),
            secret: w.secret,
            is_active: w.is_active,
            headers: w.headers,
            timeout_secs: w.timeout_secs,
            max_retries: w.max_retries,
            created_at: w.created_at.to_rfc3339(),
            updated_at: w.updated_at.to_rfc3339(),
        }
    }
}

/// Request to update a webhook
#[derive(Debug, Deserialize)]
pub struct UpdateWebhookRequest {
    pub external_id: Option<String>,
    pub name: Option<String>,
    pub description: Option<String>,
    pub url: Option<String>,
    pub events: Option<Vec<String>>,
    pub headers: Option<serde_json::Value>,
    pub timeout_secs: Option<u32>,
    pub max_retries: Option<u32>,
    pub is_active: Option<bool>,
}

/// Request to test a webhook
#[derive(Debug, Deserialize)]
pub struct TestWebhookRequest {
    pub event_type: Option<String>,
    pub payload: Option<serde_json::Value>,
}

/// Response for webhook test
#[derive(Debug, Serialize)]
pub struct TestWebhookResponse {
    pub success: bool,
    pub status_code: Option<u16>,
    pub response_body: Option<String>,
    pub error: Option<String>,
    pub duration_ms: u64,
}

/// Query params for listing webhook deliveries
#[derive(Debug, Default, Deserialize)]
pub struct DeliveryQueryParams {
    pub webhook_id: Option<Uuid>,
    pub event_type: Option<String>,
    pub status: Option<String>,
    pub from_date: Option<DateTime<Utc>>,
    pub to_date: Option<DateTime<Utc>>,
    pub limit: Option<usize>,
    pub offset: Option<usize>,
}

/// Response for webhook delivery
#[derive(Debug, Serialize)]
pub struct WebhookDeliveryResponse {
    pub id: Uuid,
    pub webhook_id: Uuid,
    pub event_type: String,
    pub status: String,
    pub attempt_count: u32,
    pub last_attempt_at: Option<String>,
    pub next_retry_at: Option<String>,
    pub response_status: Option<u16>,
    pub response_body: Option<String>,
    pub error_message: Option<String>,
    pub duration_ms: Option<u64>,
    pub created_at: String,
}

impl From<WebhookDelivery> for WebhookDeliveryResponse {
    fn from(d: WebhookDelivery) -> Self {
        Self {
            id: d.id,
            webhook_id: d.webhook_id,
            event_type: d.event_type.to_string(),
            status: format!("{:?}", d.status).to_lowercase(),
            attempt_count: d.attempt_count,
            last_attempt_at: d.last_attempt_at.map(|dt| dt.to_rfc3339()),
            next_retry_at: d.next_retry_at.map(|dt| dt.to_rfc3339()),
            response_status: d.response_status,
            response_body: d.response_body,
            error_message: d.error_message,
            duration_ms: d.duration_ms,
            created_at: d.created_at.to_rfc3339(),
        }
    }
}

/// Create a new webhook
pub async fn create_webhook(
    State(state): State<Arc<AppState>>,
    Path(tenant_external_id): Path<String>,
    Json(req): Json<CreateWebhookRequest>,
) -> AppResult<Json<WebhookResponse>> {
    let storage = state.storage.default_storage()?;

    // Get tenant
    let tenant = find_tenant(&state, &tenant_external_id).await?;

    // Parse events
    let events = parse_events(&req.events)?;

    // Create webhook
    let mut webhook = Webhook::new(tenant.id, req.name, req.url, events);

    if let Some(external_id) = req.external_id {
        webhook.external_id = external_id;
    }

    if let Some(description) = req.description {
        webhook.description = Some(description);
    }

    if let Some(headers) = req.headers {
        webhook.headers = Some(headers);
    }

    if let Some(timeout) = req.timeout_secs {
        webhook.timeout_secs = timeout;
    }

    if let Some(retries) = req.max_retries {
        webhook.max_retries = retries;
    }

    if let Some(is_active) = req.is_active {
        webhook.is_active = is_active;
    }

    // Store
    let value = serde_json::to_value(&webhook)
        .map_err(|e| AppError::Internal(format!("Failed to serialize webhook: {}", e)))?;

    storage
        .create(Webhook::collection_name(), webhook.id, value)
        .await?;

    Ok(Json(webhook.into()))
}

/// List all webhooks for a tenant
pub async fn list_webhooks(
    State(state): State<Arc<AppState>>,
    Path(tenant_external_id): Path<String>,
) -> AppResult<Json<Vec<WebhookResponse>>> {
    let storage = state.storage.default_storage()?;

    let tenant = find_tenant(&state, &tenant_external_id).await?;

    let webhook_values = storage
        .list(Webhook::collection_name(), &QueryParams::default())
        .await?;

    let webhooks: Vec<WebhookResponse> = webhook_values
        .into_iter()
        .filter_map(|v| serde_json::from_value::<Webhook>(v).ok())
        .filter(|w| w.tenant_id == tenant.id)
        .map(|w| w.into())
        .collect();

    Ok(Json(webhooks))
}

/// Get a specific webhook
pub async fn get_webhook(
    State(state): State<Arc<AppState>>,
    Path((tenant_external_id, webhook_id)): Path<(String, Uuid)>,
) -> AppResult<Json<WebhookResponse>> {
    let storage = state.storage.default_storage()?;

    let tenant = find_tenant(&state, &tenant_external_id).await?;

    let webhook_value = storage
        .read(Webhook::collection_name(), webhook_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Webhook not found".into()))?;

    let webhook: Webhook = serde_json::from_value(webhook_value)
        .map_err(|e| AppError::Internal(format!("Failed to parse webhook: {}", e)))?;

    if webhook.tenant_id != tenant.id {
        return Err(AppError::NotFound("Webhook not found".into()));
    }

    Ok(Json(webhook.into()))
}

/// Update a webhook
pub async fn update_webhook(
    State(state): State<Arc<AppState>>,
    Path((tenant_external_id, webhook_id)): Path<(String, Uuid)>,
    Json(req): Json<UpdateWebhookRequest>,
) -> AppResult<Json<WebhookResponse>> {
    let storage = state.storage.default_storage()?;

    let tenant = find_tenant(&state, &tenant_external_id).await?;

    let webhook_value = storage
        .read(Webhook::collection_name(), webhook_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Webhook not found".into()))?;

    let mut webhook: Webhook = serde_json::from_value(webhook_value)
        .map_err(|e| AppError::Internal(format!("Failed to parse webhook: {}", e)))?;

    if webhook.tenant_id != tenant.id {
        return Err(AppError::NotFound("Webhook not found".into()));
    }

    // Update fields
    if let Some(external_id) = req.external_id {
        webhook.external_id = external_id;
    }

    if let Some(name) = req.name {
        webhook.name = name;
    }

    if let Some(description) = req.description {
        webhook.description = Some(description);
    }

    if let Some(url) = req.url {
        webhook.url = url;
    }

    if let Some(events) = req.events {
        webhook.events = parse_events(&events)?;
    }

    if let Some(headers) = req.headers {
        webhook.headers = Some(headers);
    }

    if let Some(timeout) = req.timeout_secs {
        webhook.timeout_secs = timeout;
    }

    if let Some(retries) = req.max_retries {
        webhook.max_retries = retries;
    }

    if let Some(is_active) = req.is_active {
        webhook.is_active = is_active;
    }

    webhook.updated_at = Utc::now();

    // Save
    let value = serde_json::to_value(&webhook)
        .map_err(|e| AppError::Internal(format!("Failed to serialize webhook: {}", e)))?;

    storage
        .update(Webhook::collection_name(), webhook.id, value)
        .await?;

    Ok(Json(webhook.into()))
}

/// Delete a webhook
pub async fn delete_webhook(
    State(state): State<Arc<AppState>>,
    Path((tenant_external_id, webhook_id)): Path<(String, Uuid)>,
) -> AppResult<Json<serde_json::Value>> {
    let storage = state.storage.default_storage()?;

    let tenant = find_tenant(&state, &tenant_external_id).await?;

    let webhook_value = storage
        .read(Webhook::collection_name(), webhook_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Webhook not found".into()))?;

    let webhook: Webhook = serde_json::from_value(webhook_value)
        .map_err(|e| AppError::Internal(format!("Failed to parse webhook: {}", e)))?;

    if webhook.tenant_id != tenant.id {
        return Err(AppError::NotFound("Webhook not found".into()));
    }

    storage
        .delete(Webhook::collection_name(), webhook_id)
        .await?;

    Ok(Json(serde_json::json!({ "deleted": true })))
}

/// Test a webhook by sending a test payload
pub async fn test_webhook(
    State(state): State<Arc<AppState>>,
    Path((tenant_external_id, webhook_id)): Path<(String, Uuid)>,
    Json(req): Json<TestWebhookRequest>,
) -> AppResult<Json<TestWebhookResponse>> {
    let storage = state.storage.default_storage()?;

    let tenant = find_tenant(&state, &tenant_external_id).await?;

    let webhook_value = storage
        .read(Webhook::collection_name(), webhook_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Webhook not found".into()))?;

    let webhook: Webhook = serde_json::from_value(webhook_value)
        .map_err(|e| AppError::Internal(format!("Failed to parse webhook: {}", e)))?;

    if webhook.tenant_id != tenant.id {
        return Err(AppError::NotFound("Webhook not found".into()));
    }

    // Create test payload
    let event_type = req
        .event_type
        .and_then(|e| parse_event_type(&e))
        .unwrap_or(WebhookEventType::All);

    let test_data = req.payload.unwrap_or_else(|| {
        serde_json::json!({
            "test": true,
            "message": "This is a test webhook delivery"
        })
    });

    let payload = WebhookPayload::new(
        &event_type,
        tenant.id,
        "test",
        Uuid::new_v4(),
        test_data,
    );

    // Send the webhook
    let result = send_webhook(&webhook, &payload).await;

    Ok(Json(result))
}

/// Regenerate webhook secret
pub async fn regenerate_secret(
    State(state): State<Arc<AppState>>,
    Path((tenant_external_id, webhook_id)): Path<(String, Uuid)>,
) -> AppResult<Json<WebhookResponse>> {
    let storage = state.storage.default_storage()?;

    let tenant = find_tenant(&state, &tenant_external_id).await?;

    let webhook_value = storage
        .read(Webhook::collection_name(), webhook_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Webhook not found".into()))?;

    let mut webhook: Webhook = serde_json::from_value(webhook_value)
        .map_err(|e| AppError::Internal(format!("Failed to parse webhook: {}", e)))?;

    if webhook.tenant_id != tenant.id {
        return Err(AppError::NotFound("Webhook not found".into()));
    }

    // Generate new secret
    webhook.secret = generate_webhook_secret();
    webhook.updated_at = Utc::now();

    let value = serde_json::to_value(&webhook)
        .map_err(|e| AppError::Internal(format!("Failed to serialize webhook: {}", e)))?;

    storage
        .update(Webhook::collection_name(), webhook.id, value)
        .await?;

    Ok(Json(webhook.into()))
}

/// List webhook deliveries
pub async fn list_deliveries(
    State(state): State<Arc<AppState>>,
    Path(tenant_external_id): Path<String>,
    Query(params): Query<DeliveryQueryParams>,
) -> AppResult<Json<Vec<WebhookDeliveryResponse>>> {
    let storage = state.storage.default_storage()?;

    let tenant = find_tenant(&state, &tenant_external_id).await?;

    let delivery_values = storage
        .list(WebhookDelivery::collection_name(), &QueryParams::default())
        .await?;

    let mut deliveries: Vec<WebhookDelivery> = delivery_values
        .into_iter()
        .filter_map(|v| serde_json::from_value::<WebhookDelivery>(v).ok())
        .filter(|d| d.tenant_id == tenant.id)
        .collect();

    // Apply filters
    if let Some(webhook_id) = params.webhook_id {
        deliveries.retain(|d| d.webhook_id == webhook_id);
    }

    if let Some(event_type) = params.event_type.and_then(|e| parse_event_type(&e)) {
        deliveries.retain(|d| d.event_type == event_type);
    }

    if let Some(status) = params.status.and_then(|s| parse_delivery_status(&s)) {
        deliveries.retain(|d| d.status == status);
    }

    if let Some(from_date) = params.from_date {
        deliveries.retain(|d| d.created_at >= from_date);
    }

    if let Some(to_date) = params.to_date {
        deliveries.retain(|d| d.created_at <= to_date);
    }

    // Sort by created_at desc
    deliveries.sort_by(|a, b| b.created_at.cmp(&a.created_at));

    // Apply pagination
    let offset = params.offset.unwrap_or(0);
    let limit = params.limit.unwrap_or(50);

    let deliveries: Vec<WebhookDeliveryResponse> = deliveries
        .into_iter()
        .skip(offset)
        .take(limit)
        .map(|d| d.into())
        .collect();

    Ok(Json(deliveries))
}

/// Get a specific delivery
pub async fn get_delivery(
    State(state): State<Arc<AppState>>,
    Path((tenant_external_id, delivery_id)): Path<(String, Uuid)>,
) -> AppResult<Json<WebhookDeliveryResponse>> {
    let storage = state.storage.default_storage()?;

    let tenant = find_tenant(&state, &tenant_external_id).await?;

    let delivery_value = storage
        .read(WebhookDelivery::collection_name(), delivery_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Delivery not found".into()))?;

    let delivery: WebhookDelivery = serde_json::from_value(delivery_value)
        .map_err(|e| AppError::Internal(format!("Failed to parse delivery: {}", e)))?;

    if delivery.tenant_id != tenant.id {
        return Err(AppError::NotFound("Delivery not found".into()));
    }

    Ok(Json(delivery.into()))
}

/// Retry a failed delivery
pub async fn retry_delivery(
    State(state): State<Arc<AppState>>,
    Path((tenant_external_id, delivery_id)): Path<(String, Uuid)>,
) -> AppResult<Json<WebhookDeliveryResponse>> {
    let storage = state.storage.default_storage()?;

    let tenant = find_tenant(&state, &tenant_external_id).await?;

    let delivery_value = storage
        .read(WebhookDelivery::collection_name(), delivery_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Delivery not found".into()))?;

    let mut delivery: WebhookDelivery = serde_json::from_value(delivery_value)
        .map_err(|e| AppError::Internal(format!("Failed to parse delivery: {}", e)))?;

    if delivery.tenant_id != tenant.id {
        return Err(AppError::NotFound("Delivery not found".into()));
    }

    // Get the webhook
    let webhook_value = storage
        .read(Webhook::collection_name(), delivery.webhook_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Webhook not found".into()))?;

    let webhook: Webhook = serde_json::from_value(webhook_value)
        .map_err(|e| AppError::Internal(format!("Failed to parse webhook: {}", e)))?;

    // Create payload from stored data
    let payload = WebhookPayload {
        id: delivery.id,
        event: delivery.event_type.to_string(),
        tenant_id: delivery.tenant_id,
        resource_type: "retry".to_string(),
        resource_id: Uuid::nil(),
        data: delivery.payload.clone(),
        timestamp: Utc::now(),
    };

    // Send
    let result = send_webhook(&webhook, &payload).await;

    // Update delivery status
    if result.success {
        delivery.mark_success(
            result.status_code.unwrap_or(200),
            result.response_body.clone(),
            result.duration_ms,
        );
    } else {
        delivery.mark_failed(
            result.error.clone().unwrap_or_default(),
            result.status_code,
        );
    }

    let value = serde_json::to_value(&delivery)
        .map_err(|e| AppError::Internal(format!("Failed to serialize delivery: {}", e)))?;

    storage
        .update(WebhookDelivery::collection_name(), delivery.id, value)
        .await?;

    Ok(Json(delivery.into()))
}

// Helper functions

async fn find_tenant(state: &Arc<AppState>, external_id: &str) -> AppResult<Tenant> {
    let storage = state.storage.default_storage()?;

    let tenant_values = storage
        .list(Tenant::collection_name(), &QueryParams::default())
        .await?;

    tenant_values
        .into_iter()
        .filter_map(|v| serde_json::from_value::<Tenant>(v).ok())
        .find(|t| t.external_id == external_id)
        .ok_or_else(|| AppError::NotFound("Tenant not found".into()))
}

fn parse_events(events: &[String]) -> AppResult<Vec<WebhookEventType>> {
    let mut parsed = Vec::new();

    for event in events {
        if let Some(e) = parse_event_type(event) {
            parsed.push(e);
        } else {
            return Err(AppError::Validation(format!("Invalid event type: {}", event)));
        }
    }

    if parsed.is_empty() {
        return Err(AppError::Validation("At least one event type is required".into()));
    }

    Ok(parsed)
}

fn parse_event_type(s: &str) -> Option<WebhookEventType> {
    match s {
        "entity.created" => Some(WebhookEventType::EntityCreated),
        "entity.updated" => Some(WebhookEventType::EntityUpdated),
        "entity.deleted" => Some(WebhookEventType::EntityDeleted),
        "entity.published" => Some(WebhookEventType::EntityPublished),
        "entity.unpublished" => Some(WebhookEventType::EntityUnpublished),
        "entity.promoted" => Some(WebhookEventType::EntityPromoted),
        "entity.demoted" => Some(WebhookEventType::EntityDemoted),
        "category.created" => Some(WebhookEventType::CategoryCreated),
        "category.updated" => Some(WebhookEventType::CategoryUpdated),
        "category.deleted" => Some(WebhookEventType::CategoryDeleted),
        "entity_type.created" => Some(WebhookEventType::EntityTypeCreated),
        "entity_type.updated" => Some(WebhookEventType::EntityTypeUpdated),
        "entity_type.deleted" => Some(WebhookEventType::EntityTypeDeleted),
        "tag.created" => Some(WebhookEventType::TagCreated),
        "tag.updated" => Some(WebhookEventType::TagUpdated),
        "tag.deleted" => Some(WebhookEventType::TagDeleted),
        "user.created" => Some(WebhookEventType::UserCreated),
        "user.updated" => Some(WebhookEventType::UserUpdated),
        "user.deleted" => Some(WebhookEventType::UserDeleted),
        "user.login" => Some(WebhookEventType::UserLogin),
        "user.logout" => Some(WebhookEventType::UserLogout),
        "attachment.uploaded" => Some(WebhookEventType::AttachmentUploaded),
        "attachment.deleted" => Some(WebhookEventType::AttachmentDeleted),
        "workflow.transition" => Some(WebhookEventType::WorkflowTransition),
        "*" | "all" => Some(WebhookEventType::All),
        _ => None,
    }
}

fn parse_delivery_status(s: &str) -> Option<DeliveryStatus> {
    match s.to_lowercase().as_str() {
        "pending" => Some(DeliveryStatus::Pending),
        "success" => Some(DeliveryStatus::Success),
        "failed" => Some(DeliveryStatus::Failed),
        "retrying" => Some(DeliveryStatus::Retrying),
        _ => None,
    }
}

fn generate_webhook_secret() -> String {
    use rand::Rng;
    let mut rng = rand::rng();
    let bytes: [u8; 32] = rng.random();
    hex::encode(bytes)
}

async fn send_webhook(webhook: &Webhook, payload: &WebhookPayload) -> TestWebhookResponse {
    let client = reqwest::Client::new();
    let start = std::time::Instant::now();

    let payload_json = match serde_json::to_vec(payload) {
        Ok(p) => p,
        Err(e) => {
            return TestWebhookResponse {
                success: false,
                status_code: None,
                response_body: None,
                error: Some(format!("Failed to serialize payload: {}", e)),
                duration_ms: start.elapsed().as_millis() as u64,
            };
        }
    };

    // Generate signature
    let signature = crate::domain::generate_signature(&webhook.secret, &payload_json);

    let mut req = client
        .post(&webhook.url)
        .header("Content-Type", "application/json")
        .header("X-Webhook-Signature", signature)
        .header("X-Webhook-Id", webhook.id.to_string())
        .header("X-Webhook-Event", payload.event.clone())
        .timeout(std::time::Duration::from_secs(webhook.timeout_secs as u64))
        .body(payload_json);

    // Add custom headers
    if let Some(headers) = &webhook.headers {
        if let Some(headers_obj) = headers.as_object() {
            for (key, value) in headers_obj {
                if let Some(v) = value.as_str() {
                    req = req.header(key.as_str(), v);
                }
            }
        }
    }

    match req.send().await {
        Ok(response) => {
            let status = response.status().as_u16();
            let body = response.text().await.ok();
            let success = status >= 200 && status < 300;

            TestWebhookResponse {
                success,
                status_code: Some(status),
                response_body: body,
                error: if success { None } else { Some(format!("HTTP {}", status)) },
                duration_ms: start.elapsed().as_millis() as u64,
            }
        }
        Err(e) => TestWebhookResponse {
            success: false,
            status_code: None,
            response_body: None,
            error: Some(e.to_string()),
            duration_ms: start.elapsed().as_millis() as u64,
        },
    }
}
