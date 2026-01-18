use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

/// Login request
#[derive(Debug, Deserialize, ToSchema)]
pub struct LoginRequest {
    /// Tenant external ID
    pub tenant: String,
    /// User email
    pub email: String,
    /// User password
    pub password: String,
}

/// Login response with JWT token
#[derive(Debug, Serialize, ToSchema)]
pub struct LoginResponse {
    /// JWT access token
    pub access_token: String,
    /// Token type (always "Bearer")
    pub token_type: String,
    /// Token expiration time in seconds
    pub expires_in: i64,
    /// User information
    pub user: AuthUserInfo,
}

/// Authenticated user information
#[derive(Debug, Serialize, ToSchema)]
pub struct AuthUserInfo {
    /// User ID
    pub id: Uuid,
    /// User external ID
    pub external_id: String,
    /// User email
    pub email: String,
    /// User display name
    pub name: String,
    /// Tenant ID
    pub tenant_id: Uuid,
    /// Tenant external ID
    pub tenant_external_id: String,
    /// Assigned role IDs
    pub role_ids: Vec<Uuid>,
    /// Assigned group IDs
    pub group_ids: Vec<Uuid>,
}

/// JWT token claims
#[derive(Debug, Serialize, Deserialize)]
pub struct TokenClaims {
    /// Subject (user ID)
    pub sub: String,
    /// Tenant ID
    pub tenant_id: String,
    /// User email
    pub email: String,
    /// User name
    pub name: String,
    /// Role IDs
    pub role_ids: Vec<String>,
    /// Group IDs
    pub group_ids: Vec<String>,
    /// Issued at timestamp
    pub iat: i64,
    /// Expiration timestamp
    pub exp: i64,
}

/// Current authenticated user extracted from JWT
#[derive(Debug, Clone)]
pub struct CurrentUser {
    /// User ID
    pub user_id: Uuid,
    /// Tenant ID
    pub tenant_id: Uuid,
    /// User email
    pub email: String,
    /// User name
    pub name: String,
    /// Role IDs
    pub role_ids: Vec<Uuid>,
    /// Group IDs
    pub group_ids: Vec<Uuid>,
}

/// Error response for authentication failures
#[derive(Debug, Serialize, ToSchema)]
pub struct AuthError {
    /// Error type
    pub error: String,
    /// Error description
    pub message: String,
}
