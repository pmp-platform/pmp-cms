use std::{collections::HashMap, sync::Arc};

use crate::error::{AppError, AppResult};

use super::traits::{Cache, CacheStats};

/// Registry for managing multiple cache backends
pub struct CacheRegistry {
    caches: HashMap<String, Arc<dyn Cache>>,
    default_cache_id: Option<String>,
}

impl CacheRegistry {
    pub fn new() -> Self {
        Self {
            caches: HashMap::new(),
            default_cache_id: None,
        }
    }

    /// Register a cache backend
    pub fn register(&mut self, cache: Arc<dyn Cache>) {
        let id = cache.id().to_string();

        if self.default_cache_id.is_none() {
            self.default_cache_id = Some(id.clone());
        }
        self.caches.insert(id, cache);
    }

    /// Set the default cache
    pub fn set_default(&mut self, cache_id: &str) -> AppResult<()> {
        if !self.caches.contains_key(cache_id) {
            return Err(AppError::NotFound(format!(
                "Cache '{}' not found",
                cache_id
            )));
        }
        self.default_cache_id = Some(cache_id.to_string());
        Ok(())
    }

    /// Get a cache by ID
    pub fn get(&self, cache_id: &str) -> AppResult<Arc<dyn Cache>> {
        self.caches
            .get(cache_id)
            .cloned()
            .ok_or_else(|| AppError::NotFound(format!("Cache '{}' not found", cache_id)))
    }

    /// Get the default cache
    pub fn default_cache(&self) -> AppResult<Arc<dyn Cache>> {
        let id = self
            .default_cache_id
            .as_ref()
            .ok_or_else(|| AppError::Storage("No default cache configured".to_string()))?;

        self.get(id)
    }

    /// Get cache by ID or default if None
    pub fn get_or_default(&self, cache_id: Option<&str>) -> AppResult<Arc<dyn Cache>> {
        match cache_id {
            Some(id) => self.get(id),
            None => self.default_cache(),
        }
    }

    /// Check if any caches are registered
    pub fn is_empty(&self) -> bool {
        self.caches.is_empty()
    }

    /// List all registered cache IDs
    pub fn list_cache_ids(&self) -> Vec<&str> {
        self.caches.keys().map(|s| s.as_str()).collect()
    }

    /// Get cache info (id, type, name) for all caches
    pub fn list_caches(&self) -> Vec<CacheInfo> {
        self.caches
            .values()
            .map(|c| CacheInfo {
                id: c.id().to_string(),
                cache_type: c.cache_type().to_string(),
                is_default: self.default_cache_id.as_deref() == Some(c.id()),
            })
            .collect()
    }

    /// Check health of all caches
    pub async fn health_check_all(&self) -> HashMap<String, bool> {
        let mut results = HashMap::new();

        for (id, cache) in &self.caches {
            let healthy = cache.health_check().await.unwrap_or(false);
            results.insert(id.clone(), healthy);
        }

        results
    }

    /// Get statistics from all caches
    pub async fn stats_all(&self) -> HashMap<String, CacheStats> {
        let mut results = HashMap::new();

        for (id, cache) in &self.caches {
            if let Ok(stats) = cache.stats().await {
                results.insert(id.clone(), stats);
            }
        }

        results
    }

    /// Clear all caches
    pub async fn clear_all(&self) -> AppResult<()> {
        for cache in self.caches.values() {
            cache.clear().await?;
        }
        Ok(())
    }
}

impl Default for CacheRegistry {
    fn default() -> Self {
        Self::new()
    }
}

/// Cache info for listing
#[derive(Debug, Clone, serde::Serialize)]
pub struct CacheInfo {
    pub id: String,
    pub cache_type: String,
    pub is_default: bool,
}
