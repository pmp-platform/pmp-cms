use std::time::Duration;

use async_trait::async_trait;

use crate::error::AppResult;

/// Cache entry with value and optional TTL
#[derive(Debug, Clone)]
pub struct CacheEntry {
    pub value: serde_json::Value,
    pub ttl: Option<Duration>,
}

impl CacheEntry {
    pub fn new(value: serde_json::Value) -> Self {
        Self { value, ttl: None }
    }

    pub fn with_ttl(value: serde_json::Value, ttl: Duration) -> Self {
        Self {
            value,
            ttl: Some(ttl),
        }
    }
}

/// Cache statistics
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct CacheStats {
    pub hits: u64,
    pub misses: u64,
    pub entries: usize,
    pub size_bytes: Option<u64>,
}

impl CacheStats {
    pub fn hit_rate(&self) -> f64 {
        let total = self.hits + self.misses;

        if total == 0 {
            return 0.0;
        }
        self.hits as f64 / total as f64
    }
}

/// Generic cache trait for key-value caching operations
#[async_trait]
pub trait Cache: Send + Sync {
    /// Get cache identifier
    fn id(&self) -> &str;

    /// Get cache type name
    fn cache_type(&self) -> &str;

    /// Check if cache is healthy
    async fn health_check(&self) -> AppResult<bool>;

    /// Get a value by key
    async fn get(&self, key: &str) -> AppResult<Option<serde_json::Value>>;

    /// Set a value with optional TTL
    async fn set(
        &self,
        key: &str,
        value: serde_json::Value,
        ttl: Option<Duration>,
    ) -> AppResult<()>;

    /// Delete a value by key
    async fn delete(&self, key: &str) -> AppResult<bool>;

    /// Check if key exists
    async fn exists(&self, key: &str) -> AppResult<bool>;

    /// Clear all entries from the cache
    async fn clear(&self) -> AppResult<()>;

    /// Get cache statistics
    async fn stats(&self) -> AppResult<CacheStats>;

    /// Get all keys matching a pattern (simple glob-style)
    async fn keys(&self, pattern: &str) -> AppResult<Vec<String>>;
}

/// Extension trait for typed cache operations
#[async_trait]
pub trait CacheExt: Cache {
    async fn get_typed<T>(&self, key: &str) -> AppResult<Option<T>>
    where
        T: serde::de::DeserializeOwned + Send,
    {
        match self.get(key).await? {
            Some(value) => {
                let item = serde_json::from_value(value).map_err(|e| {
                    crate::error::AppError::Storage(format!("Cache deserialization error: {}", e))
                })?;
                Ok(Some(item))
            }
            None => Ok(None),
        }
    }

    async fn set_typed<T>(
        &self,
        key: &str,
        value: &T,
        ttl: Option<Duration>,
    ) -> AppResult<()>
    where
        T: serde::Serialize + Send + Sync,
    {
        let json_value = serde_json::to_value(value).map_err(|e| {
            crate::error::AppError::Storage(format!("Cache serialization error: {}", e))
        })?;
        self.set(key, json_value, ttl).await
    }
}

impl<T: Cache + ?Sized> CacheExt for T {}

/// Cache key generator utilities
pub struct CacheKey;

impl CacheKey {
    /// Generate a cache key for a model record
    pub fn model(tenant_id: &str, model: &str, id: &str) -> String {
        format!("{}:{}:{}", tenant_id, model, id)
    }

    /// Generate a cache key for a collection list
    pub fn collection(tenant_id: &str, model: &str, hash: &str) -> String {
        format!("{}:{}:list:{}", tenant_id, model, hash)
    }

    /// Generate a pattern for all keys of a model
    pub fn model_pattern(tenant_id: &str, model: &str) -> String {
        format!("{}:{}:*", tenant_id, model)
    }

    /// Generate a pattern for all keys of a tenant
    pub fn tenant_pattern(tenant_id: &str) -> String {
        format!("{}:*", tenant_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cache_stats_hit_rate() {
        let stats = CacheStats {
            hits: 80,
            misses: 20,
            entries: 100,
            size_bytes: None,
        };
        assert!((stats.hit_rate() - 0.8).abs() < f64::EPSILON);
    }

    #[test]
    fn test_cache_stats_hit_rate_zero() {
        let stats = CacheStats::default();
        assert!((stats.hit_rate() - 0.0).abs() < f64::EPSILON);
    }

    #[test]
    fn test_cache_key_model() {
        let key = CacheKey::model("tenant1", "users", "user-123");
        assert_eq!(key, "tenant1:users:user-123");
    }

    #[test]
    fn test_cache_key_collection() {
        let key = CacheKey::collection("tenant1", "users", "abc123");
        assert_eq!(key, "tenant1:users:list:abc123");
    }

    #[test]
    fn test_cache_key_patterns() {
        assert_eq!(CacheKey::model_pattern("t1", "users"), "t1:users:*");
        assert_eq!(CacheKey::tenant_pattern("t1"), "t1:*");
    }

    #[test]
    fn test_cache_entry() {
        let entry = CacheEntry::new(serde_json::json!({"name": "test"}));
        assert!(entry.ttl.is_none());

        let entry_ttl = CacheEntry::with_ttl(
            serde_json::json!({"name": "test"}),
            Duration::from_secs(60),
        );
        assert_eq!(entry_ttl.ttl, Some(Duration::from_secs(60)));
    }
}
