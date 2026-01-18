use std::sync::Arc;

use argon2::{Argon2, PasswordHash, PasswordVerifier};
use axum::{extract::State, http::StatusCode, Json};
use chrono::Utc;
use jsonwebtoken::{encode, EncodingKey, Header};

use crate::api::dto::{AuthError, AuthUserInfo, LoginRequest, LoginResponse, TokenClaims};
use crate::domain::{Tenant, User};
use crate::storage::QueryParams;
use crate::AppState;

/// JWT secret key - in production, load from environment variable
fn get_jwt_secret() -> String {
    std::env::var("JWT_SECRET").unwrap_or_else(|_| "pmp-cms-secret-key-change-in-production".into())
}

/// Token expiration time in seconds (default: 24 hours)
fn get_token_expiration() -> i64 {
    std::env::var("JWT_EXPIRATION_SECS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(86400)
}

/// Login endpoint
#[utoipa::path(
    post,
    path = "/api/auth/login",
    tag = "auth",
    request_body = LoginRequest,
    responses(
        (status = 200, description = "Login successful", body = LoginResponse),
        (status = 401, description = "Invalid credentials", body = AuthError)
    )
)]
pub async fn login(
    State(state): State<Arc<AppState>>,
    Json(req): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, (StatusCode, Json<AuthError>)> {
    let storage = state
        .storage
        .default_storage()
        .map_err(|_| auth_error(StatusCode::INTERNAL_SERVER_ERROR, "Storage error"))?;

    // Find tenant by external_id
    let tenant_values = storage
        .list(Tenant::collection_name(), &QueryParams::default())
        .await
        .map_err(|_| auth_error(StatusCode::INTERNAL_SERVER_ERROR, "Storage error"))?;

    let tenants: Vec<Tenant> = tenant_values
        .into_iter()
        .filter_map(|v| serde_json::from_value(v).ok())
        .collect();

    let tenant = tenants
        .into_iter()
        .find(|t| t.external_id == req.tenant)
        .ok_or_else(|| auth_error(StatusCode::UNAUTHORIZED, "Invalid credentials"))?;

    // Find user by email within tenant
    let user_values = storage
        .list(User::collection_name(), &QueryParams::default())
        .await
        .map_err(|_| auth_error(StatusCode::INTERNAL_SERVER_ERROR, "Storage error"))?;

    let users: Vec<User> = user_values
        .into_iter()
        .filter_map(|v| serde_json::from_value(v).ok())
        .collect();

    let user = users
        .into_iter()
        .find(|u| u.tenant_id == tenant.id && u.email == req.email)
        .ok_or_else(|| auth_error(StatusCode::UNAUTHORIZED, "Invalid credentials"))?;

    // Verify password
    verify_password(&req.password, &user.password_hash)
        .map_err(|_| auth_error(StatusCode::UNAUTHORIZED, "Invalid credentials"))?;

    // Generate JWT token
    let expires_in = get_token_expiration();
    let now = Utc::now().timestamp();

    let claims = TokenClaims {
        sub: user.id.to_string(),
        tenant_id: tenant.id.to_string(),
        email: user.email.clone(),
        name: user.name.clone(),
        role_ids: user.role_ids.iter().map(|id| id.to_string()).collect(),
        group_ids: user.group_ids.iter().map(|id| id.to_string()).collect(),
        iat: now,
        exp: now + expires_in,
    };

    let token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(get_jwt_secret().as_bytes()),
    )
    .map_err(|_| auth_error(StatusCode::INTERNAL_SERVER_ERROR, "Token generation failed"))?;

    Ok(Json(LoginResponse {
        access_token: token,
        token_type: "Bearer".to_string(),
        expires_in,
        user: AuthUserInfo {
            id: user.id,
            external_id: user.external_id,
            email: user.email,
            name: user.name,
            tenant_id: tenant.id,
            tenant_external_id: tenant.external_id,
            role_ids: user.role_ids,
            group_ids: user.group_ids,
        },
    }))
}

/// Logout endpoint (client-side token invalidation)
#[utoipa::path(
    post,
    path = "/api/auth/logout",
    tag = "auth",
    responses(
        (status = 200, description = "Logout successful")
    )
)]
pub async fn logout() -> StatusCode {
    // JWT tokens are stateless, so logout is handled client-side
    // In a production system, you might want to implement token blacklisting
    StatusCode::OK
}

/// Verify password against hash
fn verify_password(password: &str, hash: &str) -> Result<(), argon2::password_hash::Error> {
    let parsed_hash = PasswordHash::new(hash)?;
    Argon2::default().verify_password(password.as_bytes(), &parsed_hash)
}

/// Create an auth error response
fn auth_error(status: StatusCode, message: &str) -> (StatusCode, Json<AuthError>) {
    let error = match status {
        StatusCode::UNAUTHORIZED => "unauthorized",
        StatusCode::NOT_FOUND => "not_found",
        _ => "error",
    };

    (
        status,
        Json(AuthError {
            error: error.to_string(),
            message: message.to_string(),
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use argon2::{password_hash::SaltString, Argon2, PasswordHasher};
    use rand_core::OsRng;

    #[test]
    fn test_verify_password() {
        let password = "test_password";
        let salt = SaltString::generate(&mut OsRng);
        let hash = Argon2::default()
            .hash_password(password.as_bytes(), &salt)
            .unwrap()
            .to_string();

        assert!(verify_password(password, &hash).is_ok());
        assert!(verify_password("wrong_password", &hash).is_err());
    }
}
