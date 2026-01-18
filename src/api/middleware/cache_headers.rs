use axum::{
    body::Body,
    http::{header, Request, Response},
    middleware::Next,
};

/// Cache control configuration
#[derive(Debug, Clone)]
pub struct CacheConfig {
    /// Max age in seconds for successful responses
    pub max_age: u64,
    /// Whether the response can be cached by shared caches (CDN)
    pub public: bool,
    /// Whether to add must-revalidate directive
    pub must_revalidate: bool,
    /// Whether to add no-store for sensitive data
    pub no_store: bool,
}

impl Default for CacheConfig {
    fn default() -> Self {
        Self {
            max_age: 0,
            public: false,
            must_revalidate: true,
            no_store: false,
        }
    }
}

impl CacheConfig {
    /// Create a no-cache configuration (for mutations)
    pub fn no_cache() -> Self {
        Self {
            max_age: 0,
            public: false,
            must_revalidate: true,
            no_store: true,
        }
    }

    /// Create a short cache configuration (for frequently changing data)
    pub fn short(seconds: u64) -> Self {
        Self {
            max_age: seconds,
            public: false,
            must_revalidate: true,
            no_store: false,
        }
    }

    /// Create a public cache configuration (for CDN caching)
    pub fn public(seconds: u64) -> Self {
        Self {
            max_age: seconds,
            public: true,
            must_revalidate: false,
            no_store: false,
        }
    }

    /// Build the Cache-Control header value
    pub fn build_header(&self) -> String {
        let mut directives = Vec::new();

        if self.no_store {
            directives.push("no-store".to_string());
            directives.push("no-cache".to_string());
        } else {
            if self.public {
                directives.push("public".to_string());
            } else {
                directives.push("private".to_string());
            }

            directives.push(format!("max-age={}", self.max_age));

            if self.must_revalidate {
                directives.push("must-revalidate".to_string());
            }
        }

        directives.join(", ")
    }
}

/// Middleware to add cache headers to responses
pub async fn cache_headers_middleware(
    request: Request<Body>,
    next: Next,
) -> Response<Body> {
    let method = request.method().clone();
    let path = request.uri().path().to_string();

    let mut response = next.run(request).await;

    // Only add cache headers for successful responses
    if !response.status().is_success() {
        return response;
    }

    let config = determine_cache_config(&method.as_str(), &path);
    let cache_control = config.build_header();

    response.headers_mut().insert(
        header::CACHE_CONTROL,
        cache_control.parse().unwrap(),
    );

    // Add Vary header for content negotiation
    response.headers_mut().insert(
        header::VARY,
        "Accept, Accept-Encoding, Authorization".parse().unwrap(),
    );

    response
}

/// Determine cache configuration based on request method and path
fn determine_cache_config(method: &str, path: &str) -> CacheConfig {
    // Mutations should not be cached
    if method != "GET" && method != "HEAD" {
        return CacheConfig::no_cache();
    }

    // Health endpoints - short cache
    if path.contains("/health") {
        return CacheConfig::short(5);
    }

    // Static files - long cache
    if path.starts_with("/static/") {
        return CacheConfig::public(86400); // 24 hours
    }

    // Swagger/API docs - medium cache
    if path.starts_with("/swagger-ui/") || path.starts_with("/api-docs/") {
        return CacheConfig::public(3600); // 1 hour
    }

    // List endpoints - short cache
    if path.contains("/tenants") && !path.contains("/tenants/") {
        return CacheConfig::short(10);
    }

    // Storage/cache management endpoints - no cache
    if path.contains("/storages") || path.contains("/caches") {
        return CacheConfig::short(5);
    }

    // Content endpoints - private, short cache
    if path.contains("/entities")
        || path.contains("/categories")
        || path.contains("/tags")
    {
        return CacheConfig::short(30);
    }

    // Default: private, no cache
    CacheConfig::no_cache()
}

/// Generate ETag from content
pub fn generate_etag(content: &[u8]) -> String {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};

    let mut hasher = DefaultHasher::new();
    content.hash(&mut hasher);
    format!("\"{}\"", hasher.finish())
}

/// Check if ETag matches (for conditional requests)
pub fn etag_matches(request_etag: Option<&str>, current_etag: &str) -> bool {
    request_etag.map_or(false, |req| {
        req.split(',')
            .map(|s| s.trim().trim_matches('"'))
            .any(|e| e == current_etag.trim_matches('"') || e == "*")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cache_config_no_cache() {
        let config = CacheConfig::no_cache();
        let header = config.build_header();
        assert!(header.contains("no-store"));
        assert!(header.contains("no-cache"));
    }

    #[test]
    fn test_cache_config_short() {
        let config = CacheConfig::short(60);
        let header = config.build_header();
        assert!(header.contains("private"));
        assert!(header.contains("max-age=60"));
        assert!(header.contains("must-revalidate"));
    }

    #[test]
    fn test_cache_config_public() {
        let config = CacheConfig::public(3600);
        let header = config.build_header();
        assert!(header.contains("public"));
        assert!(header.contains("max-age=3600"));
    }

    #[test]
    fn test_generate_etag() {
        let content = b"test content";
        let etag = generate_etag(content);
        assert!(etag.starts_with('"'));
        assert!(etag.ends_with('"'));
    }

    #[test]
    fn test_etag_matches() {
        assert!(etag_matches(Some("\"12345\""), "\"12345\""));
        assert!(etag_matches(Some("*"), "\"12345\""));
        assert!(!etag_matches(Some("\"67890\""), "\"12345\""));
        assert!(!etag_matches(None, "\"12345\""));
    }
}
