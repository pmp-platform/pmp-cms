use axum::{
    body::Body,
    http::{header, header::HeaderName, Request, Response},
    middleware::Next,
};

/// Security headers middleware
/// Adds common security headers to all responses
pub async fn security_headers_middleware(
    request: Request<Body>,
    next: Next,
) -> Response<Body> {
    let mut response = next.run(request).await;
    let headers = response.headers_mut();

    // Prevent MIME type sniffing
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        "nosniff".parse().unwrap(),
    );

    // Prevent clickjacking
    headers.insert(
        header::X_FRAME_OPTIONS,
        "DENY".parse().unwrap(),
    );

    // Enable XSS filter in older browsers
    headers.insert(
        HeaderName::from_static("x-xss-protection"),
        "1; mode=block".parse().unwrap(),
    );

    // Referrer policy
    headers.insert(
        header::REFERRER_POLICY,
        "strict-origin-when-cross-origin".parse().unwrap(),
    );

    // Content Security Policy (API-focused)
    headers.insert(
        header::CONTENT_SECURITY_POLICY,
        "default-src 'self'; frame-ancestors 'none'".parse().unwrap(),
    );

    // Permissions Policy (restrict browser features)
    headers.insert(
        HeaderName::from_static("permissions-policy"),
        "geolocation=(), microphone=(), camera=()".parse().unwrap(),
    );

    // HSTS (only for HTTPS in production)
    if std::env::var("ENABLE_HSTS").is_ok() {
        headers.insert(
            header::STRICT_TRANSPORT_SECURITY,
            "max-age=31536000; includeSubDomains".parse().unwrap(),
        );
    }

    response
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_header_name_from_static() {
        // Verify our custom header names are valid
        let xss = HeaderName::from_static("x-xss-protection");
        assert_eq!(xss.as_str(), "x-xss-protection");

        let permissions = HeaderName::from_static("permissions-policy");
        assert_eq!(permissions.as_str(), "permissions-policy");
    }

    #[test]
    fn test_hsts_env_check() {
        // HSTS is only added when ENABLE_HSTS env var is set
        std::env::remove_var("ENABLE_HSTS");
        assert!(std::env::var("ENABLE_HSTS").is_err());

        std::env::set_var("ENABLE_HSTS", "1");
        assert!(std::env::var("ENABLE_HSTS").is_ok());
        std::env::remove_var("ENABLE_HSTS");
    }
}
