use chrono::{DateTime, Utc};
use cron::Schedule;
use std::fmt;
use std::str::FromStr;
use tracing::{error, info, warn};
use uuid::Uuid;

use crate::api::services::ViewGenerator;
use crate::domain::{View, ViewField, ViewOutput, ViewTrigger, ViewTriggerType};
use crate::storage::{QueryParams, Storage, StorageExt, StorageResolver};

/// Options for the view scheduler command
pub struct ViewSchedulerOptions {
    /// Only process views for this tenant
    pub tenant_id: Option<Uuid>,
    /// Number of views to process per batch
    pub batch_size: usize,
    /// If true, don't make any changes
    pub dry_run: bool,
}

impl Default for ViewSchedulerOptions {
    fn default() -> Self {
        Self {
            tenant_id: None,
            batch_size: 100,
            dry_run: false,
        }
    }
}

/// Statistics from a view scheduler run
#[derive(Default)]
pub struct ViewSchedulerStats {
    pub triggers_checked: usize,
    pub views_regenerated: usize,
    pub triggers_updated: usize,
    pub errors: usize,
}

impl fmt::Display for ViewSchedulerStats {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "View Scheduler Statistics:")?;
        writeln!(f, "  Triggers checked: {}", self.triggers_checked)?;
        writeln!(f, "  Views regenerated: {}", self.views_regenerated)?;
        writeln!(f, "  Triggers updated: {}", self.triggers_updated)?;
        writeln!(f, "  Errors: {}", self.errors)?;
        Ok(())
    }
}

/// View scheduler that processes scheduled view regeneration
pub struct ViewScheduler<'a> {
    storage: &'a StorageResolver,
    options: ViewSchedulerOptions,
}

impl<'a> ViewScheduler<'a> {
    pub fn new(storage: &'a StorageResolver, options: ViewSchedulerOptions) -> Self {
        Self { storage, options }
    }

    /// Run the scheduler to process all pending view regenerations
    pub async fn run(&self) -> Result<ViewSchedulerStats, String> {
        let mut stats = ViewSchedulerStats::default();
        let now = Utc::now();

        info!("Starting view scheduler run at {}", now);

        if self.options.dry_run {
            info!("DRY RUN MODE - no changes will be made");
        }

        // Get all schedule triggers that need processing
        let triggers = self.get_triggers_to_process(&now).await?;
        stats.triggers_checked = triggers.len();

        info!("Found {} schedule triggers to process", triggers.len());

        for trigger in triggers {
            match self.process_trigger(&trigger, &now).await {
                Ok(regenerated) => {
                    if regenerated {
                        stats.views_regenerated += 1;
                    }

                    stats.triggers_updated += 1;
                }
                Err(e) => {
                    warn!("Error processing trigger {}: {}", trigger.id, e);
                    stats.errors += 1;
                }
            }
        }

        info!("View scheduler run completed: {}", stats);

        Ok(stats)
    }

    async fn get_triggers_to_process(&self, now: &DateTime<Utc>) -> Result<Vec<ViewTrigger>, String> {
        let storage = self.storage
            .default_storage()
            .map_err(|e| format!("Failed to get storage: {}", e))?;
        let params = QueryParams::default();

        // Get all view triggers
        let all_triggers: Vec<ViewTrigger> = storage
            .list_typed(ViewTrigger::collection_name(), &params)
            .await
            .map_err(|e| format!("Failed to list view triggers: {}", e))?;

        // Filter to only schedule triggers that need processing
        let filtered: Vec<ViewTrigger> = all_triggers
            .into_iter()
            .filter(|t| {
                // Only schedule triggers
                if t.trigger_type != ViewTriggerType::Schedule {
                    return false;
                }

                // Must be active
                if !t.is_active {
                    return false;
                }

                // Filter by tenant if specified
                if let Some(tenant_id) = self.options.tenant_id {
                    if t.tenant_id != tenant_id {
                        return false;
                    }
                }

                // Check if next_run_at has passed
                if let Some(next_run) = t.next_run_at {
                    if next_run <= *now {
                        return true;
                    }
                } else {
                    // No next_run_at set, needs to be initialized
                    return true;
                }

                false
            })
            .take(self.options.batch_size)
            .collect();

        Ok(filtered)
    }

    async fn process_trigger(
        &self,
        trigger: &ViewTrigger,
        now: &DateTime<Utc>,
    ) -> Result<bool, String> {
        let storage = self.storage
            .default_storage()
            .map_err(|e| format!("Failed to get storage: {}", e))?;

        // Get the view
        let view: Option<View> = storage
            .read_typed(View::collection_name(), trigger.view_id)
            .await
            .map_err(|e| format!("Failed to read view: {}", e))?;

        let view = match view {
            Some(v) if v.is_active => v,
            Some(_) => {
                info!("Skipping trigger {} - view is inactive", trigger.id);
                return Ok(false);
            }
            None => {
                warn!("Skipping trigger {} - view not found", trigger.id);
                return Ok(false);
            }
        };

        info!(
            "Regenerating view {} (trigger: {})",
            view.id, trigger.id
        );

        let mut regenerated = false;

        if !self.options.dry_run {
            // Regenerate the view
            match regenerate_view(&storage, &view).await {
                Ok(_) => {
                    regenerated = true;
                }
                Err(e) => {
                    error!("Failed to regenerate view {}: {}", view.id, e);
                    return Err(e);
                }
            }

            // Update the trigger with new next_run_at
            let mut updated_trigger = trigger.clone();
            updated_trigger.last_triggered_at = Some(*now);

            if let Some(ref config) = updated_trigger.schedule_config {
                updated_trigger.next_run_at = calculate_next_run(&config.cron_expression, now);
            }

            storage
                .update_typed(ViewTrigger::collection_name(), updated_trigger.id, &updated_trigger)
                .await
                .map_err(|e| format!("Failed to update trigger: {}", e))?;
        } else {
            info!(
                "  [DRY RUN] Would regenerate view {} and update trigger",
                view.id
            );
        }

        Ok(regenerated)
    }
}

async fn regenerate_view(storage: &std::sync::Arc<dyn Storage>, view: &View) -> Result<(), String> {
    let params = QueryParams::default();

    // Get view fields
    let all_fields: Vec<ViewField> = storage
        .list_typed(ViewField::collection_name(), &params)
        .await
        .map_err(|e| format!("Failed to list view fields: {}", e))?;

    let fields: Vec<ViewField> = all_fields
        .into_iter()
        .filter(|f| f.view_id == view.id)
        .collect();

    // Delete existing outputs
    let outputs: Vec<ViewOutput> = storage
        .list_typed(ViewOutput::collection_name(), &params)
        .await
        .map_err(|e| format!("Failed to list view outputs: {}", e))?;

    for output in outputs.into_iter().filter(|o| o.view_id == view.id) {
        storage
            .delete(ViewOutput::collection_name(), output.id)
            .await
            .map_err(|e| format!("Failed to delete output: {}", e))?;
    }

    // Generate new output
    let generator = ViewGenerator::new(storage.clone());
    let output = generator.generate(view, &fields).await?;

    // Store the output
    storage
        .create_typed(ViewOutput::collection_name(), output.id, &output)
        .await
        .map_err(|e| format!("Failed to store output: {}", e))?;

    info!(
        "Regenerated view {} in {}ms",
        view.id, output.generation_ms
    );

    Ok(())
}

/// Calculate the next run time from a cron expression
pub fn calculate_next_run(cron_expression: &str, after: &DateTime<Utc>) -> Option<DateTime<Utc>> {
    // Try parsing the cron expression
    let schedule = Schedule::from_str(cron_expression).ok()?;

    // Get the next occurrence after the given time
    schedule.after(after).next()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calculate_next_run_every_minute() {
        let cron = "0 * * * * *"; // Every minute
        let now = Utc::now();
        let next = calculate_next_run(cron, &now);

        assert!(next.is_some());
        let next = next.unwrap();

        // Should be within the next minute
        let diff = (next - now).num_seconds();
        assert!(diff >= 0 && diff <= 60);
    }

    #[test]
    fn test_calculate_next_run_every_5_minutes() {
        let cron = "0 */5 * * * *"; // Every 5 minutes
        let now = Utc::now();
        let next = calculate_next_run(cron, &now);

        assert!(next.is_some());
        let next = next.unwrap();

        // Should be within the next 5 minutes
        let diff = (next - now).num_seconds();
        assert!(diff >= 0 && diff <= 300);
    }

    #[test]
    fn test_calculate_next_run_invalid_cron() {
        let cron = "invalid cron expression";
        let now = Utc::now();
        let next = calculate_next_run(cron, &now);

        assert!(next.is_none());
    }

    #[test]
    fn test_view_scheduler_stats_display() {
        let stats = ViewSchedulerStats {
            triggers_checked: 10,
            views_regenerated: 5,
            triggers_updated: 5,
            errors: 1,
        };

        let display = format!("{}", stats);
        assert!(display.contains("Triggers checked: 10"));
        assert!(display.contains("Views regenerated: 5"));
    }
}
