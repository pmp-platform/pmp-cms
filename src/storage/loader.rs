use std::path::Path;

use serde::{Deserialize, Serialize};
use tokio::fs;

use crate::error::{AppError, AppResult};

use super::{
    config::StorageConfig, factory::StorageFactory, registry::StorageRegistry,
    resolver::StorageResolver,
};

/// Root configuration structure for storage backends
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorageConfigFile {
    /// Default storage ID to use when no specific storage is specified
    pub default_storage: Option<String>,

    /// List of storage configurations
    pub storages: Vec<StorageConfig>,
}

impl Default for StorageConfigFile {
    fn default() -> Self {
        Self {
            default_storage: Some("default".to_string()),
            storages: vec![StorageConfig::new_memory("default")],
        }
    }
}

impl StorageConfigFile {
    /// Load configuration from a YAML file
    pub async fn load_yaml(path: impl AsRef<Path>) -> AppResult<Self> {
        let path = path.as_ref();
        let content = fs::read_to_string(path).await.map_err(|e| {
            AppError::Storage(format!(
                "Failed to read storage config file '{}': {}",
                path.display(),
                e
            ))
        })?;

        serde_yaml::from_str(&content).map_err(|e| {
            AppError::Storage(format!(
                "Failed to parse storage config file '{}': {}",
                path.display(),
                e
            ))
        })
    }

    /// Load configuration from a JSON file
    pub async fn load_json(path: impl AsRef<Path>) -> AppResult<Self> {
        let path = path.as_ref();
        let content = fs::read_to_string(path).await.map_err(|e| {
            AppError::Storage(format!(
                "Failed to read storage config file '{}': {}",
                path.display(),
                e
            ))
        })?;

        serde_json::from_str(&content).map_err(|e| {
            AppError::Storage(format!(
                "Failed to parse storage config file '{}': {}",
                path.display(),
                e
            ))
        })
    }

    /// Load from file, detecting format by extension
    pub async fn load(path: impl AsRef<Path>) -> AppResult<Self> {
        let path = path.as_ref();
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase();

        match ext.as_str() {
            "yaml" | "yml" => Self::load_yaml(path).await,
            "json" => Self::load_json(path).await,
            _ => Err(AppError::Storage(format!(
                "Unknown config file format: {}",
                ext
            ))),
        }
    }

    /// Create a StorageResolver from this configuration
    pub async fn into_resolver(self) -> AppResult<StorageResolver> {
        let mut registry = StorageRegistry::new();

        for config in &self.storages {
            let storage = StorageFactory::create(config).await?;
            registry.register(storage);

            if let Some(file_storage) = StorageFactory::create_file_storage(config).await? {
                registry.register_file_storage(file_storage);
            }
        }

        if let Some(default_id) = &self.default_storage {
            registry.set_default(default_id)?;
        }

        Ok(StorageResolver::new(registry))
    }

    /// Validate the configuration
    pub fn validate(&self) -> AppResult<()> {
        if self.storages.is_empty() {
            return Err(AppError::Validation(
                "At least one storage must be configured".to_string(),
            ));
        }

        let ids: Vec<&str> = self.storages.iter().map(|s| s.id.as_str()).collect();
        let unique_ids: std::collections::HashSet<&str> = ids.iter().copied().collect();

        if ids.len() != unique_ids.len() {
            return Err(AppError::Validation(
                "Storage IDs must be unique".to_string(),
            ));
        }

        if let Some(default_id) = &self.default_storage {
            if !unique_ids.contains(default_id.as_str()) {
                return Err(AppError::Validation(format!(
                    "Default storage '{}' not found in storages list",
                    default_id
                )));
            }
        }

        Ok(())
    }
}

/// Load storage resolver from configuration file or create default
pub async fn load_or_default(config_path: Option<&str>) -> AppResult<StorageResolver> {
    match config_path {
        Some(path) => {
            let config = StorageConfigFile::load(path).await?;
            config.validate()?;
            config.into_resolver().await
        }
        None => StorageConfigFile::default().into_resolver().await,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[tokio::test]
    async fn test_default_config() {
        let config = StorageConfigFile::default();
        assert_eq!(config.default_storage, Some("default".to_string()));
        assert_eq!(config.storages.len(), 1);
    }

    #[tokio::test]
    async fn test_load_yaml_config() {
        let temp_dir = TempDir::new().unwrap();
        let config_path = temp_dir.path().join("storage.yaml");

        let yaml = r#"
default_storage: main
storages:
  - id: main
    name: Main Storage
    storage_type: memory
"#;
        fs::write(&config_path, yaml).await.unwrap();

        let config = StorageConfigFile::load_yaml(&config_path).await.unwrap();
        assert_eq!(config.default_storage, Some("main".to_string()));
        assert_eq!(config.storages.len(), 1);
        assert_eq!(config.storages[0].id, "main");
    }

    #[tokio::test]
    async fn test_load_json_config() {
        let temp_dir = TempDir::new().unwrap();
        let config_path = temp_dir.path().join("storage.json");

        let json = r#"{
            "default_storage": "main",
            "storages": [
                {
                    "id": "main",
                    "name": "Main Storage",
                    "storage_type": "memory",
                    "options": {}
                }
            ]
        }"#;
        fs::write(&config_path, json).await.unwrap();

        let config = StorageConfigFile::load_json(&config_path).await.unwrap();
        assert_eq!(config.default_storage, Some("main".to_string()));
    }

    #[tokio::test]
    async fn test_validate_empty_storages() {
        let config = StorageConfigFile {
            default_storage: None,
            storages: vec![],
        };
        assert!(config.validate().is_err());
    }

    #[tokio::test]
    async fn test_validate_duplicate_ids() {
        let config = StorageConfigFile {
            default_storage: None,
            storages: vec![
                StorageConfig::new_memory("test"),
                StorageConfig::new_memory("test"),
            ],
        };
        assert!(config.validate().is_err());
    }

    #[tokio::test]
    async fn test_validate_invalid_default() {
        let config = StorageConfigFile {
            default_storage: Some("nonexistent".to_string()),
            storages: vec![StorageConfig::new_memory("test")],
        };
        assert!(config.validate().is_err());
    }

    #[tokio::test]
    async fn test_into_resolver() {
        let config = StorageConfigFile::default();
        let resolver = config.into_resolver().await.unwrap();

        let storage = resolver.default_storage().unwrap();
        assert_eq!(storage.id(), "default");
    }

    #[tokio::test]
    async fn test_load_or_default() {
        let resolver = load_or_default(None).await.unwrap();
        let storage = resolver.default_storage().unwrap();
        assert_eq!(storage.id(), "default");
    }
}
