use std::sync::Arc;

use axum::{extract::State, Json};
use serde::Serialize;

use crate::error::AppResult;
use crate::storage::{PoolStats, PostgresStorage};
use crate::AppState;

/// Application statistics response
#[derive(Debug, Serialize)]
pub struct AppStatsResponse {
    pub version: String,
    pub uptime_secs: u64,
    pub storage: StorageStats,
    pub cache: CacheStats,
}

/// Storage statistics
#[derive(Debug, Serialize)]
pub struct StorageStats {
    pub default_storage: Option<String>,
    pub backends: Vec<StorageBackendStats>,
}

/// Individual storage backend stats
#[derive(Debug, Serialize)]
pub struct StorageBackendStats {
    pub id: String,
    pub storage_type: String,
    pub healthy: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pool: Option<PoolStats>,
}

/// Cache statistics
#[derive(Debug, Serialize)]
pub struct CacheStats {
    pub default_cache: Option<String>,
    pub backends: Vec<CacheBackendStats>,
}

/// Individual cache backend stats
#[derive(Debug, Serialize)]
pub struct CacheBackendStats {
    pub id: String,
    pub cache_type: String,
    pub healthy: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entries: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hits: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub misses: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hit_rate: Option<f64>,
}

/// Get comprehensive application statistics
pub async fn app_stats(State(state): State<Arc<AppState>>) -> AppResult<Json<AppStatsResponse>> {
    let uptime = state
        .start_time
        .elapsed()
        .map(|d| d.as_secs())
        .unwrap_or(0);

    // Collect storage stats
    let storage_registry = state.storage.registry();
    let storage_ids = storage_registry.list_storage_ids();
    let mut storage_backends = Vec::with_capacity(storage_ids.len());

    for id in storage_ids {
        if let Ok(storage) = storage_registry.get(id) {
            let healthy = storage.health_check().await.unwrap_or(false);
            let storage_type = storage.storage_type().to_string();

            // Try to get pool stats if it's a PostgreSQL storage
            let pool = if storage_type == "postgres" {
                storage
                    .as_any()
                    .downcast_ref::<PostgresStorage>()
                    .map(|pg| pg.pool_stats())
            } else {
                None
            };

            storage_backends.push(StorageBackendStats {
                id: id.to_string(),
                storage_type,
                healthy,
                pool,
            });
        }
    }

    let default_storage = state
        .storage
        .default_storage()
        .ok()
        .map(|s| s.id().to_string());

    // Collect cache stats
    let mut cache_backends = Vec::new();
    let mut default_cache = None;

    if let Some(cache_registry) = state.cache_registry() {
        let cache_ids = cache_registry.list_cache_ids();
        cache_backends.reserve(cache_ids.len());

        for id in cache_ids {
            if let Ok(cache) = cache_registry.get(id) {
                let healthy = cache.health_check().await.unwrap_or(false);
                let stats = cache.stats().await.ok();

                cache_backends.push(CacheBackendStats {
                    id: id.to_string(),
                    cache_type: cache.cache_type().to_string(),
                    healthy,
                    entries: stats.as_ref().map(|s| s.entries as u64),
                    hits: stats.as_ref().map(|s| s.hits),
                    misses: stats.as_ref().map(|s| s.misses),
                    hit_rate: stats.as_ref().map(|s| s.hit_rate()),
                });
            }
        }

        default_cache = cache_registry.default_cache().ok().map(|c| c.id().to_string());
    }

    Ok(Json(AppStatsResponse {
        version: env!("CARGO_PKG_VERSION").to_string(),
        uptime_secs: uptime,
        storage: StorageStats {
            default_storage,
            backends: storage_backends,
        },
        cache: CacheStats {
            default_cache,
            backends: cache_backends,
        },
    }))
}
