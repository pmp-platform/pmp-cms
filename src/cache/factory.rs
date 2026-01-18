use std::sync::Arc;

use crate::error::{AppError, AppResult};

use super::{
    config::{CacheConfig, CacheType},
    filesystem::FilesystemCache,
    memory::InMemoryCache,
    traits::Cache,
};

/// Factory for creating cache instances from configuration
pub struct CacheFactory;

impl CacheFactory {
    /// Create a cache instance from configuration
    pub async fn create(config: &CacheConfig) -> AppResult<Arc<dyn Cache>> {
        match config.cache_type {
            CacheType::Memory => Ok(Arc::new(Self::create_memory_cache(config))),
            CacheType::Filesystem => Ok(Arc::new(Self::create_filesystem_cache(config).await?)),
            CacheType::Redis => Self::create_redis_cache(config).await,
        }
    }

    fn create_memory_cache(config: &CacheConfig) -> InMemoryCache {
        let mut cache = InMemoryCache::new(&config.id);

        if config.default_ttl_secs > 0 {
            cache = cache.with_ttl(Some(std::time::Duration::from_secs(
                config.default_ttl_secs,
            )));
        } else {
            cache = cache.with_ttl(None);
        }

        if config.max_entries > 0 {
            cache = cache.with_max_entries(config.max_entries);
        }

        cache
    }

    async fn create_filesystem_cache(config: &CacheConfig) -> AppResult<FilesystemCache> {
        let path = config.connection.as_ref().ok_or_else(|| {
            AppError::Validation("Filesystem cache requires a path in 'connection'".to_string())
        })?;

        let mut cache = FilesystemCache::new(&config.id, path).await?;

        if config.default_ttl_secs > 0 {
            cache = cache.with_ttl(Some(std::time::Duration::from_secs(
                config.default_ttl_secs,
            )));
        } else {
            cache = cache.with_ttl(None);
        }

        Ok(cache)
    }

    async fn create_redis_cache(config: &CacheConfig) -> AppResult<Arc<dyn Cache>> {
        #[cfg(feature = "redis")]
        {
            use super::redis::RedisCache;

            let url = config.connection.as_ref().ok_or_else(|| {
                AppError::Validation("Redis cache requires a URL in 'connection'".to_string())
            })?;

            let cache = RedisCache::new(&config.id, url).await?;
            Ok(Arc::new(cache))
        }

        #[cfg(not(feature = "redis"))]
        {
            let _ = config;
            Err(AppError::Validation(
                "Redis cache support not enabled. Compile with 'redis' feature.".to_string(),
            ))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_create_memory_cache() {
        let config = CacheConfig::new_memory("test-mem")
            .with_ttl(600)
            .with_max_entries(1000);

        let cache = CacheFactory::create(&config).await.unwrap();

        assert_eq!(cache.id(), "test-mem");
        assert_eq!(cache.cache_type(), "memory");
    }

    #[tokio::test]
    async fn test_create_filesystem_cache() {
        let temp_dir = tempfile::TempDir::new().unwrap();
        let config = CacheConfig::new_filesystem(
            "test-fs",
            temp_dir.path().to_str().unwrap(),
        );

        let cache = CacheFactory::create(&config).await.unwrap();

        assert_eq!(cache.id(), "test-fs");
        assert_eq!(cache.cache_type(), "filesystem");
    }

    #[tokio::test]
    async fn test_create_redis_cache_without_feature() {
        let config = CacheConfig::new_redis("test-redis", "redis://localhost:6379");

        #[cfg(not(feature = "redis"))]
        {
            let result = CacheFactory::create(&config).await;
            assert!(result.is_err());
        }
    }
}
