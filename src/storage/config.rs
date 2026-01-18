use std::collections::HashMap;

use serde::{Deserialize, Serialize};

/// Storage type identifier
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StorageType {
    Memory,
    Filesystem,
    Postgres,
}

impl std::fmt::Display for StorageType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StorageType::Memory => write!(f, "memory"),
            StorageType::Filesystem => write!(f, "filesystem"),
            StorageType::Postgres => write!(f, "postgres"),
        }
    }
}

/// Configuration for a storage backend
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorageConfig {
    /// Unique identifier for this storage configuration
    pub id: String,

    /// Human-readable name
    #[serde(default)]
    pub name: String,

    /// Type of storage backend
    pub storage_type: StorageType,

    /// Connection string (path for filesystem, connection URL for postgres)
    #[serde(default)]
    pub connection: Option<String>,

    /// Additional options specific to the storage type
    #[serde(default)]
    pub options: HashMap<String, serde_json::Value>,
}

impl StorageConfig {
    pub fn new_memory(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            name: "In-Memory Storage".to_string(),
            storage_type: StorageType::Memory,
            connection: None,
            options: HashMap::new(),
        }
    }

    pub fn new_filesystem(id: impl Into<String>, path: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            name: "Filesystem Storage".to_string(),
            storage_type: StorageType::Filesystem,
            connection: Some(path.into()),
            options: HashMap::new(),
        }
    }

    pub fn new_postgres(id: impl Into<String>, connection_url: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            name: "PostgreSQL Storage".to_string(),
            storage_type: StorageType::Postgres,
            connection: Some(connection_url.into()),
            options: HashMap::new(),
        }
    }

    pub fn with_name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    pub fn with_option(
        mut self,
        key: impl Into<String>,
        value: impl Into<serde_json::Value>,
    ) -> Self {
        self.options.insert(key.into(), value.into());
        self
    }

    /// Get an option value as a specific type
    pub fn get_option<T: serde::de::DeserializeOwned>(&self, key: &str) -> Option<T> {
        self.options
            .get(key)
            .and_then(|v| serde_json::from_value(v.clone()).ok())
    }

    /// Get the connection string, returning empty string if None
    pub fn connection_str(&self) -> &str {
        self.connection.as_deref().unwrap_or("")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_memory_config() {
        let config = StorageConfig::new_memory("mem1");
        assert_eq!(config.id, "mem1");
        assert_eq!(config.storage_type, StorageType::Memory);
        assert!(config.connection.is_none());
    }

    #[test]
    fn test_filesystem_config() {
        let config = StorageConfig::new_filesystem("fs1", "/data/cms");
        assert_eq!(config.id, "fs1");
        assert_eq!(config.storage_type, StorageType::Filesystem);
        assert_eq!(config.connection, Some("/data/cms".to_string()));
    }

    #[test]
    fn test_config_with_options() {
        let config = StorageConfig::new_filesystem("fs1", "/data")
            .with_name("My Storage")
            .with_option("pretty_print", true)
            .with_option("max_file_size", 1024);

        assert_eq!(config.name, "My Storage");
        assert_eq!(config.get_option::<bool>("pretty_print"), Some(true));
        assert_eq!(config.get_option::<i64>("max_file_size"), Some(1024));
    }

    #[test]
    fn test_storage_type_display() {
        assert_eq!(StorageType::Memory.to_string(), "memory");
        assert_eq!(StorageType::Filesystem.to_string(), "filesystem");
        assert_eq!(StorageType::Postgres.to_string(), "postgres");
    }

    #[test]
    fn test_config_serialization() {
        let config = StorageConfig::new_filesystem("fs1", "/data/cms")
            .with_option("pretty_print", true);

        let json = serde_json::to_string(&config).unwrap();
        let parsed: StorageConfig = serde_json::from_str(&json).unwrap();

        assert_eq!(parsed.id, config.id);
        assert_eq!(parsed.storage_type, config.storage_type);
        assert_eq!(parsed.connection, config.connection);
    }
}
