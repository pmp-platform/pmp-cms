use axum::{
    extract::{Request, State},
    http::{header::AUTHORIZATION, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
    Json,
};
use jsonwebtoken::{decode, DecodingKey, Validation};
use serde_json::json;
use std::sync::Arc;
use uuid::Uuid;

use crate::api::dto::{CurrentUser, TokenClaims};
use crate::AppState;

/// JWT secret key - must match the one used for token generation
fn get_jwt_secret() -> String {
    std::env::var("JWT_SECRET").unwrap_or_else(|_| "pmp-cms-secret-key-change-in-production".into())
}

/// Authentication middleware that validates JWT tokens
pub async fn auth_middleware(
    State(_state): State<Arc<AppState>>,
    mut request: Request,
    next: Next,
) -> Result<Response, Response> {
    let auth_header = request
        .headers()
        .get(AUTHORIZATION)
        .and_then(|value| value.to_str().ok());

    let token = match auth_header {
        Some(header) if header.starts_with("Bearer ") => &header[7..],
        _ => {
            return Err(unauthorized_response("Missing or invalid Authorization header"));
        }
    };

    let claims = match decode::<TokenClaims>(
        token,
        &DecodingKey::from_secret(get_jwt_secret().as_bytes()),
        &Validation::default(),
    ) {
        Ok(token_data) => token_data.claims,
        Err(_) => {
            return Err(unauthorized_response("Invalid or expired token"));
        }
    };

    // Parse UUIDs from claims
    let user_id = claims
        .sub
        .parse::<Uuid>()
        .map_err(|_| unauthorized_response("Invalid user ID in token"))?;

    let tenant_id = claims
        .tenant_id
        .parse::<Uuid>()
        .map_err(|_| unauthorized_response("Invalid tenant ID in token"))?;

    let role_ids: Vec<Uuid> = claims
        .role_ids
        .iter()
        .filter_map(|id| id.parse().ok())
        .collect();

    let group_ids: Vec<Uuid> = claims
        .group_ids
        .iter()
        .filter_map(|id| id.parse().ok())
        .collect();

    let current_user = CurrentUser {
        user_id,
        tenant_id,
        email: claims.email,
        name: claims.name,
        role_ids,
        group_ids,
    };

    // Insert current user into request extensions
    request.extensions_mut().insert(current_user);

    Ok(next.run(request).await)
}

/// Optional authentication middleware - doesn't fail if no token is present
pub async fn optional_auth_middleware(
    State(_state): State<Arc<AppState>>,
    mut request: Request,
    next: Next,
) -> Response {
    if let Some(auth_header) = request
        .headers()
        .get(AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
    {
        if let Some(token) = auth_header.strip_prefix("Bearer ") {
            if let Ok(token_data) = decode::<TokenClaims>(
                token,
                &DecodingKey::from_secret(get_jwt_secret().as_bytes()),
                &Validation::default(),
            ) {
                let claims = token_data.claims;

                if let (Ok(user_id), Ok(tenant_id)) = (
                    claims.sub.parse::<Uuid>(),
                    claims.tenant_id.parse::<Uuid>(),
                ) {
                    let current_user = CurrentUser {
                        user_id,
                        tenant_id,
                        email: claims.email,
                        name: claims.name,
                        role_ids: claims
                            .role_ids
                            .iter()
                            .filter_map(|id| id.parse().ok())
                            .collect(),
                        group_ids: claims
                            .group_ids
                            .iter()
                            .filter_map(|id| id.parse().ok())
                            .collect(),
                    };

                    request.extensions_mut().insert(current_user);
                }
            }
        }
    }

    next.run(request).await
}

/// Create an unauthorized response
fn unauthorized_response(message: &str) -> Response {
    (
        StatusCode::UNAUTHORIZED,
        Json(json!({
            "error": "unauthorized",
            "message": message
        })),
    )
        .into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_jwt_secret_default() {
        // Clear any existing JWT_SECRET
        std::env::remove_var("JWT_SECRET");
        let secret = get_jwt_secret();
        assert_eq!(secret, "pmp-cms-secret-key-change-in-production");
    }
}
