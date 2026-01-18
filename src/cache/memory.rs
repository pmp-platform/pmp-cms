use std::{
    collections::HashMap,
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc, RwLock,
    },
    time::{Duration, Instant},
};

use async_trait::async_trait;

use crate::error::{AppError, AppResult};

use super::traits::{Cache, CacheStats};

/// Cache entry with expiration tracking
struct CacheValue {
    value: serde_json::Value,
    expires_at: Option<Instant>,
    size: usize,
}

impl CacheValue {
    fn new(value: serde_json::Value, ttl: Option<Duration>) -> Self {
        let size = value.to_string().len();
        let expires_at = ttl.map(|d| Instant::now() + d);

        Self {
            value,
            expires_at,
            size,
        }
    }

    fn is_expired(&self) -> bool {
        self.expires_at.map(|e| Instant::now() > e).unwrap_or(false)
    }
}

/// In-memory cache implementation with TTL support
pub struct InMemoryCache {
    id: String,
    data: Arc<RwLock<HashMap<String, CacheValue>>>,
    default_ttl: Option<Duration>,
    max_entries: usize,
    hits: AtomicU64,
    misses: AtomicU64,
}

impl InMemoryCache {
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            data: Arc::new(RwLock::new(HashMap::new())),
            default_ttl: Some(Duration::from_secs(300)),
            max_entries: 10000,
            hits: AtomicU64::new(0),
            misses: AtomicU64::new(0),
        }
    }

    pub fn with_ttl(mut self, ttl: Option<Duration>) -> Self {
        self.default_ttl = ttl;
        self
    }

    pub fn with_max_entries(mut self, max: usize) -> Self {
        self.max_entries = max;
        self
    }

    fn evict_expired(&self) -> AppResult<()> {
        let mut data = self
            .data
            .write()
            .map_err(|e| AppError::Storage(format!("Failed to acquire write lock: {}", e)))?;

        data.retain(|_, v| !v.is_expired());
        Ok(())
    }

    fn evict_if_needed(&self) -> AppResult<()> {
        if self.max_entries == 0 {
            return Ok(());
        }

        let mut data = self
            .data
            .write()
            .map_err(|e| AppError::Storage(format!("Failed to acquire write lock: {}", e)))?;

        // First remove expired entries
        data.retain(|_, v| !v.is_expired());

        // If still over limit, remove oldest entries (simple FIFO-like)
        while data.len() >= self.max_entries {
            // Find the entry closest to expiration or oldest
            let key_to_remove = data
                .iter()
                .min_by(|a, b| {
                    match (a.1.expires_at, b.1.expires_at) {
                        (Some(ea), Some(eb)) => ea.cmp(&eb),
                        (Some(_), None) => std::cmp::Ordering::Less,
                        (None, Some(_)) => std::cmp::Ordering::Greater,
                        (None, None) => std::cmp::Ordering::Equal,
                    }
                })
                .map(|(k, _)| k.clone());

            if let Some(key) = key_to_remove {
                data.remove(&key);
            } else {
                break;
            }
        }

        Ok(())
    }

    fn matches_pattern(key: &str, pattern: &str) -> bool {
        if pattern == "*" {
            return true;
        }

        if pattern.ends_with('*') {
            let prefix = &pattern[..pattern.len() - 1];
            return key.starts_with(prefix);
        }

        if pattern.starts_with('*') {
            let suffix = &pattern[1..];
            return key.ends_with(suffix);
        }

        key == pattern
    }
}

#[async_trait]
impl Cache for InMemoryCache {
    fn id(&self) -> &str {
        &self.id
    }

    fn cache_type(&self) -> &str {
        "memory"
    }

    async fn health_check(&self) -> AppResult<bool> {
        let _guard = self
            .data
            .read()
            .map_err(|e| AppError::Storage(format!("Health check failed: {}", e)))?;
        Ok(true)
    }

    async fn get(&self, key: &str) -> AppResult<Option<serde_json::Value>> {
        let data = self
            .data
            .read()
            .map_err(|e| AppError::Storage(format!("Failed to acquire read lock: {}", e)))?;

        match data.get(key) {
            Some(entry) if !entry.is_expired() => {
                self.hits.fetch_add(1, Ordering::Relaxed);
                Ok(Some(entry.value.clone()))
            }
            Some(_) => {
                // Entry is expired, will be cleaned up later
                self.misses.fetch_add(1, Ordering::Relaxed);
                Ok(None)
            }
            None => {
                self.misses.fetch_add(1, Ordering::Relaxed);
                Ok(None)
            }
        }
    }

    async fn set(
        &self,
        key: &str,
        value: serde_json::Value,
        ttl: Option<Duration>,
    ) -> AppResult<()> {
        self.evict_if_needed()?;

        let effective_ttl = ttl.or(self.default_ttl);

        let mut data = self
            .data
            .write()
            .map_err(|e| AppError::Storage(format!("Failed to acquire write lock: {}", e)))?;

        data.insert(key.to_string(), CacheValue::new(value, effective_ttl));
        Ok(())
    }

    async fn delete(&self, key: &str) -> AppResult<bool> {
        let mut data = self
            .data
            .write()
            .map_err(|e| AppError::Storage(format!("Failed to acquire write lock: {}", e)))?;

        Ok(data.remove(key).is_some())
    }

    async fn exists(&self, key: &str) -> AppResult<bool> {
        let data = self
            .data
            .read()
            .map_err(|e| AppError::Storage(format!("Failed to acquire read lock: {}", e)))?;

        Ok(data.get(key).map(|e| !e.is_expired()).unwrap_or(false))
    }

    async fn clear(&self) -> AppResult<()> {
        let mut data = self
            .data
            .write()
            .map_err(|e| AppError::Storage(format!("Failed to acquire write lock: {}", e)))?;

        data.clear();
        self.hits.store(0, Ordering::Relaxed);
        self.misses.store(0, Ordering::Relaxed);
        Ok(())
    }

    async fn stats(&self) -> AppResult<CacheStats> {
        // Clean up expired entries first
        self.evict_expired()?;

        let data = self
            .data
            .read()
            .map_err(|e| AppError::Storage(format!("Failed to acquire read lock: {}", e)))?;

        let size_bytes: u64 = data.values().map(|v| v.size as u64).sum();

        Ok(CacheStats {
            hits: self.hits.load(Ordering::Relaxed),
            misses: self.misses.load(Ordering::Relaxed),
            entries: data.len(),
            size_bytes: Some(size_bytes),
        })
    }

    async fn keys(&self, pattern: &str) -> AppResult<Vec<String>> {
        self.evict_expired()?;

        let data = self
            .data
            .read()
            .map_err(|e| AppError::Storage(format!("Failed to acquire read lock: {}", e)))?;

        Ok(data
            .iter()
            .filter(|(k, v)| !v.is_expired() && Self::matches_pattern(k, pattern))
            .map(|(k, _)| k.clone())
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_set_and_get() {
        let cache = InMemoryCache::new("test");
        let value = serde_json::json!({"name": "test"});

        cache.set("key1", value.clone(), None).await.unwrap();
        let result = cache.get("key1").await.unwrap();

        assert_eq!(result, Some(value));
    }

    #[tokio::test]
    async fn test_get_missing() {
        let cache = InMemoryCache::new("test");
        let result = cache.get("missing").await.unwrap();

        assert_eq!(result, None);
    }

    #[tokio::test]
    async fn test_delete() {
        let cache = InMemoryCache::new("test");
        let value = serde_json::json!({"name": "test"});

        cache.set("key1", value, None).await.unwrap();
        let deleted = cache.delete("key1").await.unwrap();

        assert!(deleted);
        assert_eq!(cache.get("key1").await.unwrap(), None);
    }

    #[tokio::test]
    async fn test_exists() {
        let cache = InMemoryCache::new("test");
        let value = serde_json::json!({"name": "test"});

        assert!(!cache.exists("key1").await.unwrap());
        cache.set("key1", value, None).await.unwrap();
        assert!(cache.exists("key1").await.unwrap());
    }

    #[tokio::test]
    async fn test_ttl_expiration() {
        let cache = InMemoryCache::new("test").with_ttl(None);
        let value = serde_json::json!({"name": "test"});

        // Set with very short TTL
        cache
            .set("key1", value, Some(Duration::from_millis(10)))
            .await
            .unwrap();

        // Should exist immediately
        assert!(cache.exists("key1").await.unwrap());

        // Wait for expiration
        tokio::time::sleep(Duration::from_millis(20)).await;

        // Should be expired
        assert!(!cache.exists("key1").await.unwrap());
        assert_eq!(cache.get("key1").await.unwrap(), None);
    }

    #[tokio::test]
    async fn test_clear() {
        let cache = InMemoryCache::new("test");

        for i in 0..5 {
            cache
                .set(&format!("key{}", i), serde_json::json!(i), None)
                .await
                .unwrap();
        }

        cache.clear().await.unwrap();
        let stats = cache.stats().await.unwrap();

        assert_eq!(stats.entries, 0);
    }

    #[tokio::test]
    async fn test_stats() {
        let cache = InMemoryCache::new("test");
        let value = serde_json::json!({"name": "test"});

        cache.set("key1", value.clone(), None).await.unwrap();
        cache.get("key1").await.unwrap(); // hit
        cache.get("key2").await.unwrap(); // miss

        let stats = cache.stats().await.unwrap();

        assert_eq!(stats.entries, 1);
        assert_eq!(stats.hits, 1);
        assert_eq!(stats.misses, 1);
    }

    #[tokio::test]
    async fn test_keys_pattern() {
        let cache = InMemoryCache::new("test");

        cache
            .set("user:1", serde_json::json!(1), None)
            .await
            .unwrap();
        cache
            .set("user:2", serde_json::json!(2), None)
            .await
            .unwrap();
        cache
            .set("post:1", serde_json::json!(3), None)
            .await
            .unwrap();

        let user_keys = cache.keys("user:*").await.unwrap();
        assert_eq!(user_keys.len(), 2);

        let all_keys = cache.keys("*").await.unwrap();
        assert_eq!(all_keys.len(), 3);
    }

    #[tokio::test]
    async fn test_max_entries_eviction() {
        let cache = InMemoryCache::new("test")
            .with_max_entries(3)
            .with_ttl(None);

        for i in 0..5 {
            cache
                .set(&format!("key{}", i), serde_json::json!(i), None)
                .await
                .unwrap();
        }

        let stats = cache.stats().await.unwrap();
        assert!(stats.entries <= 3);
    }

    #[test]
    fn test_pattern_matching() {
        assert!(InMemoryCache::matches_pattern("user:123", "user:*"));
        assert!(InMemoryCache::matches_pattern("user:123", "*"));
        assert!(!InMemoryCache::matches_pattern("post:123", "user:*"));
        assert!(InMemoryCache::matches_pattern("test", "test"));
        assert!(!InMemoryCache::matches_pattern("test", "other"));
    }
}
