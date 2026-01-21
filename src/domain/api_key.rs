use chrono::{DateTime, Utc};
use rand::Rng;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use uuid::Uuid;

/// API Key for programmatic access
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiKey {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub name: String,
    pub description: Option<String>,
    /// Hashed key (never store plain text)
    pub key_hash: String,
    /// Prefix for key identification (first 8 chars)
    pub key_prefix: String,
    pub role_ids: Vec<Uuid>,
    pub scopes: Vec<ApiKeyScope>,
    pub rate_limit: Option<u32>,
    pub expires_at: Option<DateTime<Utc>>,
    pub last_used_at: Option<DateTime<Utc>>,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Scopes that can be assigned to an API key
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ApiKeyScope {
    Read,
    Write,
    Delete,
    Admin,
}

impl std::fmt::Display for ApiKeyScope {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ApiKeyScope::Read => write!(f, "read"),
            ApiKeyScope::Write => write!(f, "write"),
            ApiKeyScope::Delete => write!(f, "delete"),
            ApiKeyScope::Admin => write!(f, "admin"),
        }
    }
}

impl ApiKey {
    pub fn collection_name() -> &'static str {
        "api_keys"
    }

    /// Generate a new API key with a random secret
    /// Returns (ApiKey, plain_text_key) - the plain text key should be shown once
    pub fn generate(tenant_id: Uuid, name: String) -> (Self, String) {
        let plain_key = generate_api_key();
        let key_hash = hash_api_key(&plain_key);
        let key_prefix = plain_key[..8].to_string();
        let now = Utc::now();

        let api_key = Self {
            id: Uuid::new_v4(),
            tenant_id,
            name,
            description: None,
            key_hash,
            key_prefix,
            role_ids: Vec::new(),
            scopes: vec![ApiKeyScope::Read],
            rate_limit: None,
            expires_at: None,
            last_used_at: None,
            is_active: true,
            created_at: now,
            updated_at: now,
        };

        (api_key, plain_key)
    }

    /// Verify a plain text key against the stored hash
    pub fn verify(&self, plain_key: &str) -> bool {
        hash_api_key(plain_key) == self.key_hash
    }

    /// Check if the key is expired
    pub fn is_expired(&self) -> bool {
        if let Some(expires_at) = self.expires_at {
            return Utc::now() > expires_at;
        }
        false
    }

    /// Check if the key is valid (active and not expired)
    pub fn is_valid(&self) -> bool {
        self.is_active && !self.is_expired()
    }

    /// Check if the key has a specific scope
    pub fn has_scope(&self, scope: &ApiKeyScope) -> bool {
        self.scopes.contains(&ApiKeyScope::Admin) || self.scopes.contains(scope)
    }

    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn with_roles(mut self, role_ids: Vec<Uuid>) -> Self {
        self.role_ids = role_ids;
        self
    }

    pub fn with_scopes(mut self, scopes: Vec<ApiKeyScope>) -> Self {
        self.scopes = scopes;
        self
    }

    pub fn with_rate_limit(mut self, rps: u32) -> Self {
        self.rate_limit = Some(rps);
        self
    }

    pub fn with_expiry(mut self, expires_at: DateTime<Utc>) -> Self {
        self.expires_at = Some(expires_at);
        self
    }
}

/// Generate a random API key (32 bytes, base64 encoded)
fn generate_api_key() -> String {
    let mut rng = rand::rng();
    let bytes: [u8; 32] = rng.random();
    format!("pmp_{}", base64_encode(&bytes))
}

/// Hash an API key using SHA-256
fn hash_api_key(key: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(key.as_bytes());
    let result = hasher.finalize();
    hex::encode(result)
}

/// Base64 encode bytes (URL-safe, no padding)
fn base64_encode(bytes: &[u8]) -> String {
    use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
    URL_SAFE_NO_PAD.encode(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_api_key() {
        let tenant_id = Uuid::new_v4();
        let (api_key, plain_key) = ApiKey::generate(tenant_id, "Test Key".to_string());

        assert_eq!(api_key.tenant_id, tenant_id);
        assert_eq!(api_key.name, "Test Key");
        assert!(plain_key.starts_with("pmp_"));
        assert_eq!(api_key.key_prefix, &plain_key[..8]);
        assert!(api_key.is_active);
    }

    #[test]
    fn test_verify_api_key() {
        let tenant_id = Uuid::new_v4();
        let (api_key, plain_key) = ApiKey::generate(tenant_id, "Test Key".to_string());

        assert!(api_key.verify(&plain_key));
        assert!(!api_key.verify("wrong_key"));
    }

    #[test]
    fn test_api_key_is_valid() {
        let tenant_id = Uuid::new_v4();
        let (mut api_key, _) = ApiKey::generate(tenant_id, "Test Key".to_string());

        assert!(api_key.is_valid());

        api_key.is_active = false;
        assert!(!api_key.is_valid());

        api_key.is_active = true;
        api_key.expires_at = Some(Utc::now() - chrono::Duration::hours(1));
        assert!(!api_key.is_valid());
    }

    #[test]
    fn test_api_key_scopes() {
        let tenant_id = Uuid::new_v4();
        let (api_key, _) = ApiKey::generate(tenant_id, "Test Key".to_string());

        assert!(api_key.has_scope(&ApiKeyScope::Read));
        assert!(!api_key.has_scope(&ApiKeyScope::Write));

        let admin_key = api_key.with_scopes(vec![ApiKeyScope::Admin]);
        assert!(admin_key.has_scope(&ApiKeyScope::Read));
        assert!(admin_key.has_scope(&ApiKeyScope::Write));
        assert!(admin_key.has_scope(&ApiKeyScope::Delete));
    }

    #[test]
    fn test_api_key_scope_display() {
        assert_eq!(ApiKeyScope::Read.to_string(), "read");
        assert_eq!(ApiKeyScope::Admin.to_string(), "admin");
    }
}
