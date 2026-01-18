use std::sync::Arc;

use crate::error::{AppError, AppResult};

use super::{
    config::{StorageConfig, StorageType},
    filesystem::FilesystemStorage,
    memory::InMemoryStorage,
    postgres::{PostgresOptions, PostgresStorage},
    traits::{FileStorage, Storage},
};

/// Factory for creating storage instances from configuration
pub struct StorageFactory;

impl StorageFactory {
    /// Create a storage instance from configuration
    pub async fn create(config: &StorageConfig) -> AppResult<Arc<dyn Storage>> {
        match config.storage_type {
            StorageType::Memory => Self::create_memory(config),
            StorageType::Filesystem => Self::create_filesystem(config).await,
            StorageType::Postgres => Self::create_postgres(config).await,
        }
    }

    fn create_memory(config: &StorageConfig) -> AppResult<Arc<dyn Storage>> {
        Ok(Arc::new(InMemoryStorage::new(&config.id)))
    }

    async fn create_filesystem(config: &StorageConfig) -> AppResult<Arc<dyn Storage>> {
        let path = config.connection.as_ref().ok_or_else(|| {
            AppError::Validation("Filesystem storage requires a connection path".to_string())
        })?;

        let pretty_print = config.get_option::<bool>("pretty_print").unwrap_or(true);
        let storage = FilesystemStorage::new(&config.id, path, pretty_print).await?;

        Ok(Arc::new(storage))
    }

    async fn create_postgres(config: &StorageConfig) -> AppResult<Arc<dyn Storage>> {
        let connection_url = config.connection.as_ref().ok_or_else(|| {
            AppError::Validation("PostgreSQL storage requires a connection URL".to_string())
        })?;

        let options = PostgresOptions::from_storage_config(config);
        let storage = PostgresStorage::new(&config.id, connection_url, options).await?;

        Ok(Arc::new(storage))
    }

    /// Create multiple storage instances from configurations
    pub async fn create_all(configs: &[StorageConfig]) -> AppResult<Vec<Arc<dyn Storage>>> {
        let mut storages = Vec::with_capacity(configs.len());

        for config in configs {
            let storage = Self::create(config).await?;
            storages.push(storage);
        }

        Ok(storages)
    }

    /// Create a file storage instance from configuration (only for filesystem type)
    pub async fn create_file_storage(
        config: &StorageConfig,
    ) -> AppResult<Option<Arc<dyn FileStorage>>> {
        match config.storage_type {
            StorageType::Filesystem => {
                let path = config.connection.as_ref().ok_or_else(|| {
                    AppError::Validation(
                        "Filesystem storage requires a connection path".to_string(),
                    )
                })?;

                let pretty_print = config.get_option::<bool>("pretty_print").unwrap_or(true);
                let storage = FilesystemStorage::new(&config.id, path, pretty_print).await?;

                Ok(Some(Arc::new(storage)))
            }
            _ => Ok(None),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[tokio::test]
    async fn test_create_memory_storage() {
        let config = StorageConfig::new_memory("test-mem");
        let storage = StorageFactory::create(&config).await.unwrap();

        assert_eq!(storage.id(), "test-mem");
        assert_eq!(storage.storage_type(), "memory");
    }

    #[tokio::test]
    async fn test_create_filesystem_storage() {
        let temp_dir = TempDir::new().unwrap();
        let path = temp_dir.path().to_str().unwrap();

        let config = StorageConfig::new_filesystem("test-fs", path);
        let storage = StorageFactory::create(&config).await.unwrap();

        assert_eq!(storage.id(), "test-fs");
        assert_eq!(storage.storage_type(), "filesystem");
    }

    #[tokio::test]
    async fn test_create_filesystem_without_path() {
        let config = StorageConfig {
            id: "test-fs".to_string(),
            name: "Test".to_string(),
            storage_type: StorageType::Filesystem,
            connection: None,
            options: std::collections::HashMap::new(),
        };

        let result = StorageFactory::create(&config).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_create_postgres_without_connection() {
        let config = StorageConfig {
            id: "test-pg".to_string(),
            name: "Test".to_string(),
            storage_type: StorageType::Postgres,
            connection: None,
            options: std::collections::HashMap::new(),
        };

        let result = StorageFactory::create(&config).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_create_all() {
        let temp_dir = TempDir::new().unwrap();
        let path = temp_dir.path().to_str().unwrap();

        let configs = vec![
            StorageConfig::new_memory("mem1"),
            StorageConfig::new_filesystem("fs1", path),
        ];

        let storages = StorageFactory::create_all(&configs).await.unwrap();
        assert_eq!(storages.len(), 2);
    }
}
