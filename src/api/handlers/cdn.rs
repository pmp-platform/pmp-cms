//! CDN cache invalidation handler.

use std::sync::Arc;

use axum::{extract::State, Json};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::{error::AppResult, AppState};

/// Request to invalidate CDN cache keys
#[derive(Debug, Deserialize, ToSchema)]
pub struct InvalidateCacheRequest {
    /// Cache keys to invalidate
    /// Format: ["tenant:demo", "entities:all", "entity:uuid"]
    pub keys: Vec<String>,
    /// Whether to also clear internal cache
    #[serde(default = "default_clear_internal")]
    pub clear_internal: bool,
}

fn default_clear_internal() -> bool {
    true
}

/// Response from cache invalidation
#[derive(Debug, Serialize, ToSchema)]
pub struct InvalidateCacheResponse {
    /// Keys that were invalidated
    pub invalidated_keys: Vec<String>,
    /// Number of internal cache entries cleared
    pub internal_entries_cleared: usize,
    /// Surrogate-Key header value for CDN purge
    pub surrogate_key: String,
    /// Cache-Tag header value for CDN purge
    pub cache_tag: String,
}

/// Invalidate CDN cache keys
///
/// This endpoint clears internal cache entries and returns the cache keys
/// formatted for CDN purge APIs. The actual CDN purge must be performed
/// by the client using the returned keys.
///
/// **Fastly purge example:**
/// ```bash
/// curl -X POST https://api.fastly.com/service/{service_id}/purge \
///   -H "Fastly-Key: {api_key}" \
///   -H "Surrogate-Key: {surrogate_key}"
/// ```
///
/// **CloudFlare purge example:**
/// ```bash
/// curl -X POST https://api.cloudflare.com/client/v4/zones/{zone_id}/purge_cache \
///   -H "Authorization: Bearer {token}" \
///   -d '{"tags": ["tenant:demo", "entities:all"]}'
/// ```
pub async fn invalidate_cdn_cache(
    State(state): State<Arc<AppState>>,
    Json(req): Json<InvalidateCacheRequest>,
) -> AppResult<Json<InvalidateCacheResponse>> {
    let mut internal_entries_cleared = 0;

    // Clear internal cache entries if requested
    if req.clear_internal {
        internal_entries_cleared = clear_internal_cache(&state, &req.keys).await?;
    }

    // Build CDN purge headers
    let surrogate_key = req.keys.join(" ");
    let cache_tag = req.keys.join(",");

    Ok(Json(InvalidateCacheResponse {
        invalidated_keys: req.keys,
        internal_entries_cleared,
        surrogate_key,
        cache_tag,
    }))
}

/// Clear matching entries from internal cache
async fn clear_internal_cache(state: &AppState, keys: &[String]) -> AppResult<usize> {
    let mut cleared = 0;

    // Get cache registry if available
    let cache_registry = match &state.cache {
        Some(registry) => registry,
        None => return Ok(0),
    };

    // Iterate all cache backends
    for cache_id in cache_registry.list_cache_ids() {
        let cache = match cache_registry.get(cache_id) {
            Ok(c) => c,
            Err(_) => continue,
        };

        // Get all keys from this cache (using "*" pattern for all keys)
        if let Ok(cache_keys) = cache.keys("*").await {
            for cache_key in cache_keys {
                // Check if this cache key matches any of the invalidation keys
                if should_invalidate(&cache_key, keys) {
                    if cache.delete(&cache_key).await.is_ok() {
                        cleared += 1;
                    }
                }
            }
        }
    }

    Ok(cleared)
}

/// Check if a cache key should be invalidated based on the invalidation keys
fn should_invalidate(cache_key: &str, invalidation_keys: &[String]) -> bool {
    for inv_key in invalidation_keys {
        // Exact match
        if cache_key == inv_key {
            return true;
        }

        // Pattern matching
        // e.g., invalidation key "tenant:demo" should clear "tenant:demo:entities:123"
        if cache_key.starts_with(inv_key) && cache_key.chars().nth(inv_key.len()) == Some(':') {
            return true;
        }

        // Resource type match
        // e.g., invalidation key "entities:all" should clear all entity-related keys
        if inv_key.ends_with(":all") {
            let prefix = &inv_key[..inv_key.len() - 4]; // Remove ":all"
            if cache_key.contains(prefix) {
                return true;
            }
        }
    }

    false
}

/// Batch invalidate cache for specific resources
#[derive(Debug, Deserialize, ToSchema)]
pub struct BatchInvalidateRequest {
    /// Tenant external ID
    pub tenant: String,
    /// Resource types to invalidate (entities, categories, tags, etc.)
    pub resources: Vec<String>,
    /// Specific resource IDs (optional, invalidates all if empty)
    pub resource_ids: Option<Vec<String>>,
}

/// Batch invalidate CDN cache
pub async fn batch_invalidate_cdn_cache(
    State(state): State<Arc<AppState>>,
    Json(req): Json<BatchInvalidateRequest>,
) -> AppResult<Json<InvalidateCacheResponse>> {
    let mut keys = Vec::new();

    // Add tenant key
    keys.push(format!("tenant:{}", req.tenant));

    // Add resource keys
    for resource in &req.resources {
        if let Some(ref ids) = req.resource_ids {
            for id in ids {
                keys.push(format!("{}:{}", resource, id));
            }
        } else {
            keys.push(format!("{}:all", resource));
        }
    }

    // Delegate to main invalidation function
    let invalidate_req = InvalidateCacheRequest {
        keys,
        clear_internal: true,
    };

    invalidate_cdn_cache(State(state), Json(invalidate_req)).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_should_invalidate_exact_match() {
        let keys = vec!["tenant:demo".to_string()];
        assert!(should_invalidate("tenant:demo", &keys));
        assert!(!should_invalidate("tenant:other", &keys));
    }

    #[test]
    fn test_should_invalidate_prefix_match() {
        let keys = vec!["tenant:demo".to_string()];
        assert!(should_invalidate("tenant:demo:entities", &keys));
        assert!(!should_invalidate("tenant:demo-other", &keys));
    }

    #[test]
    fn test_should_invalidate_all_pattern() {
        let keys = vec!["entities:all".to_string()];
        assert!(should_invalidate("entities:123", &keys));
        assert!(should_invalidate("tenant:demo:entities:456", &keys));
        assert!(!should_invalidate("categories:123", &keys));
    }
}
