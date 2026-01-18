#![cfg(feature = "redis")]

use std::{
    sync::atomic::{AtomicU64, Ordering},
    time::Duration,
};

use async_trait::async_trait;
use redis::{aio::MultiplexedConnection, AsyncCommands, Client};

use crate::error::{AppError, AppResult};

use super::traits::{Cache, CacheStats};

/// Redis-based cache implementation
pub struct RedisCache {
    id: String,
    client: Client,
    connection: tokio::sync::RwLock<Option<MultiplexedConnection>>,
    default_ttl: Option<Duration>,
    key_prefix: String,
    hits: AtomicU64,
    misses: AtomicU64,
}

impl RedisCache {
    pub async fn new(id: impl Into<String>, url: &str) -> AppResult<Self> {
        let id = id.into();
        let client = Client::open(url).map_err(|e| {
            AppError::Storage(format!("Failed to create Redis client: {}", e))
        })?;

        let conn = client.get_multiplexed_async_connection().await.map_err(|e| {
            AppError::Storage(format!("Failed to connect to Redis: {}", e))
        })?;

        Ok(Self {
            id: id.clone(),
            client,
            connection: tokio::sync::RwLock::new(Some(conn)),
            default_ttl: Some(Duration::from_secs(300)),
            key_prefix: format!("cache:{}:", id),
            hits: AtomicU64::new(0),
            misses: AtomicU64::new(0),
        })
    }

    pub fn with_ttl(mut self, ttl: Option<Duration>) -> Self {
        self.default_ttl = ttl;
        self
    }

    pub fn with_prefix(mut self, prefix: impl Into<String>) -> Self {
        self.key_prefix = prefix.into();
        self
    }

    async fn get_connection(&self) -> AppResult<MultiplexedConnection> {
        let guard = self.connection.read().await;

        if let Some(conn) = guard.as_ref() {
            return Ok(conn.clone());
        }
        drop(guard);

        // Try to reconnect
        let mut guard = self.connection.write().await;

        if guard.is_some() {
            return Ok(guard.as_ref().unwrap().clone());
        }

        let conn = self.client.get_multiplexed_async_connection().await.map_err(|e| {
            AppError::Storage(format!("Failed to reconnect to Redis: {}", e))
        })?;

        *guard = Some(conn.clone());
        Ok(conn)
    }

    fn prefixed_key(&self, key: &str) -> String {
        format!("{}{}", self.key_prefix, key)
    }
}

#[async_trait]
impl Cache for RedisCache {
    fn id(&self) -> &str {
        &self.id
    }

    fn cache_type(&self) -> &str {
        "redis"
    }

    async fn health_check(&self) -> AppResult<bool> {
        let mut conn = self.get_connection().await?;
        let result: Result<String, _> = redis::cmd("PING").query_async(&mut conn).await;
        Ok(result.is_ok())
    }

    async fn get(&self, key: &str) -> AppResult<Option<serde_json::Value>> {
        let mut conn = self.get_connection().await?;
        let prefixed = self.prefixed_key(key);

        let result: Option<String> = conn.get(&prefixed).await.map_err(|e| {
            AppError::Storage(format!("Redis GET failed: {}", e))
        })?;

        match result {
            Some(data) => {
                self.hits.fetch_add(1, Ordering::Relaxed);
                let value: serde_json::Value = serde_json::from_str(&data).map_err(|e| {
                    AppError::Storage(format!("Failed to parse cached value: {}", e))
                })?;
                Ok(Some(value))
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
        let mut conn = self.get_connection().await?;
        let prefixed = self.prefixed_key(key);

        let data = serde_json::to_string(&value).map_err(|e| {
            AppError::Storage(format!("Failed to serialize value: {}", e))
        })?;

        let effective_ttl = ttl.or(self.default_ttl);

        match effective_ttl {
            Some(ttl) => {
                conn.set_ex(&prefixed, &data, ttl.as_secs())
                    .await
                    .map_err(|e| AppError::Storage(format!("Redis SETEX failed: {}", e)))?;
            }
            None => {
                conn.set(&prefixed, &data)
                    .await
                    .map_err(|e| AppError::Storage(format!("Redis SET failed: {}", e)))?;
            }
        }

        Ok(())
    }

    async fn delete(&self, key: &str) -> AppResult<bool> {
        let mut conn = self.get_connection().await?;
        let prefixed = self.prefixed_key(key);

        let deleted: i32 = conn.del(&prefixed).await.map_err(|e| {
            AppError::Storage(format!("Redis DEL failed: {}", e))
        })?;

        Ok(deleted > 0)
    }

    async fn exists(&self, key: &str) -> AppResult<bool> {
        let mut conn = self.get_connection().await?;
        let prefixed = self.prefixed_key(key);

        let exists: bool = conn.exists(&prefixed).await.map_err(|e| {
            AppError::Storage(format!("Redis EXISTS failed: {}", e))
        })?;

        Ok(exists)
    }

    async fn clear(&self) -> AppResult<()> {
        let mut conn = self.get_connection().await?;
        let pattern = format!("{}*", self.key_prefix);

        // Use SCAN to find all keys with our prefix
        let keys: Vec<String> = redis::cmd("KEYS")
            .arg(&pattern)
            .query_async(&mut conn)
            .await
            .map_err(|e| AppError::Storage(format!("Redis KEYS failed: {}", e)))?;

        if !keys.is_empty() {
            conn.del::<_, ()>(keys).await.map_err(|e| {
                AppError::Storage(format!("Redis DEL failed: {}", e))
            })?;
        }

        self.hits.store(0, Ordering::Relaxed);
        self.misses.store(0, Ordering::Relaxed);
        Ok(())
    }

    async fn stats(&self) -> AppResult<CacheStats> {
        let mut conn = self.get_connection().await?;
        let pattern = format!("{}*", self.key_prefix);

        // Count keys with our prefix
        let keys: Vec<String> = redis::cmd("KEYS")
            .arg(&pattern)
            .query_async(&mut conn)
            .await
            .map_err(|e| AppError::Storage(format!("Redis KEYS failed: {}", e)))?;

        Ok(CacheStats {
            hits: self.hits.load(Ordering::Relaxed),
            misses: self.misses.load(Ordering::Relaxed),
            entries: keys.len(),
            size_bytes: None, // Redis doesn't easily provide this
        })
    }

    async fn keys(&self, pattern: &str) -> AppResult<Vec<String>> {
        let mut conn = self.get_connection().await?;
        let full_pattern = format!("{}{}", self.key_prefix, pattern);

        let keys: Vec<String> = redis::cmd("KEYS")
            .arg(&full_pattern)
            .query_async(&mut conn)
            .await
            .map_err(|e| AppError::Storage(format!("Redis KEYS failed: {}", e)))?;

        // Remove prefix from keys
        let prefix_len = self.key_prefix.len();
        Ok(keys.into_iter().map(|k| k[prefix_len..].to_string()).collect())
    }
}

#[cfg(test)]
mod tests {
    // Redis tests require a running Redis instance
    // Run with: cargo test --features redis -- --ignored

    use super::*;

    #[tokio::test]
    #[ignore = "Requires running Redis instance"]
    async fn test_redis_set_get() {
        let cache = RedisCache::new("test", "redis://localhost:6379")
            .await
            .unwrap();

        let value = serde_json::json!({"name": "test"});
        cache.set("key1", value.clone(), None).await.unwrap();

        let result = cache.get("key1").await.unwrap();
        assert_eq!(result, Some(value));

        cache.delete("key1").await.unwrap();
    }

    #[tokio::test]
    #[ignore = "Requires running Redis instance"]
    async fn test_redis_ttl() {
        let cache = RedisCache::new("test", "redis://localhost:6379")
            .await
            .unwrap()
            .with_ttl(None);

        let value = serde_json::json!({"name": "test"});
        cache
            .set("ttl_test", value, Some(Duration::from_secs(1)))
            .await
            .unwrap();

        assert!(cache.exists("ttl_test").await.unwrap());

        tokio::time::sleep(Duration::from_secs(2)).await;

        assert!(!cache.exists("ttl_test").await.unwrap());
    }
}
