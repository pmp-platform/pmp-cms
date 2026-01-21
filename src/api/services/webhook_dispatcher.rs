use std::sync::Arc;

use chrono::{Duration, Utc};
use serde_json::Value;
use tokio::sync::mpsc;
use tracing::{error, info, warn};
use uuid::Uuid;

use crate::domain::{
    generate_signature, DeliveryStatus, Webhook, WebhookDelivery, WebhookEventType, WebhookPayload,
};
use crate::storage::{QueryParams, Storage};

/// Event to be dispatched to webhooks
#[derive(Debug, Clone)]
pub struct WebhookEvent {
    pub tenant_id: Uuid,
    pub event_type: WebhookEventType,
    pub resource_type: String,
    pub resource_id: Uuid,
    pub data: Value,
}

impl WebhookEvent {
    pub fn new(
        tenant_id: Uuid,
        event_type: WebhookEventType,
        resource_type: &str,
        resource_id: Uuid,
        data: Value,
    ) -> Self {
        Self {
            tenant_id,
            event_type,
            resource_type: resource_type.to_string(),
            resource_id,
            data,
        }
    }
}

/// Webhook dispatcher service
pub struct WebhookDispatcher {
    storage: Arc<dyn Storage>,
    sender: mpsc::Sender<WebhookEvent>,
}

impl WebhookDispatcher {
    /// Create a new webhook dispatcher with a background worker
    pub fn new(storage: Arc<dyn Storage>) -> Self {
        let (sender, receiver) = mpsc::channel::<WebhookEvent>(1000);

        let storage_clone = storage.clone();
        tokio::spawn(async move {
            dispatch_worker(storage_clone, receiver).await;
        });

        Self { storage, sender }
    }

    /// Dispatch an event to all matching webhooks
    pub async fn dispatch(&self, event: WebhookEvent) -> Result<(), String> {
        self.sender
            .send(event)
            .await
            .map_err(|e| format!("Failed to queue event: {}", e))
    }

    /// Dispatch event synchronously (blocks until all webhooks are called)
    pub async fn dispatch_sync(&self, event: WebhookEvent) -> Vec<WebhookDelivery> {
        let webhooks = match find_matching_webhooks(&self.storage, &event).await {
            Ok(w) => w,
            Err(e) => {
                error!("Failed to find webhooks: {}", e);
                return vec![];
            }
        };

        let mut deliveries = Vec::new();

        for webhook in webhooks {
            let delivery = dispatch_to_webhook(&self.storage, &webhook, &event).await;
            deliveries.push(delivery);
        }

        deliveries
    }
}

async fn dispatch_worker(storage: Arc<dyn Storage>, mut receiver: mpsc::Receiver<WebhookEvent>) {
    info!("Webhook dispatcher worker started");

    while let Some(event) = receiver.recv().await {
        let webhooks = match find_matching_webhooks(&storage, &event).await {
            Ok(w) => w,
            Err(e) => {
                error!("Failed to find webhooks for event: {}", e);
                continue;
            }
        };

        for webhook in webhooks {
            let storage_clone = storage.clone();
            let event_clone = event.clone();

            tokio::spawn(async move {
                dispatch_to_webhook(&storage_clone, &webhook, &event_clone).await;
            });
        }
    }

    info!("Webhook dispatcher worker stopped");
}

async fn find_matching_webhooks(
    storage: &Arc<dyn Storage>,
    event: &WebhookEvent,
) -> Result<Vec<Webhook>, String> {
    let webhook_values = storage
        .list(Webhook::collection_name(), &QueryParams::default())
        .await
        .map_err(|e| format!("Failed to list webhooks: {}", e))?;

    let webhooks: Vec<Webhook> = webhook_values
        .into_iter()
        .filter_map(|v| serde_json::from_value::<Webhook>(v).ok())
        .filter(|w| w.tenant_id == event.tenant_id)
        .filter(|w| w.is_active)
        .filter(|w| w.matches_event(&event.event_type))
        .collect();

    Ok(webhooks)
}

async fn dispatch_to_webhook(
    storage: &Arc<dyn Storage>,
    webhook: &Webhook,
    event: &WebhookEvent,
) -> WebhookDelivery {
    let payload = WebhookPayload::new(
        &event.event_type,
        event.tenant_id,
        &event.resource_type,
        event.resource_id,
        event.data.clone(),
    );

    let mut delivery = WebhookDelivery::new(
        webhook.id,
        event.tenant_id,
        event.event_type.clone(),
        serde_json::to_value(&payload).unwrap_or_default(),
    );

    // Attempt delivery with retries
    let max_attempts = webhook.max_retries + 1;

    for attempt in 1..=max_attempts {
        let result = send_webhook_request(webhook, &payload).await;

        match result {
            Ok((status, body, duration_ms)) => {
                if status >= 200 && status < 300 {
                    delivery.mark_success(status, body, duration_ms);
                    info!(
                        "Webhook delivered successfully: {} to {} ({}ms)",
                        webhook.id, webhook.url, duration_ms
                    );
                    break;
                } else {
                    handle_failed_attempt(
                        &mut delivery,
                        attempt,
                        max_attempts,
                        format!("HTTP {}", status),
                        Some(status),
                    );
                }
            }
            Err(e) => {
                handle_failed_attempt(&mut delivery, attempt, max_attempts, e, None);
            }
        }

        // Wait before retry using exponential backoff
        if attempt < max_attempts {
            let backoff_secs = calculate_backoff(attempt);
            delivery.schedule_retry(Utc::now() + Duration::seconds(backoff_secs));
            tokio::time::sleep(tokio::time::Duration::from_secs(backoff_secs as u64)).await;
        }
    }

    // Store the delivery record
    if let Ok(value) = serde_json::to_value(&delivery) {
        if let Err(e) = storage
            .create(WebhookDelivery::collection_name(), delivery.id, value)
            .await
        {
            error!("Failed to store webhook delivery: {}", e);
        }
    }

    delivery
}

fn handle_failed_attempt(
    delivery: &mut WebhookDelivery,
    attempt: u32,
    max_attempts: u32,
    error: String,
    status: Option<u16>,
) {
    if attempt >= max_attempts {
        delivery.mark_failed(error.clone(), status);
        warn!(
            "Webhook delivery failed after {} attempts: {}",
            attempt, error
        );
    } else {
        delivery.attempt_count += 1;
        delivery.last_attempt_at = Some(Utc::now());
        delivery.error_message = Some(error.clone());
        delivery.response_status = status;
        warn!(
            "Webhook delivery attempt {} failed: {}, will retry",
            attempt, error
        );
    }
}

fn calculate_backoff(attempt: u32) -> i64 {
    // Exponential backoff: 2^attempt seconds, max 5 minutes
    let base_secs = 2_i64.pow(attempt);
    base_secs.min(300)
}

async fn send_webhook_request(
    webhook: &Webhook,
    payload: &WebhookPayload,
) -> Result<(u16, Option<String>, u64), String> {
    let client = reqwest::Client::new();
    let start = std::time::Instant::now();

    let payload_json =
        serde_json::to_vec(payload).map_err(|e| format!("Failed to serialize payload: {}", e))?;

    let signature = generate_signature(&webhook.secret, &payload_json);

    let mut req = client
        .post(&webhook.url)
        .header("Content-Type", "application/json")
        .header("X-Webhook-Signature", signature)
        .header("X-Webhook-Id", webhook.id.to_string())
        .header("X-Webhook-Event", payload.event.clone())
        .timeout(std::time::Duration::from_secs(webhook.timeout_secs as u64))
        .body(payload_json);

    if let Some(headers) = &webhook.headers {
        if let Some(headers_obj) = headers.as_object() {
            for (key, value) in headers_obj {
                if let Some(v) = value.as_str() {
                    req = req.header(key.as_str(), v);
                }
            }
        }
    }

    let response = req.send().await.map_err(|e| e.to_string())?;
    let status = response.status().as_u16();
    let body = response.text().await.ok();
    let duration_ms = start.elapsed().as_millis() as u64;

    Ok((status, body, duration_ms))
}

/// Process pending retries from the database
pub async fn process_pending_retries(storage: Arc<dyn Storage>) -> Result<usize, String> {
    let delivery_values = storage
        .list(WebhookDelivery::collection_name(), &QueryParams::default())
        .await
        .map_err(|e| format!("Failed to list deliveries: {}", e))?;

    let now = Utc::now();
    let mut processed = 0;

    for value in delivery_values {
        let delivery: WebhookDelivery = match serde_json::from_value(value) {
            Ok(d) => d,
            Err(_) => continue,
        };

        // Check if this delivery needs retry
        if delivery.status != DeliveryStatus::Retrying {
            continue;
        }

        if let Some(next_retry) = delivery.next_retry_at {
            if next_retry > now {
                continue;
            }
        }

        // Get the webhook
        let webhook_value = match storage.read(Webhook::collection_name(), delivery.webhook_id).await {
            Ok(Some(v)) => v,
            _ => continue,
        };

        let webhook: Webhook = match serde_json::from_value(webhook_value) {
            Ok(w) => w,
            Err(_) => continue,
        };

        if !webhook.is_active {
            continue;
        }

        // Reconstruct the event and retry
        let event = WebhookEvent {
            tenant_id: delivery.tenant_id,
            event_type: delivery.event_type.clone(),
            resource_type: "retry".to_string(),
            resource_id: Uuid::nil(),
            data: delivery.payload.clone(),
        };

        dispatch_to_webhook(&storage, &webhook, &event).await;
        processed += 1;
    }

    Ok(processed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calculate_backoff() {
        assert_eq!(calculate_backoff(1), 2);
        assert_eq!(calculate_backoff(2), 4);
        assert_eq!(calculate_backoff(3), 8);
        assert_eq!(calculate_backoff(4), 16);
        assert_eq!(calculate_backoff(10), 300); // Capped at 5 minutes
    }

    #[test]
    fn test_webhook_event_new() {
        let event = WebhookEvent::new(
            Uuid::new_v4(),
            WebhookEventType::EntityCreated,
            "entity",
            Uuid::new_v4(),
            serde_json::json!({"name": "test"}),
        );

        assert_eq!(event.resource_type, "entity");
        assert_eq!(event.event_type, WebhookEventType::EntityCreated);
    }
}
