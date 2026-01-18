use std::collections::HashMap;
use std::sync::Arc;

use axum::{
    extract::{Path, State},
    Json,
};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::cache::CacheStats;
use crate::error::{AppError, AppResult};
use crate::AppState;

/// Cache information response
#[derive(Debug, Serialize, ToSchema)]
pub struct CacheInfoResponse {
    pub id: String,
    pub cache_type: String,
    pub is_default: bool,
    pub healthy: bool,
}

/// List all registered caches response
#[derive(Debug, Serialize, ToSchema)]
pub struct CacheListResponse {
    pub default_cache: Option<String>,
    pub caches: Vec<CacheInfoResponse>,
}

/// Cache health check response
#[derive(Debug, Serialize, ToSchema)]
pub struct CacheHealthResponse {
    pub all_healthy: bool,
    pub caches: HashMap<String, bool>,
}

/// Cache statistics response
#[derive(Debug, Serialize, ToSchema)]
pub struct CacheStatsResponse {
    pub id: String,
    pub hits: u64,
    pub misses: u64,
    pub hit_rate: f64,
    pub entries: usize,
    pub size_bytes: Option<u64>,
}

/// All caches statistics response
#[derive(Debug, Serialize, ToSchema)]
pub struct AllCacheStatsResponse {
    pub caches: Vec<CacheStatsResponse>,
}

/// Cache clear response
#[derive(Debug, Serialize, ToSchema)]
pub struct CacheClearResponse {
    pub success: bool,
    pub message: String,
}

/// Request to clear a specific cache or pattern
#[derive(Debug, Deserialize, ToSchema)]
pub struct CacheClearRequest {
    /// Optional cache ID (clears default if not specified)
    pub cache_id: Option<String>,
    /// Optional key pattern to clear (clears all if not specified)
    pub pattern: Option<String>,
}

/// List all registered caches
#[utoipa::path(
    get,
    path = "/api/v1/caches",
    responses(
        (status = 200, description = "List of caches", body = CacheListResponse)
    ),
    tag = "Caches"
)]
pub async fn list_caches(
    State(state): State<Arc<AppState>>,
) -> AppResult<Json<CacheListResponse>> {
    let registry = state
        .cache
        .as_ref()
        .ok_or_else(|| AppError::Storage("No cache configured".to_string()))?;

    let cache_infos = registry.list_caches();
    let mut caches = Vec::with_capacity(cache_infos.len());

    for info in cache_infos {
        if let Ok(cache) = registry.get(&info.id) {
            let healthy = cache.health_check().await.unwrap_or(false);
            caches.push(CacheInfoResponse {
                id: info.id,
                cache_type: info.cache_type,
                is_default: info.is_default,
                healthy,
            });
        }
    }

    let default_cache = registry.default_cache().ok().map(|c| c.id().to_string());

    Ok(Json(CacheListResponse {
        default_cache,
        caches,
    }))
}

/// Check health of all caches
#[utoipa::path(
    get,
    path = "/api/v1/caches/health",
    responses(
        (status = 200, description = "Cache health status", body = CacheHealthResponse)
    ),
    tag = "Caches"
)]
pub async fn cache_health(
    State(state): State<Arc<AppState>>,
) -> AppResult<Json<CacheHealthResponse>> {
    let registry = state
        .cache
        .as_ref()
        .ok_or_else(|| AppError::Storage("No cache configured".to_string()))?;

    let health_results = registry.health_check_all().await;
    let all_healthy = health_results.values().all(|&v| v);

    Ok(Json(CacheHealthResponse {
        all_healthy,
        caches: health_results,
    }))
}

/// Get statistics for all caches
#[utoipa::path(
    get,
    path = "/api/v1/caches/stats",
    responses(
        (status = 200, description = "Cache statistics", body = AllCacheStatsResponse)
    ),
    tag = "Caches"
)]
pub async fn cache_stats(
    State(state): State<Arc<AppState>>,
) -> AppResult<Json<AllCacheStatsResponse>> {
    let registry = state
        .cache
        .as_ref()
        .ok_or_else(|| AppError::Storage("No cache configured".to_string()))?;

    let stats_map = registry.stats_all().await;
    let caches: Vec<CacheStatsResponse> = stats_map
        .into_iter()
        .map(|(id, stats)| stats_to_response(id, stats))
        .collect();

    Ok(Json(AllCacheStatsResponse { caches }))
}

/// Get a specific cache by ID
#[utoipa::path(
    get,
    path = "/api/v1/caches/{cache_id}",
    params(
        ("cache_id" = String, Path, description = "Cache ID")
    ),
    responses(
        (status = 200, description = "Cache info", body = CacheInfoResponse),
        (status = 404, description = "Cache not found")
    ),
    tag = "Caches"
)]
pub async fn get_cache(
    State(state): State<Arc<AppState>>,
    Path(cache_id): Path<String>,
) -> AppResult<Json<CacheInfoResponse>> {
    let registry = state
        .cache
        .as_ref()
        .ok_or_else(|| AppError::Storage("No cache configured".to_string()))?;

    let cache = registry.get(&cache_id)?;
    let healthy = cache.health_check().await.unwrap_or(false);
    let is_default = registry
        .default_cache()
        .ok()
        .map(|c| c.id() == cache_id)
        .unwrap_or(false);

    Ok(Json(CacheInfoResponse {
        id: cache.id().to_string(),
        cache_type: cache.cache_type().to_string(),
        is_default,
        healthy,
    }))
}

/// Get statistics for a specific cache
#[utoipa::path(
    get,
    path = "/api/v1/caches/{cache_id}/stats",
    params(
        ("cache_id" = String, Path, description = "Cache ID")
    ),
    responses(
        (status = 200, description = "Cache statistics", body = CacheStatsResponse),
        (status = 404, description = "Cache not found")
    ),
    tag = "Caches"
)]
pub async fn get_cache_stats(
    State(state): State<Arc<AppState>>,
    Path(cache_id): Path<String>,
) -> AppResult<Json<CacheStatsResponse>> {
    let registry = state
        .cache
        .as_ref()
        .ok_or_else(|| AppError::Storage("No cache configured".to_string()))?;

    let cache = registry.get(&cache_id)?;
    let stats = cache.stats().await?;

    Ok(Json(stats_to_response(cache_id, stats)))
}

/// Clear caches
#[utoipa::path(
    post,
    path = "/api/v1/caches/clear",
    request_body = CacheClearRequest,
    responses(
        (status = 200, description = "Cache cleared", body = CacheClearResponse)
    ),
    tag = "Caches"
)]
pub async fn clear_cache(
    State(state): State<Arc<AppState>>,
    Json(request): Json<CacheClearRequest>,
) -> AppResult<Json<CacheClearResponse>> {
    let registry = state
        .cache
        .as_ref()
        .ok_or_else(|| AppError::Storage("No cache configured".to_string()))?;

    match &request.cache_id {
        Some(cache_id) => {
            let cache = registry.get(cache_id)?;

            match &request.pattern {
                Some(pattern) => {
                    let keys = cache.keys(pattern).await?;
                    let count = keys.len();

                    for key in keys {
                        cache.delete(&key).await?;
                    }
                    Ok(Json(CacheClearResponse {
                        success: true,
                        message: format!(
                            "Cleared {} entries matching '{}' from cache '{}'",
                            count, pattern, cache_id
                        ),
                    }))
                }
                None => {
                    cache.clear().await?;
                    Ok(Json(CacheClearResponse {
                        success: true,
                        message: format!("Cleared all entries from cache '{}'", cache_id),
                    }))
                }
            }
        }
        None => {
            registry.clear_all().await?;
            Ok(Json(CacheClearResponse {
                success: true,
                message: "Cleared all caches".to_string(),
            }))
        }
    }
}

fn stats_to_response(id: String, stats: CacheStats) -> CacheStatsResponse {
    CacheStatsResponse {
        id,
        hits: stats.hits,
        misses: stats.misses,
        hit_rate: stats.hit_rate(),
        entries: stats.entries,
        size_bytes: stats.size_bytes,
    }
}
