mod api_key;
mod auth;
mod cache_headers;
mod cdn_headers;
mod rate_limit;
mod rbac;
mod security_headers;
mod tenant;
mod url_signing;

pub use api_key::{api_key_middleware, optional_api_key_middleware, ApiKeyContext, API_KEY_HEADER};
pub use auth::{auth_middleware, optional_auth_middleware};
pub use cache_headers::{cache_headers_middleware, etag_matches, generate_etag, CacheConfig};
pub use cdn_headers::{
    build_cache_tag, build_surrogate_key, cdn_headers_middleware, extract_cache_keys,
    CdnCacheConfig, CACHE_TAG, CDN_CACHE_CONTROL, SURROGATE_KEY,
};
pub use rate_limit::{RateLimitConfig, RateLimitLayer};
pub use rbac::{check_permission, require_permission, Resource};
pub use security_headers::security_headers_middleware;
pub use tenant::{tenant_middleware, TenantContext};
pub use url_signing::{
    generate_signature, generate_signed_url, verify_signature, SignedUrlParams, UrlSigningConfig,
};
