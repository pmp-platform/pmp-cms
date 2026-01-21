pub mod api;
pub mod backup;
pub mod cache;
pub mod config;
pub mod domain;
pub mod error;
pub mod import;
pub mod job;
pub mod scheduler;
pub mod schema;
pub mod storage;
pub mod validation;
pub mod view_scheduler;

use std::sync::Arc;
use std::time::SystemTime;

use cache::{Cache, CacheRegistry};
use error::AppResult;
use storage::{Storage, StorageAware, StorageResolver};

pub struct AppState {
    pub storage: StorageResolver,
    pub cache: Option<CacheRegistry>,
    pub config: config::Config,
    pub start_time: SystemTime,
}

impl AppState {
    pub fn new(storage: StorageResolver, config: config::Config) -> Self {
        Self {
            storage,
            cache: None,
            config,
            start_time: SystemTime::now(),
        }
    }

    pub fn with_cache(mut self, cache: CacheRegistry) -> Self {
        self.cache = Some(cache);
        self
    }

    /// Get storage for a model that implements StorageAware
    pub fn storage_for<T: StorageAware>(&self, model: &T) -> AppResult<Arc<dyn Storage>> {
        self.storage.for_model(model)
    }

    /// Get storage by ID or default
    pub fn resolve_storage(&self, storage_id: Option<&str>) -> AppResult<Arc<dyn Storage>> {
        self.storage.resolve(storage_id)
    }

    /// Get the default storage
    pub fn default_storage(&self) -> AppResult<Arc<dyn Storage>> {
        self.storage.default_storage()
    }

    /// Get the default cache (if configured)
    pub fn default_cache(&self) -> Option<Arc<dyn Cache>> {
        self.cache.as_ref().and_then(|c| c.default_cache().ok())
    }

    /// Get cache by ID or default
    pub fn resolve_cache(&self, cache_id: Option<&str>) -> Option<Arc<dyn Cache>> {
        self.cache.as_ref().and_then(|c| c.get_or_default(cache_id).ok())
    }

    /// Get cache registry reference
    pub fn cache_registry(&self) -> Option<&CacheRegistry> {
        self.cache.as_ref()
    }
}
