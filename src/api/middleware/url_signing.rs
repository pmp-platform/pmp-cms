//! URL signing utilities for secure attachment access.
//!
//! Generates and verifies signed URLs using HMAC-SHA256.
//! Used for public attachment downloads with expiration.

use chrono::{Duration, Utc};
use hmac::{Hmac, Mac};
use sha2::Sha256;

type HmacSha256 = Hmac<Sha256>;

/// Get the URL signing secret from environment
fn get_signing_secret() -> String {
    std::env::var("URL_SIGNING_SECRET")
        .or_else(|_| std::env::var("JWT_SECRET"))
        .unwrap_or_else(|_| "default-dev-signing-secret".to_string())
}

/// Generate a signed URL for an attachment
pub fn generate_signed_url(
    base_url: &str,
    attachment_id: &str,
    expires_secs: i64,
) -> String {
    let expires = Utc::now()
        .checked_add_signed(Duration::seconds(expires_secs))
        .unwrap()
        .timestamp();

    let signature = generate_signature(attachment_id, expires);

    format!(
        "{}?expires={}&signature={}",
        base_url, expires, signature
    )
}

/// Generate HMAC signature for URL signing
pub fn generate_signature(attachment_id: &str, expires: i64) -> String {
    let secret = get_signing_secret();
    let message = format!("{}:{}", attachment_id, expires);

    let mut mac = HmacSha256::new_from_slice(secret.as_bytes())
        .expect("HMAC can take key of any size");
    mac.update(message.as_bytes());

    let result = mac.finalize();
    hex::encode(result.into_bytes())
}

/// Verify a signed URL
pub fn verify_signature(attachment_id: &str, expires: i64, signature: &str) -> bool {
    // Check expiration first
    let now = Utc::now().timestamp();

    if now > expires {
        return false;
    }

    // Verify signature
    let expected = generate_signature(attachment_id, expires);
    constant_time_compare(&expected, signature)
}

/// Constant-time string comparison to prevent timing attacks
fn constant_time_compare(a: &str, b: &str) -> bool {
    if a.len() != b.len() {
        return false;
    }

    let mut result = 0u8;

    for (x, y) in a.bytes().zip(b.bytes()) {
        result |= x ^ y;
    }

    result == 0
}

/// Parse signed URL query parameters
#[derive(Debug)]
pub struct SignedUrlParams {
    pub expires: i64,
    pub signature: String,
}

impl SignedUrlParams {
    /// Parse from query string
    pub fn from_query(query: &str) -> Option<Self> {
        let mut expires = None;
        let mut signature = None;

        for part in query.split('&') {
            let mut kv = part.splitn(2, '=');
            let key = kv.next()?;
            let value = kv.next()?;

            match key {
                "expires" => expires = value.parse().ok(),
                "signature" => signature = Some(value.to_string()),
                _ => {}
            }
        }

        Some(SignedUrlParams {
            expires: expires?,
            signature: signature?,
        })
    }

    /// Verify against an attachment ID
    pub fn verify(&self, attachment_id: &str) -> bool {
        verify_signature(attachment_id, self.expires, &self.signature)
    }
}

/// URL signing configuration
#[derive(Debug, Clone)]
pub struct UrlSigningConfig {
    /// Default expiration time in seconds
    pub default_expires_secs: i64,
    /// Whether to require signed URLs for public attachments
    pub require_signed: bool,
}

impl Default for UrlSigningConfig {
    fn default() -> Self {
        Self {
            default_expires_secs: 3600, // 1 hour
            require_signed: false,      // Optional for now
        }
    }
}

impl UrlSigningConfig {
    /// Create from environment variables
    pub fn from_env() -> Self {
        let default_expires_secs = std::env::var("URL_SIGNING_EXPIRES_SECS")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(3600);

        let require_signed = std::env::var("URL_SIGNING_REQUIRED")
            .map(|v| v == "true" || v == "1")
            .unwrap_or(false);

        Self {
            default_expires_secs,
            require_signed,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_and_verify_signature() {
        let attachment_id = "550e8400-e29b-41d4-a716-446655440000";
        let expires = Utc::now().timestamp() + 3600;

        let signature = generate_signature(attachment_id, expires);
        assert!(verify_signature(attachment_id, expires, &signature));
    }

    #[test]
    fn test_expired_signature_rejected() {
        let attachment_id = "550e8400-e29b-41d4-a716-446655440000";
        let expires = Utc::now().timestamp() - 1; // Expired

        let signature = generate_signature(attachment_id, expires);
        assert!(!verify_signature(attachment_id, expires, &signature));
    }

    #[test]
    fn test_wrong_signature_rejected() {
        let attachment_id = "550e8400-e29b-41d4-a716-446655440000";
        let expires = Utc::now().timestamp() + 3600;

        assert!(!verify_signature(
            attachment_id,
            expires,
            "wrong-signature"
        ));
    }

    #[test]
    fn test_generate_signed_url() {
        let url = generate_signed_url(
            "/api/v1/public/tenants/demo/attachments/123/download",
            "123",
            3600,
        );

        assert!(url.contains("expires="));
        assert!(url.contains("signature="));
    }

    #[test]
    fn test_parse_signed_url_params() {
        let params = SignedUrlParams::from_query("expires=1234567890&signature=abc123");

        assert!(params.is_some());
        let params = params.unwrap();
        assert_eq!(params.expires, 1234567890);
        assert_eq!(params.signature, "abc123");
    }

    #[test]
    fn test_constant_time_compare() {
        assert!(constant_time_compare("abc", "abc"));
        assert!(!constant_time_compare("abc", "abd"));
        assert!(!constant_time_compare("abc", "abcd"));
    }
}
