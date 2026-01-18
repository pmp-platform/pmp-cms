use std::{sync::Arc, time::Duration};

use async_trait::async_trait;
use uuid::Uuid;

use crate::{
    error::AppResult,
    storage::{QueryParams, Storage},
};

use super::traits::{Cache, CacheKey};

/// Storage wrapper that caches read operations
pub struct CachedStorage {
    id: String,
    storage: Arc<dyn Storage>,
    cache: Arc<dyn Cache>,
    ttl: Option<Duration>,
    tenant_id: String,
}

impl CachedStorage {
    pub fn new(
        storage: Arc<dyn Storage>,
        cache: Arc<dyn Cache>,
        tenant_id: impl Into<String>,
    ) -> Self {
        Self {
            id: format!("cached-{}", storage.id()),
            storage,
            cache,
            ttl: Some(Duration::from_secs(300)),
            tenant_id: tenant_id.into(),
        }
    }

    pub fn with_ttl(mut self, ttl: Option<Duration>) -> Self {
        self.ttl = ttl;
        self
    }

    fn cache_key(&self, collection: &str, id: Uuid) -> String {
        CacheKey::model(&self.tenant_id, collection, &id.to_string())
    }

    /// Invalidate all cached entries for a collection.
    /// Currently unused since we don't cache lists, but available for future use.
    #[allow(dead_code)]
    async fn invalidate_collection(&self, collection: &str) -> AppResult<()> {
        let pattern = CacheKey::model_pattern(&self.tenant_id, collection);
        let keys = self.cache.keys(&pattern).await?;

        for key in keys {
            self.cache.delete(&key).await?;
        }
        Ok(())
    }
}

#[async_trait]
impl Storage for CachedStorage {
    fn id(&self) -> &str {
        &self.id
    }

    fn storage_type(&self) -> &str {
        "cached"
    }

    async fn health_check(&self) -> AppResult<bool> {
        let storage_ok = self.storage.health_check().await?;
        let cache_ok = self.cache.health_check().await?;
        Ok(storage_ok && cache_ok)
    }

    async fn create(
        &self,
        collection: &str,
        id: Uuid,
        data: serde_json::Value,
    ) -> AppResult<()> {
        // Create in storage first
        self.storage.create(collection, id, data.clone()).await?;

        // Cache the new record
        let key = self.cache_key(collection, id);
        self.cache.set(&key, data, self.ttl).await?;

        // Note: We don't invalidate list caches on create since we don't cache lists
        Ok(())
    }

    async fn read(&self, collection: &str, id: Uuid) -> AppResult<Option<serde_json::Value>> {
        let key = self.cache_key(collection, id);

        // Try cache first
        if let Some(cached) = self.cache.get(&key).await? {
            return Ok(Some(cached));
        }

        // Cache miss - read from storage
        let result = self.storage.read(collection, id).await?;

        // Cache the result if found
        if let Some(ref data) = result {
            self.cache.set(&key, data.clone(), self.ttl).await?;
        }

        Ok(result)
    }

    async fn update(
        &self,
        collection: &str,
        id: Uuid,
        data: serde_json::Value,
    ) -> AppResult<()> {
        // Update in storage first
        self.storage.update(collection, id, data.clone()).await?;

        // Update cache with new data
        let key = self.cache_key(collection, id);
        self.cache.set(&key, data, self.ttl).await?;

        Ok(())
    }

    async fn delete(&self, collection: &str, id: Uuid) -> AppResult<bool> {
        // Delete from storage first
        let deleted = self.storage.delete(collection, id).await?;

        // Remove from cache
        let key = self.cache_key(collection, id);
        self.cache.delete(&key).await?;

        Ok(deleted)
    }

    async fn list(
        &self,
        collection: &str,
        params: &QueryParams,
    ) -> AppResult<Vec<serde_json::Value>> {
        // For list operations, we go directly to storage
        // Caching lists is complex due to filtering/pagination
        // Individual records will be cached on subsequent reads
        self.storage.list(collection, params).await
    }

    async fn count(&self, collection: &str, params: &QueryParams) -> AppResult<usize> {
        // Count operations go directly to storage
        self.storage.count(collection, params).await
    }

    async fn exists(&self, collection: &str, id: Uuid) -> AppResult<bool> {
        let key = self.cache_key(collection, id);

        // Check cache first
        if self.cache.exists(&key).await? {
            return Ok(true);
        }

        // Check storage
        self.storage.exists(collection, id).await
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{cache::InMemoryCache, storage::InMemoryStorage};

    #[tokio::test]
    async fn test_cached_read() {
        let storage = Arc::new(InMemoryStorage::new("test-storage"));
        let cache = Arc::new(InMemoryCache::new("test-cache"));
        let cached = CachedStorage::new(storage.clone(), cache.clone(), "tenant1");

        let id = Uuid::new_v4();
        let data = serde_json::json!({"name": "test"});

        // Create directly in storage
        storage.create("items", id, data.clone()).await.unwrap();

        // First read should cache
        let result = cached.read("items", id).await.unwrap();
        assert_eq!(result, Some(data.clone()));

        // Verify it's in cache
        let key = cached.cache_key("items", id);
        assert!(cache.exists(&key).await.unwrap());

        // Second read should come from cache
        let result2 = cached.read("items", id).await.unwrap();
        assert_eq!(result2, Some(data));
    }

    #[tokio::test]
    async fn test_cached_create() {
        let storage = Arc::new(InMemoryStorage::new("test-storage"));
        let cache = Arc::new(InMemoryCache::new("test-cache"));
        let cached = CachedStorage::new(storage.clone(), cache.clone(), "tenant1");

        let id = Uuid::new_v4();
        let data = serde_json::json!({"name": "test"});

        // Create through cached storage
        cached.create("items", id, data.clone()).await.unwrap();

        // Should be in both storage and cache
        assert!(storage.exists("items", id).await.unwrap());

        let key = cached.cache_key("items", id);
        assert!(cache.exists(&key).await.unwrap());
    }

    #[tokio::test]
    async fn test_cached_update() {
        let storage = Arc::new(InMemoryStorage::new("test-storage"));
        let cache = Arc::new(InMemoryCache::new("test-cache"));
        let cached = CachedStorage::new(storage.clone(), cache.clone(), "tenant1");

        let id = Uuid::new_v4();
        let data = serde_json::json!({"name": "test"});
        let updated_data = serde_json::json!({"name": "updated"});

        // Create and update
        cached.create("items", id, data).await.unwrap();
        cached.update("items", id, updated_data.clone()).await.unwrap();

        // Read should return updated data
        let result = cached.read("items", id).await.unwrap();
        assert_eq!(result, Some(updated_data));
    }

    #[tokio::test]
    async fn test_cached_delete() {
        let storage = Arc::new(InMemoryStorage::new("test-storage"));
        let cache = Arc::new(InMemoryCache::new("test-cache"));
        let cached = CachedStorage::new(storage.clone(), cache.clone(), "tenant1");

        let id = Uuid::new_v4();
        let data = serde_json::json!({"name": "test"});

        // Create and delete
        cached.create("items", id, data).await.unwrap();
        cached.delete("items", id).await.unwrap();

        // Should be gone from both storage and cache
        assert!(!storage.exists("items", id).await.unwrap());

        let key = cached.cache_key("items", id);
        assert!(!cache.exists(&key).await.unwrap());
    }

    #[tokio::test]
    async fn test_health_check() {
        let storage = Arc::new(InMemoryStorage::new("test-storage"));
        let cache = Arc::new(InMemoryCache::new("test-cache"));
        let cached = CachedStorage::new(storage, cache, "tenant1");

        assert!(cached.health_check().await.unwrap());
    }
}
