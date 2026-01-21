use std::sync::Arc;

use axum::{
    extract::{Request, State},
    http::{header, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
    Json,
};
use chrono::Utc;
use serde_json::json;
use uuid::Uuid;

use crate::domain::ApiKey;
use crate::storage::QueryParams;
use crate::AppState;

/// Header name for API key authentication
pub const API_KEY_HEADER: &str = "X-API-Key";

/// Context extracted from a valid API key
#[derive(Debug, Clone)]
pub struct ApiKeyContext {
    pub api_key_id: Uuid,
    pub tenant_id: Uuid,
    pub name: String,
    pub role_ids: Vec<Uuid>,
    pub scopes: Vec<crate::domain::ApiKeyScope>,
    pub rate_limit: Option<u32>,
}

/// Middleware that validates API keys
/// Checks X-API-Key header and validates against stored keys
pub async fn api_key_middleware(
    State(state): State<Arc<AppState>>,
    mut request: Request,
    next: Next,
) -> Result<Response, Response> {
    let api_key_header = request
        .headers()
        .get(API_KEY_HEADER)
        .and_then(|value| value.to_str().ok());

    let api_key_str = match api_key_header {
        Some(key) => key,
        None => return Ok(next.run(request).await),
    };

    let storage = match state.storage.default_storage() {
        Ok(s) => s,
        Err(_) => return Err(internal_error("Storage unavailable")),
    };

    let api_keys: Vec<ApiKey> = match storage
        .list(ApiKey::collection_name(), &QueryParams::default())
        .await
    {
        Ok(values) => values
            .into_iter()
            .filter_map(|v| serde_json::from_value(v).ok())
            .collect(),
        Err(_) => return Err(internal_error("Failed to fetch API keys")),
    };

    let matched_key = api_keys
        .into_iter()
        .find(|k| k.verify(api_key_str) && k.is_valid());

    let api_key = match matched_key {
        Some(k) => k,
        None => return Err(unauthorized_response("Invalid or expired API key")),
    };

    // Update last_used_at
    let mut updated_key = api_key.clone();
    updated_key.last_used_at = Some(Utc::now());

    if let Ok(value) = serde_json::to_value(&updated_key) {
        let _ = storage
            .update(ApiKey::collection_name(), updated_key.id, value)
            .await;
    }

    let context = ApiKeyContext {
        api_key_id: api_key.id,
        tenant_id: api_key.tenant_id,
        name: api_key.name,
        role_ids: api_key.role_ids,
        scopes: api_key.scopes,
        rate_limit: api_key.rate_limit,
    };

    request.extensions_mut().insert(context);

    Ok(next.run(request).await)
}

/// Optional API key middleware - doesn't fail if no key is present
pub async fn optional_api_key_middleware(
    State(state): State<Arc<AppState>>,
    mut request: Request,
    next: Next,
) -> Response {
    let api_key_header = request
        .headers()
        .get(API_KEY_HEADER)
        .and_then(|value| value.to_str().ok());

    if let Some(api_key_str) = api_key_header {
        if let Ok(storage) = state.storage.default_storage() {
            if let Ok(values) = storage
                .list(ApiKey::collection_name(), &QueryParams::default())
                .await
            {
                let api_keys: Vec<ApiKey> = values
                    .into_iter()
                    .filter_map(|v| serde_json::from_value(v).ok())
                    .collect();

                if let Some(api_key) = api_keys
                    .into_iter()
                    .find(|k| k.verify(api_key_str) && k.is_valid())
                {
                    // Update last_used_at
                    let mut updated_key = api_key.clone();
                    updated_key.last_used_at = Some(Utc::now());

                    if let Ok(value) = serde_json::to_value(&updated_key) {
                        let _ = storage
                            .update(ApiKey::collection_name(), updated_key.id, value)
                            .await;
                    }

                    let context = ApiKeyContext {
                        api_key_id: api_key.id,
                        tenant_id: api_key.tenant_id,
                        name: api_key.name,
                        role_ids: api_key.role_ids,
                        scopes: api_key.scopes,
                        rate_limit: api_key.rate_limit,
                    };

                    request.extensions_mut().insert(context);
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
        [(header::WWW_AUTHENTICATE, "API-Key")],
        Json(json!({
            "error": "unauthorized",
            "message": message
        })),
    )
        .into_response()
}

/// Create an internal error response
fn internal_error(message: &str) -> Response {
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        Json(json!({
            "error": "internal_error",
            "message": message
        })),
    )
        .into_response()
}
