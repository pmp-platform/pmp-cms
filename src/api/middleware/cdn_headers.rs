//! CDN headers middleware for cache tag support.
//!
//! Adds headers for CDN cache purging:
//! - `Surrogate-Key`: For Fastly/Varnish
//! - `Cache-Tag`: For CloudFlare
//! - `CDN-Cache-Control`: Separate TTL for CDN vs browser

use axum::{
    body::Body,
    http::{header::HeaderValue, Request, Response},
    middleware::Next,
};

/// CDN cache control configuration
#[derive(Debug, Clone)]
pub struct CdnCacheConfig {
    /// TTL for CDN caches in seconds
    pub cdn_ttl: u64,
    /// Whether to add stale-while-revalidate
    pub stale_while_revalidate: u64,
    /// Whether to add stale-if-error
    pub stale_if_error: u64,
}

impl Default for CdnCacheConfig {
    fn default() -> Self {
        Self {
            cdn_ttl: 3600,                 // 1 hour default CDN cache
            stale_while_revalidate: 86400, // 24 hours
            stale_if_error: 604800,        // 7 days
        }
    }
}

impl CdnCacheConfig {
    /// Build CDN-Cache-Control header value
    pub fn build_header(&self) -> String {
        format!(
            "public, max-age={}, stale-while-revalidate={}, stale-if-error={}",
            self.cdn_ttl, self.stale_while_revalidate, self.stale_if_error
        )
    }
}

/// Headers for CDN cache invalidation
pub const SURROGATE_KEY: &str = "Surrogate-Key";
pub const CACHE_TAG: &str = "Cache-Tag";
pub const CDN_CACHE_CONTROL: &str = "CDN-Cache-Control";

/// Extract cache keys from the request path
pub fn extract_cache_keys(path: &str) -> Vec<String> {
    let mut keys = Vec::new();

    // Parse path to extract tenant and resource info
    let parts: Vec<&str> = path.trim_start_matches('/').split('/').collect();

    // Look for public tenant routes: /api/v1/public/tenants/:tenant/...
    if parts.len() >= 5 && parts[0] == "api" && parts[1] == "v1" && parts[2] == "public" {
        if parts[3] == "tenants" && parts.len() > 4 {
            let tenant = parts[4];
            keys.push(format!("tenant:{}", tenant));

            // Extract resource type and ID
            if parts.len() > 5 {
                let resource = parts[5];
                keys.push(format!("{}:all", resource));

                if parts.len() > 6 {
                    // Check if it's a UUID-like ID (not a sub-route like "download")
                    let potential_id = parts[6];
                    if is_uuid_like(potential_id) {
                        keys.push(format!("{}:{}", resource, potential_id));
                    }
                }
            }
        }
    }

    keys
}

fn is_uuid_like(s: &str) -> bool {
    // Simple check: UUID has 36 chars with 4 dashes
    s.len() == 36 && s.chars().filter(|&c| c == '-').count() == 4
}

/// Build Surrogate-Key header value
pub fn build_surrogate_key(keys: &[String]) -> String {
    keys.join(" ")
}

/// Build Cache-Tag header value (same as Surrogate-Key but uses different format)
pub fn build_cache_tag(keys: &[String]) -> String {
    keys.join(",")
}

/// Middleware that adds CDN headers to public API responses
pub async fn cdn_headers_middleware(
    request: Request<Body>,
    next: Next,
) -> Response<Body> {
    let path = request.uri().path().to_string();
    let method = request.method().clone();

    // Only add CDN headers for public GET requests
    let is_public = path.contains("/api/v1/public/");
    let is_get = method == "GET" || method == "HEAD";

    let mut response = next.run(request).await;

    if !is_public || !is_get || !response.status().is_success() {
        return response;
    }

    let keys = extract_cache_keys(&path);

    if !keys.is_empty() {
        let surrogate_key = build_surrogate_key(&keys);
        let cache_tag = build_cache_tag(&keys);

        if let Ok(val) = HeaderValue::from_str(&surrogate_key) {
            response.headers_mut().insert(SURROGATE_KEY, val);
        }

        if let Ok(val) = HeaderValue::from_str(&cache_tag) {
            response.headers_mut().insert(CACHE_TAG, val);
        }
    }

    // Add CDN-Cache-Control header
    let cdn_config = CdnCacheConfig::default();
    let cdn_cache_control = cdn_config.build_header();

    if let Ok(val) = HeaderValue::from_str(&cdn_cache_control) {
        response.headers_mut().insert(CDN_CACHE_CONTROL, val);
    }

    response
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_cache_keys_entity() {
        let keys =
            extract_cache_keys("/api/v1/public/tenants/demo/entities/550e8400-e29b-41d4-a716-446655440000");
        assert!(keys.contains(&"tenant:demo".to_string()));
        assert!(keys.contains(&"entities:all".to_string()));
        assert!(keys.contains(&"entities:550e8400-e29b-41d4-a716-446655440000".to_string()));
    }

    #[test]
    fn test_extract_cache_keys_list() {
        let keys = extract_cache_keys("/api/v1/public/tenants/demo/categories");
        assert!(keys.contains(&"tenant:demo".to_string()));
        assert!(keys.contains(&"categories:all".to_string()));
        assert_eq!(keys.len(), 2);
    }

    #[test]
    fn test_extract_cache_keys_attachment_download() {
        let keys = extract_cache_keys(
            "/api/v1/public/tenants/demo/attachments/550e8400-e29b-41d4-a716-446655440000/download",
        );
        assert!(keys.contains(&"tenant:demo".to_string()));
        assert!(keys.contains(&"attachments:all".to_string()));
        assert!(keys.contains(&"attachments:550e8400-e29b-41d4-a716-446655440000".to_string()));
    }

    #[test]
    fn test_build_surrogate_key() {
        let keys = vec!["tenant:demo".to_string(), "entities:all".to_string()];
        assert_eq!(build_surrogate_key(&keys), "tenant:demo entities:all");
    }

    #[test]
    fn test_build_cache_tag() {
        let keys = vec!["tenant:demo".to_string(), "entities:all".to_string()];
        assert_eq!(build_cache_tag(&keys), "tenant:demo,entities:all");
    }

    #[test]
    fn test_cdn_cache_config() {
        let config = CdnCacheConfig::default();
        let header = config.build_header();
        assert!(header.contains("public"));
        assert!(header.contains("max-age=3600"));
    }
}
