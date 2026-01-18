use std::sync::Arc;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{QueryParams, Storage, StorageRegistry};
use crate::error::{AppError, AppResult};

/// All collection names that can be migrated
pub const MIGRATABLE_COLLECTIONS: &[&str] = &[
    "tenants",
    "environments",
    "users",
    "roles",
    "user_groups",
    "tags",
    "categories",
    "category_versions",
    "category_translations",
    "entity_types",
    "entity_type_versions",
    "entities",
    "entity_versions",
    "entity_translations",
    "workflows",
    "workflow_steps",
    "workflow_transitions",
    "workflow_history",
    "attachment_types",
    "attachments",
];

/// Statistics for a single collection migration
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CollectionMigrationStats {
    pub collection: String,
    pub records_migrated: usize,
    pub records_skipped: usize,
    pub errors: Vec<String>,
}

/// Overall migration statistics
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MigrationStats {
    pub source_id: String,
    pub target_id: String,
    pub collections: Vec<CollectionMigrationStats>,
    pub total_migrated: usize,
    pub total_skipped: usize,
    pub total_errors: usize,
}

impl std::fmt::Display for MigrationStats {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "Migration: {} -> {}", self.source_id, self.target_id)?;
        writeln!(f, "----------------------------------------")?;

        for col in &self.collections {
            if col.records_migrated > 0 || !col.errors.is_empty() {
                write!(f, "  {}: {} migrated", col.collection, col.records_migrated)?;

                if col.records_skipped > 0 {
                    write!(f, ", {} skipped", col.records_skipped)?;
                }

                if !col.errors.is_empty() {
                    write!(f, ", {} errors", col.errors.len())?;
                }
                writeln!(f)?;
            }
        }

        writeln!(f, "----------------------------------------")?;
        writeln!(
            f,
            "Total: {} migrated, {} skipped, {} errors",
            self.total_migrated, self.total_skipped, self.total_errors
        )
    }
}

/// Migration options
#[derive(Debug, Clone)]
pub struct MigrationOptions {
    /// Collections to migrate (None = all)
    pub collections: Option<Vec<String>>,
    /// Skip existing records in target (if false, overwrite)
    pub skip_existing: bool,
    /// Dry run - don't actually write to target
    pub dry_run: bool,
}

impl Default for MigrationOptions {
    fn default() -> Self {
        Self {
            collections: None,
            skip_existing: true,
            dry_run: false,
        }
    }
}

/// Storage migration utility
pub struct StorageMigration {
    source: Arc<dyn Storage>,
    target: Arc<dyn Storage>,
}

impl StorageMigration {
    /// Create a new migration from source to target storage
    pub fn new(source: Arc<dyn Storage>, target: Arc<dyn Storage>) -> Self {
        Self { source, target }
    }

    /// Create migration from registry using storage IDs
    pub fn from_registry(
        registry: &StorageRegistry,
        source_id: &str,
        target_id: &str,
    ) -> AppResult<Self> {
        if source_id == target_id {
            return Err(AppError::Validation(
                "Source and target storage cannot be the same".into(),
            ));
        }

        let source = registry.get(source_id)?;
        let target = registry.get(target_id)?;

        Ok(Self::new(source, target))
    }

    /// Migrate all data from source to target
    pub async fn migrate(&self, options: &MigrationOptions) -> AppResult<MigrationStats> {
        let collections = match &options.collections {
            Some(cols) => cols.iter().map(|s| s.as_str()).collect(),
            None => MIGRATABLE_COLLECTIONS.to_vec(),
        };

        let mut stats = MigrationStats {
            source_id: self.source.id().to_string(),
            target_id: self.target.id().to_string(),
            ..Default::default()
        };

        for collection in collections {
            let col_stats = self
                .migrate_collection(collection, options)
                .await?;

            stats.total_migrated += col_stats.records_migrated;
            stats.total_skipped += col_stats.records_skipped;
            stats.total_errors += col_stats.errors.len();
            stats.collections.push(col_stats);
        }

        Ok(stats)
    }

    /// Migrate a single collection
    async fn migrate_collection(
        &self,
        collection: &str,
        options: &MigrationOptions,
    ) -> AppResult<CollectionMigrationStats> {
        let mut stats = CollectionMigrationStats {
            collection: collection.to_string(),
            ..Default::default()
        };

        let params = QueryParams::default();
        let records = self.source.list(collection, &params).await?;

        for record in records {
            let id = extract_id(&record)?;
            let result = self
                .migrate_record(collection, id, &record, options)
                .await;

            match result {
                Ok(MigrateRecordResult::Migrated) => stats.records_migrated += 1,
                Ok(MigrateRecordResult::Skipped) => stats.records_skipped += 1,
                Err(e) => stats.errors.push(format!("{}: {}", id, e)),
            }
        }

        Ok(stats)
    }

    /// Migrate a single record
    async fn migrate_record(
        &self,
        collection: &str,
        id: Uuid,
        data: &serde_json::Value,
        options: &MigrationOptions,
    ) -> AppResult<MigrateRecordResult> {
        if options.skip_existing && self.target.exists(collection, id).await? {
            return Ok(MigrateRecordResult::Skipped);
        }

        if options.dry_run {
            return Ok(MigrateRecordResult::Migrated);
        }

        let exists = self.target.exists(collection, id).await?;

        if exists {
            self.target.update(collection, id, data.clone()).await?;
        } else {
            self.target.create(collection, id, data.clone()).await?;
        }

        Ok(MigrateRecordResult::Migrated)
    }
}

enum MigrateRecordResult {
    Migrated,
    Skipped,
}

fn extract_id(record: &serde_json::Value) -> AppResult<Uuid> {
    record
        .get("id")
        .and_then(|v| v.as_str())
        .and_then(|s| Uuid::parse_str(s).ok())
        .ok_or_else(|| AppError::Storage("Record missing valid 'id' field".into()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::InMemoryStorage;
    use serde_json::json;

    #[tokio::test]
    async fn test_migrate_empty_storage() {
        let source = Arc::new(InMemoryStorage::new("source"));
        let target = Arc::new(InMemoryStorage::new("target"));

        let migration = StorageMigration::new(source, target);
        let options = MigrationOptions::default();

        let stats = migration.migrate(&options).await.unwrap();

        assert_eq!(stats.total_migrated, 0);
        assert_eq!(stats.total_errors, 0);
    }

    #[tokio::test]
    async fn test_migrate_single_record() {
        let source = Arc::new(InMemoryStorage::new("source"));
        let target = Arc::new(InMemoryStorage::new("target"));

        let id = Uuid::new_v4();
        let data = json!({
            "id": id.to_string(),
            "name": "Test"
        });
        source.create("tenants", id, data).await.unwrap();

        let migration = StorageMigration::new(source, target.clone());
        let options = MigrationOptions {
            collections: Some(vec!["tenants".to_string()]),
            ..Default::default()
        };

        let stats = migration.migrate(&options).await.unwrap();

        assert_eq!(stats.total_migrated, 1);

        let record = target.read("tenants", id).await.unwrap();
        assert!(record.is_some());
    }

    #[tokio::test]
    async fn test_skip_existing() {
        let source = Arc::new(InMemoryStorage::new("source"));
        let target = Arc::new(InMemoryStorage::new("target"));

        let id = Uuid::new_v4();
        let source_data = json!({"id": id.to_string(), "name": "Source"});
        let target_data = json!({"id": id.to_string(), "name": "Target"});

        source.create("tenants", id, source_data).await.unwrap();
        target.create("tenants", id, target_data).await.unwrap();

        let migration = StorageMigration::new(source, target.clone());
        let options = MigrationOptions {
            collections: Some(vec!["tenants".to_string()]),
            skip_existing: true,
            ..Default::default()
        };

        let stats = migration.migrate(&options).await.unwrap();

        assert_eq!(stats.total_skipped, 1);
        assert_eq!(stats.total_migrated, 0);

        let record = target.read("tenants", id).await.unwrap().unwrap();
        assert_eq!(record["name"], "Target");
    }

    #[tokio::test]
    async fn test_overwrite_existing() {
        let source = Arc::new(InMemoryStorage::new("source"));
        let target = Arc::new(InMemoryStorage::new("target"));

        let id = Uuid::new_v4();
        let source_data = json!({"id": id.to_string(), "name": "Source"});
        let target_data = json!({"id": id.to_string(), "name": "Target"});

        source.create("tenants", id, source_data).await.unwrap();
        target.create("tenants", id, target_data).await.unwrap();

        let migration = StorageMigration::new(source, target.clone());
        let options = MigrationOptions {
            collections: Some(vec!["tenants".to_string()]),
            skip_existing: false,
            ..Default::default()
        };

        let stats = migration.migrate(&options).await.unwrap();

        assert_eq!(stats.total_migrated, 1);

        let record = target.read("tenants", id).await.unwrap().unwrap();
        assert_eq!(record["name"], "Source");
    }

    #[tokio::test]
    async fn test_dry_run() {
        let source = Arc::new(InMemoryStorage::new("source"));
        let target = Arc::new(InMemoryStorage::new("target"));

        let id = Uuid::new_v4();
        let data = json!({"id": id.to_string(), "name": "Test"});
        source.create("tenants", id, data).await.unwrap();

        let migration = StorageMigration::new(source, target.clone());
        let options = MigrationOptions {
            collections: Some(vec!["tenants".to_string()]),
            dry_run: true,
            ..Default::default()
        };

        let stats = migration.migrate(&options).await.unwrap();

        assert_eq!(stats.total_migrated, 1);

        let record = target.read("tenants", id).await.unwrap();
        assert!(record.is_none());
    }

    #[tokio::test]
    async fn test_from_registry() {
        let mut registry = StorageRegistry::new();
        registry.register(Arc::new(InMemoryStorage::new("source")));
        registry.register(Arc::new(InMemoryStorage::new("target")));

        let migration = StorageMigration::from_registry(&registry, "source", "target");
        assert!(migration.is_ok());
    }

    #[tokio::test]
    async fn test_from_registry_same_storage_fails() {
        let mut registry = StorageRegistry::new();
        registry.register(Arc::new(InMemoryStorage::new("source")));

        let migration = StorageMigration::from_registry(&registry, "source", "source");
        assert!(migration.is_err());
    }
}
