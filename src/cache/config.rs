use std::collections::HashMap;

use serde::{Deserialize, Serialize};

/// Cache type identifier
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CacheType {
    Memory,
    Filesystem,
    Redis,
}

impl std::fmt::Display for CacheType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CacheType::Memory => write!(f, "memory"),
            CacheType::Filesystem => write!(f, "filesystem"),
            CacheType::Redis => write!(f, "redis"),
        }
    }
}

/// Configuration for a cache backend
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheConfig {
    /// Unique identifier for this cache configuration
    pub id: String,

    /// Human-readable name
    #[serde(default)]
    pub name: String,

    /// Type of cache backend
    pub cache_type: CacheType,

    /// Connection string (path for filesystem, URL for redis)
    #[serde(default)]
    pub connection: Option<String>,

    /// Default TTL in seconds (0 means no expiration)
    #[serde(default)]
    pub default_ttl_secs: u64,

    /// Maximum number of entries (0 means unlimited)
    #[serde(default)]
    pub max_entries: usize,

    /// Additional options specific to the cache type
    #[serde(default)]
    pub options: HashMap<String, serde_json::Value>,
}

impl CacheConfig {
    pub fn new_memory(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            name: "In-Memory Cache".to_string(),
            cache_type: CacheType::Memory,
            connection: None,
            default_ttl_secs: 300,
            max_entries: 10000,
            options: HashMap::new(),
        }
    }

    pub fn new_filesystem(id: impl Into<String>, path: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            name: "Filesystem Cache".to_string(),
            cache_type: CacheType::Filesystem,
            connection: Some(path.into()),
            default_ttl_secs: 3600,
            max_entries: 0,
            options: HashMap::new(),
        }
    }

    pub fn new_redis(id: impl Into<String>, url: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            name: "Redis Cache".to_string(),
            cache_type: CacheType::Redis,
            connection: Some(url.into()),
            default_ttl_secs: 300,
            max_entries: 0,
            options: HashMap::new(),
        }
    }

    pub fn with_name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    pub fn with_ttl(mut self, ttl_secs: u64) -> Self {
        self.default_ttl_secs = ttl_secs;
        self
    }

    pub fn with_max_entries(mut self, max: usize) -> Self {
        self.max_entries = max;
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

    /// Get default TTL as Duration
    pub fn default_ttl(&self) -> Option<std::time::Duration> {
        if self.default_ttl_secs == 0 {
            None
        } else {
            Some(std::time::Duration::from_secs(self.default_ttl_secs))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_memory_config() {
        let config = CacheConfig::new_memory("mem1");
        assert_eq!(config.id, "mem1");
        assert_eq!(config.cache_type, CacheType::Memory);
        assert!(config.connection.is_none());
        assert_eq!(config.default_ttl_secs, 300);
    }

    #[test]
    fn test_filesystem_config() {
        let config = CacheConfig::new_filesystem("fs1", "/tmp/cache");
        assert_eq!(config.id, "fs1");
        assert_eq!(config.cache_type, CacheType::Filesystem);
        assert_eq!(config.connection, Some("/tmp/cache".to_string()));
    }

    #[test]
    fn test_redis_config() {
        let config = CacheConfig::new_redis("redis1", "redis://localhost:6379");
        assert_eq!(config.id, "redis1");
        assert_eq!(config.cache_type, CacheType::Redis);
        assert_eq!(config.connection, Some("redis://localhost:6379".to_string()));
    }

    #[test]
    fn test_config_builder() {
        let config = CacheConfig::new_memory("mem1")
            .with_name("My Cache")
            .with_ttl(600)
            .with_max_entries(5000)
            .with_option("eviction_policy", "lru");

        assert_eq!(config.name, "My Cache");
        assert_eq!(config.default_ttl_secs, 600);
        assert_eq!(config.max_entries, 5000);
        assert_eq!(
            config.get_option::<String>("eviction_policy"),
            Some("lru".to_string())
        );
    }

    #[test]
    fn test_default_ttl() {
        let config = CacheConfig::new_memory("m1").with_ttl(60);
        assert_eq!(
            config.default_ttl(),
            Some(std::time::Duration::from_secs(60))
        );

        let config_no_ttl = CacheConfig::new_memory("m2").with_ttl(0);
        assert_eq!(config_no_ttl.default_ttl(), None);
    }

    #[test]
    fn test_cache_type_display() {
        assert_eq!(CacheType::Memory.to_string(), "memory");
        assert_eq!(CacheType::Filesystem.to_string(), "filesystem");
        assert_eq!(CacheType::Redis.to_string(), "redis");
    }

    #[test]
    fn test_config_serialization() {
        let config = CacheConfig::new_memory("mem1")
            .with_ttl(300)
            .with_option("test", true);

        let json = serde_json::to_string(&config).unwrap();
        let parsed: CacheConfig = serde_json::from_str(&json).unwrap();

        assert_eq!(parsed.id, config.id);
        assert_eq!(parsed.cache_type, config.cache_type);
        assert_eq!(parsed.default_ttl_secs, config.default_ttl_secs);
    }
}
