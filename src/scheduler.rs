use chrono::Utc;
use std::fmt;
use tracing::{info, warn};
use uuid::Uuid;

use crate::domain::{EntityStatus, EntityVersion, ScheduledStatus};
use crate::storage::{QueryParams, StorageExt, StorageResolver};

/// Options for the scheduler command
pub struct SchedulerOptions {
    /// Only process entities for this tenant
    pub tenant_id: Option<Uuid>,
    /// Number of entities to process per batch
    pub batch_size: usize,
    /// If true, don't make any changes
    pub dry_run: bool,
}

impl Default for SchedulerOptions {
    fn default() -> Self {
        Self {
            tenant_id: None,
            batch_size: 100,
            dry_run: false,
        }
    }
}

/// Statistics from a scheduler run
#[derive(Default)]
pub struct SchedulerStats {
    pub entities_checked: usize,
    pub entities_published: usize,
    pub entities_unpublished: usize,
    pub errors: usize,
}

impl fmt::Display for SchedulerStats {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Scheduler Statistics:")?;
        writeln!(f, "  Entities checked: {}", self.entities_checked)?;
        writeln!(f, "  Entities published: {}", self.entities_published)?;
        writeln!(f, "  Entities unpublished: {}", self.entities_unpublished)?;
        writeln!(f, "  Errors: {}", self.errors)?;
        Ok(())
    }
}

/// Content scheduler that processes scheduled publish/unpublish operations
pub struct Scheduler<'a> {
    storage: &'a StorageResolver,
    options: SchedulerOptions,
}

impl<'a> Scheduler<'a> {
    pub fn new(storage: &'a StorageResolver, options: SchedulerOptions) -> Self {
        Self { storage, options }
    }

    /// Run the scheduler to process all pending publish/unpublish operations
    pub async fn run(&self) -> Result<SchedulerStats, String> {
        let mut stats = SchedulerStats::default();
        let now = Utc::now();

        info!("Starting scheduler run at {}", now);

        if self.options.dry_run {
            info!("DRY RUN MODE - no changes will be made");
        }

        // Get all entity versions that need processing
        let entity_versions = self.get_entity_versions_to_process().await?;
        stats.entities_checked = entity_versions.len();

        info!("Found {} entities to check", entity_versions.len());

        for entity_version in entity_versions {
            match self.process_entity_version(&entity_version, &now).await {
                Ok(action) => match action {
                    ScheduleAction::Published => stats.entities_published += 1,
                    ScheduleAction::Unpublished => stats.entities_unpublished += 1,
                    ScheduleAction::None => {}
                },
                Err(e) => {
                    warn!(
                        "Error processing entity {}: {}",
                        entity_version.entity_id, e
                    );
                    stats.errors += 1;
                }
            }
        }

        info!("Scheduler run completed: {}", stats);

        Ok(stats)
    }

    async fn get_entity_versions_to_process(&self) -> Result<Vec<EntityVersion>, String> {
        let storage = self.storage
            .default_storage()
            .map_err(|e| format!("Failed to get storage: {}", e))?;
        let now = Utc::now();
        let params = QueryParams::default();

        // Get all entity versions
        let all_versions: Vec<EntityVersion> = storage
            .list_typed("entity_versions", &params)
            .await
            .map_err(|e| format!("Failed to list entity versions: {}", e))?;

        // Filter to only those that need processing
        let filtered: Vec<EntityVersion> = all_versions
            .into_iter()
            .filter(|ev| {
                // Filter by tenant if specified
                if let Some(tenant_id) = self.options.tenant_id {
                    if ev.tenant_id != tenant_id {
                        return false;
                    }
                }

                // Check if needs auto-publish
                if let Some(publish_at) = ev.publish_at {
                    if publish_at <= now && ev.status != EntityStatus::Published {
                        return true;
                    }
                }

                // Check if needs auto-unpublish
                if let Some(unpublish_at) = ev.unpublish_at {
                    if unpublish_at <= now && ev.status == EntityStatus::Published {
                        return true;
                    }
                }

                false
            })
            .take(self.options.batch_size)
            .collect();

        Ok(filtered)
    }

    async fn process_entity_version(
        &self,
        entity_version: &EntityVersion,
        now: &chrono::DateTime<Utc>,
    ) -> Result<ScheduleAction, String> {
        let scheduled_status = entity_version.scheduled_status();

        match scheduled_status {
            ScheduledStatus::None => Ok(ScheduleAction::None),

            ScheduledStatus::Scheduled => {
                // Should publish
                if let Some(publish_at) = entity_version.publish_at {
                    if publish_at <= *now && entity_version.status != EntityStatus::Published {
                        info!(
                            "Publishing entity {} (scheduled for {})",
                            entity_version.entity_id, publish_at
                        );

                        if !self.options.dry_run {
                            self.update_entity_status(entity_version, EntityStatus::Published)
                                .await?;
                        }

                        return Ok(ScheduleAction::Published);
                    }
                }

                Ok(ScheduleAction::None)
            }

            ScheduledStatus::Published => {
                // Check if should unpublish
                if let Some(unpublish_at) = entity_version.unpublish_at {
                    if unpublish_at <= *now && entity_version.status == EntityStatus::Published {
                        info!(
                            "Unpublishing entity {} (scheduled for {})",
                            entity_version.entity_id, unpublish_at
                        );

                        if !self.options.dry_run {
                            self.update_entity_status(entity_version, EntityStatus::Archived)
                                .await?;
                        }

                        return Ok(ScheduleAction::Unpublished);
                    }
                }

                Ok(ScheduleAction::None)
            }

            ScheduledStatus::Expired => {
                // Already expired, ensure it's archived
                if entity_version.status == EntityStatus::Published {
                    info!(
                        "Archiving expired entity {}",
                        entity_version.entity_id
                    );

                    if !self.options.dry_run {
                        self.update_entity_status(entity_version, EntityStatus::Archived)
                            .await?;
                    }

                    return Ok(ScheduleAction::Unpublished);
                }

                Ok(ScheduleAction::None)
            }
        }
    }

    async fn update_entity_status(
        &self,
        entity_version: &EntityVersion,
        new_status: EntityStatus,
    ) -> Result<(), String> {
        let storage = self.storage
            .default_storage()
            .map_err(|e| format!("Failed to get storage: {}", e))?;

        let mut updated_version = entity_version.clone();
        let is_publishing = new_status == EntityStatus::Published;
        updated_version.status = new_status;

        if is_publishing && updated_version.published_at.is_none() {
            updated_version.published_at = Some(Utc::now());
        }

        storage
            .update_typed("entity_versions", updated_version.id, &updated_version)
            .await
            .map_err(|e| format!("Failed to update entity version: {}", e))?;

        Ok(())
    }
}

enum ScheduleAction {
    None,
    Published,
    Unpublished,
}
