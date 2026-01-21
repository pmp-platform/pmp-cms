use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use chrono::{DateTime, Utc};
use tokio::sync::{mpsc, Mutex};
use tokio::time::Instant;
use tracing::{error, info, warn};
use uuid::Uuid;

use crate::domain::{View, ViewField, ViewOutput, ViewTrigger, ViewTriggerType};
use crate::storage::{QueryParams, Storage};

use super::view_generator::ViewGenerator;

/// Event information for view regeneration
#[derive(Debug, Clone)]
pub struct ViewEvent {
    pub tenant_id: Uuid,
    pub event_type: String,
    pub entity_type_id: Option<Uuid>,
    pub category_id: Option<Uuid>,
    pub timestamp: DateTime<Utc>,
}

impl ViewEvent {
    pub fn new(tenant_id: Uuid, event_type: &str) -> Self {
        Self {
            tenant_id,
            event_type: event_type.to_string(),
            entity_type_id: None,
            category_id: None,
            timestamp: Utc::now(),
        }
    }

    pub fn with_entity_type(mut self, entity_type_id: Uuid) -> Self {
        self.entity_type_id = Some(entity_type_id);
        self
    }

    pub fn with_category(mut self, category_id: Uuid) -> Self {
        self.category_id = Some(category_id);
        self
    }
}

/// Debounce state for a view
struct DebounceState {
    last_event: Instant,
    pending: bool,
}

/// View event handler - subscribes to events and regenerates views
pub struct ViewEventHandler {
    #[allow(dead_code)]
    storage: Arc<dyn Storage>,
    sender: mpsc::Sender<ViewEvent>,
    #[allow(dead_code)]
    debounce_states: Arc<Mutex<HashMap<Uuid, DebounceState>>>,
}

impl ViewEventHandler {
    /// Create a new view event handler with a background worker
    pub fn new(storage: Arc<dyn Storage>) -> Self {
        let (sender, receiver) = mpsc::channel::<ViewEvent>(1000);
        let debounce_states = Arc::new(Mutex::new(HashMap::new()));

        let storage_clone = storage.clone();
        let debounce_states_clone = debounce_states.clone();

        tokio::spawn(async move {
            event_worker(storage_clone, receiver, debounce_states_clone).await;
        });

        Self {
            storage,
            sender,
            debounce_states,
        }
    }

    /// Handle an event - finds matching view triggers and schedules regeneration
    pub async fn handle_event(&self, event: ViewEvent) -> Result<(), String> {
        self.sender
            .send(event)
            .await
            .map_err(|e| format!("Failed to queue event: {}", e))
    }
}

async fn event_worker(
    storage: Arc<dyn Storage>,
    mut receiver: mpsc::Receiver<ViewEvent>,
    debounce_states: Arc<Mutex<HashMap<Uuid, DebounceState>>>,
) {
    info!("View event handler worker started");

    while let Some(event) = receiver.recv().await {
        if let Err(e) = process_event(&storage, &event, &debounce_states).await {
            error!("Failed to process view event: {}", e);
        }
    }

    info!("View event handler worker stopped");
}

async fn process_event(
    storage: &Arc<dyn Storage>,
    event: &ViewEvent,
    debounce_states: &Arc<Mutex<HashMap<Uuid, DebounceState>>>,
) -> Result<(), String> {
    // Find all matching triggers
    let triggers = find_matching_triggers(storage, event).await?;

    if triggers.is_empty() {
        return Ok(());
    }

    info!(
        "Found {} view triggers matching event '{}'",
        triggers.len(),
        event.event_type
    );

    for trigger in triggers {
        // Get debounce time for this trigger
        let debounce_secs = trigger
            .event_config
            .as_ref()
            .map(|c| c.debounce_secs)
            .unwrap_or(5);

        // Check if we need to debounce
        let should_regenerate = {
            let mut states = debounce_states.lock().await;
            let state = states.entry(trigger.view_id).or_insert(DebounceState {
                last_event: Instant::now() - Duration::from_secs(debounce_secs as u64 + 1),
                pending: false,
            });

            let elapsed = state.last_event.elapsed();

            if elapsed >= Duration::from_secs(debounce_secs as u64) {
                state.last_event = Instant::now();
                state.pending = false;
                true
            } else {
                if !state.pending {
                    state.pending = true;

                    // Schedule a delayed regeneration
                    let delay = Duration::from_secs(debounce_secs as u64) - elapsed;
                    let storage_clone = storage.clone();
                    let view_id = trigger.view_id;
                    let tenant_id = trigger.tenant_id;
                    let debounce_states_clone = debounce_states.clone();

                    tokio::spawn(async move {
                        tokio::time::sleep(delay).await;

                        // Mark as no longer pending and regenerate
                        {
                            let mut states = debounce_states_clone.lock().await;

                            if let Some(state) = states.get_mut(&view_id) {
                                state.pending = false;
                                state.last_event = Instant::now();
                            }
                        }

                        if let Err(e) =
                            regenerate_view(&storage_clone, tenant_id, view_id).await
                        {
                            error!("Failed to regenerate view {}: {}", view_id, e);
                        }
                    });
                }

                false
            }
        };

        if should_regenerate {
            if let Err(e) = regenerate_view(storage, trigger.tenant_id, trigger.view_id).await {
                error!("Failed to regenerate view {}: {}", trigger.view_id, e);
            }

            // Update last_triggered_at
            let mut trigger = trigger;
            trigger.last_triggered_at = Some(Utc::now());

            if let Ok(value) = serde_json::to_value(&trigger) {
                if let Err(e) = storage
                    .update(ViewTrigger::collection_name(), trigger.id, value)
                    .await
                {
                    warn!("Failed to update trigger last_triggered_at: {}", e);
                }
            }
        }
    }

    Ok(())
}

async fn find_matching_triggers(
    storage: &Arc<dyn Storage>,
    event: &ViewEvent,
) -> Result<Vec<ViewTrigger>, String> {
    let trigger_values = storage
        .list(ViewTrigger::collection_name(), &QueryParams::default())
        .await
        .map_err(|e| format!("Failed to list view triggers: {}", e))?;

    let triggers: Vec<ViewTrigger> = trigger_values
        .into_iter()
        .filter_map(|v| serde_json::from_value::<ViewTrigger>(v).ok())
        .filter(|t| t.tenant_id == event.tenant_id)
        .filter(|t| t.trigger_type == ViewTriggerType::Event)
        .filter(|t| t.is_active)
        .filter(|t| t.matches_event(&event.event_type, event.entity_type_id))
        .collect();

    // Only return triggers for active views
    let mut active_triggers = Vec::new();

    for trigger in triggers {
        let view: Option<View> = storage
            .read(View::collection_name(), trigger.view_id)
            .await
            .ok()
            .flatten()
            .and_then(|v| serde_json::from_value(v).ok());

        if let Some(view) = view {
            if view.is_active {
                active_triggers.push(trigger);
            }
        }
    }

    Ok(active_triggers)
}

async fn regenerate_view(
    storage: &Arc<dyn Storage>,
    tenant_id: Uuid,
    view_id: Uuid,
) -> Result<(), String> {
    // Get the view
    let view: View = storage
        .read(View::collection_name(), view_id)
        .await
        .map_err(|e| format!("Failed to read view: {}", e))?
        .ok_or_else(|| format!("View {} not found", view_id))
        .and_then(|v| {
            serde_json::from_value(v).map_err(|e| format!("Failed to deserialize view: {}", e))
        })?;

    if view.tenant_id != tenant_id {
        return Err(format!("View {} not found", view_id));
    }

    // Get view fields
    let field_values = storage
        .list(ViewField::collection_name(), &QueryParams::default())
        .await
        .map_err(|e| format!("Failed to list view fields: {}", e))?;

    let fields: Vec<ViewField> = field_values
        .into_iter()
        .filter_map(|v| serde_json::from_value::<ViewField>(v).ok())
        .filter(|f| f.view_id == view_id)
        .collect();

    // Delete existing outputs
    let output_values = storage
        .list(ViewOutput::collection_name(), &QueryParams::default())
        .await
        .map_err(|e| format!("Failed to list view outputs: {}", e))?;

    for value in output_values {
        if let Ok(output) = serde_json::from_value::<ViewOutput>(value) {
            if output.view_id == view_id {
                let _ = storage
                    .delete(ViewOutput::collection_name(), output.id)
                    .await;
            }
        }
    }

    // Generate new output
    let generator = ViewGenerator::new(storage.clone());
    let output = generator.generate(&view, &fields).await?;

    // Store the output
    let output_value =
        serde_json::to_value(&output).map_err(|e| format!("Failed to serialize output: {}", e))?;

    storage
        .create(ViewOutput::collection_name(), output.id, output_value)
        .await
        .map_err(|e| format!("Failed to store output: {}", e))?;

    info!(
        "Regenerated view {} in {}ms",
        view_id, output.generation_ms
    );

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_view_event_creation() {
        let tenant_id = Uuid::new_v4();
        let event = ViewEvent::new(tenant_id, "entity.created");

        assert_eq!(event.tenant_id, tenant_id);
        assert_eq!(event.event_type, "entity.created");
        assert!(event.entity_type_id.is_none());
    }

    #[test]
    fn test_view_event_with_entity_type() {
        let tenant_id = Uuid::new_v4();
        let entity_type_id = Uuid::new_v4();
        let event = ViewEvent::new(tenant_id, "entity.created").with_entity_type(entity_type_id);

        assert_eq!(event.entity_type_id, Some(entity_type_id));
    }
}
