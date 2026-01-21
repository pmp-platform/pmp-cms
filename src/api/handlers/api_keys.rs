use std::sync::Arc;

use axum::{
    extract::{Path, State},
    Json,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::domain::{ApiKey, ApiKeyScope, Tenant};
use crate::error::{AppError, AppResult};
use crate::storage::QueryParams;
use crate::AppState;

/// Request to create a new API key
#[derive(Debug, Deserialize)]
pub struct CreateApiKeyRequest {
    pub name: String,
    pub description: Option<String>,
    pub role_ids: Option<Vec<Uuid>>,
    pub scopes: Option<Vec<String>>,
    pub rate_limit: Option<u32>,
    pub expires_at: Option<DateTime<Utc>>,
}

/// Response for API key creation (includes plain text key)
#[derive(Debug, Serialize)]
pub struct CreateApiKeyResponse {
    pub id: Uuid,
    pub name: String,
    pub key_prefix: String,
    /// Plain text key - only returned on creation
    pub key: String,
    pub scopes: Vec<String>,
    pub expires_at: Option<String>,
    pub created_at: String,
}

/// Response for API key listing (no plain text key)
#[derive(Debug, Serialize)]
pub struct ApiKeyResponse {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub key_prefix: String,
    pub scopes: Vec<String>,
    pub rate_limit: Option<u32>,
    pub expires_at: Option<String>,
    pub last_used_at: Option<String>,
    pub is_active: bool,
    pub created_at: String,
}

impl From<ApiKey> for ApiKeyResponse {
    fn from(key: ApiKey) -> Self {
        Self {
            id: key.id,
            name: key.name,
            description: key.description,
            key_prefix: key.key_prefix,
            scopes: key.scopes.iter().map(|s| s.to_string()).collect(),
            rate_limit: key.rate_limit,
            expires_at: key.expires_at.map(|d| d.to_rfc3339()),
            last_used_at: key.last_used_at.map(|d| d.to_rfc3339()),
            is_active: key.is_active,
            created_at: key.created_at.to_rfc3339(),
        }
    }
}

/// Request to update an API key
#[derive(Debug, Deserialize)]
pub struct UpdateApiKeyRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub scopes: Option<Vec<String>>,
    pub rate_limit: Option<u32>,
    pub is_active: Option<bool>,
}

/// Create a new API key
pub async fn create_api_key(
    State(state): State<Arc<AppState>>,
    Path(tenant_external_id): Path<String>,
    Json(req): Json<CreateApiKeyRequest>,
) -> AppResult<Json<CreateApiKeyResponse>> {
    let storage = state.storage.default_storage()?;

    // Get tenant
    let tenant_values = storage
        .list(Tenant::collection_name(), &QueryParams::default())
        .await?;

    let tenant: Tenant = tenant_values
        .into_iter()
        .filter_map(|v| serde_json::from_value(v).ok())
        .find(|t: &Tenant| t.external_id == tenant_external_id)
        .ok_or_else(|| AppError::NotFound("Tenant not found".into()))?;

    // Generate API key
    let (mut api_key, plain_key) = ApiKey::generate(tenant.id, req.name.clone());

    if let Some(desc) = req.description {
        api_key = api_key.with_description(desc);
    }

    if let Some(role_ids) = req.role_ids {
        api_key = api_key.with_roles(role_ids);
    }

    if let Some(scopes) = req.scopes {
        let parsed_scopes: Vec<ApiKeyScope> = scopes
            .iter()
            .filter_map(|s| parse_scope(s))
            .collect();

        if !parsed_scopes.is_empty() {
            api_key = api_key.with_scopes(parsed_scopes);
        }
    }

    if let Some(rate_limit) = req.rate_limit {
        api_key = api_key.with_rate_limit(rate_limit);
    }

    if let Some(expires_at) = req.expires_at {
        api_key = api_key.with_expiry(expires_at);
    }

    // Store the API key
    let value = serde_json::to_value(&api_key)
        .map_err(|e| AppError::Internal(format!("Failed to serialize API key: {}", e)))?;

    storage
        .create(ApiKey::collection_name(), api_key.id, value)
        .await?;

    Ok(Json(CreateApiKeyResponse {
        id: api_key.id,
        name: api_key.name,
        key_prefix: api_key.key_prefix,
        key: plain_key,
        scopes: api_key.scopes.iter().map(|s| s.to_string()).collect(),
        expires_at: api_key.expires_at.map(|d| d.to_rfc3339()),
        created_at: api_key.created_at.to_rfc3339(),
    }))
}

/// List all API keys for a tenant
pub async fn list_api_keys(
    State(state): State<Arc<AppState>>,
    Path(tenant_external_id): Path<String>,
) -> AppResult<Json<Vec<ApiKeyResponse>>> {
    let storage = state.storage.default_storage()?;

    // Get tenant
    let tenant_values = storage
        .list(Tenant::collection_name(), &QueryParams::default())
        .await?;

    let tenant: Tenant = tenant_values
        .into_iter()
        .filter_map(|v| serde_json::from_value(v).ok())
        .find(|t: &Tenant| t.external_id == tenant_external_id)
        .ok_or_else(|| AppError::NotFound("Tenant not found".into()))?;

    // Get API keys for tenant
    let key_values = storage
        .list(ApiKey::collection_name(), &QueryParams::default())
        .await?;

    let keys: Vec<ApiKeyResponse> = key_values
        .into_iter()
        .filter_map(|v| serde_json::from_value::<ApiKey>(v).ok())
        .filter(|k| k.tenant_id == tenant.id)
        .map(|k| k.into())
        .collect();

    Ok(Json(keys))
}

/// Get a specific API key
pub async fn get_api_key(
    State(state): State<Arc<AppState>>,
    Path((tenant_external_id, key_id)): Path<(String, Uuid)>,
) -> AppResult<Json<ApiKeyResponse>> {
    let storage = state.storage.default_storage()?;

    // Get tenant
    let tenant_values = storage
        .list(Tenant::collection_name(), &QueryParams::default())
        .await?;

    let tenant: Tenant = tenant_values
        .into_iter()
        .filter_map(|v| serde_json::from_value(v).ok())
        .find(|t: &Tenant| t.external_id == tenant_external_id)
        .ok_or_else(|| AppError::NotFound("Tenant not found".into()))?;

    // Get the API key
    let key_value = storage
        .read(ApiKey::collection_name(), key_id)
        .await?
        .ok_or_else(|| AppError::NotFound("API key not found".into()))?;

    let api_key: ApiKey = serde_json::from_value(key_value)
        .map_err(|e| AppError::Internal(format!("Failed to parse API key: {}", e)))?;

    // Verify tenant ownership
    if api_key.tenant_id != tenant.id {
        return Err(AppError::NotFound("API key not found".into()));
    }

    Ok(Json(api_key.into()))
}

/// Update an API key
pub async fn update_api_key(
    State(state): State<Arc<AppState>>,
    Path((tenant_external_id, key_id)): Path<(String, Uuid)>,
    Json(req): Json<UpdateApiKeyRequest>,
) -> AppResult<Json<ApiKeyResponse>> {
    let storage = state.storage.default_storage()?;

    // Get tenant
    let tenant_values = storage
        .list(Tenant::collection_name(), &QueryParams::default())
        .await?;

    let tenant: Tenant = tenant_values
        .into_iter()
        .filter_map(|v| serde_json::from_value(v).ok())
        .find(|t: &Tenant| t.external_id == tenant_external_id)
        .ok_or_else(|| AppError::NotFound("Tenant not found".into()))?;

    // Get the existing API key
    let key_value = storage
        .read(ApiKey::collection_name(), key_id)
        .await?
        .ok_or_else(|| AppError::NotFound("API key not found".into()))?;

    let mut api_key: ApiKey = serde_json::from_value(key_value)
        .map_err(|e| AppError::Internal(format!("Failed to parse API key: {}", e)))?;

    // Verify tenant ownership
    if api_key.tenant_id != tenant.id {
        return Err(AppError::NotFound("API key not found".into()));
    }

    // Update fields
    if let Some(name) = req.name {
        api_key.name = name;
    }

    if let Some(description) = req.description {
        api_key.description = Some(description);
    }

    if let Some(scopes) = req.scopes {
        let parsed_scopes: Vec<ApiKeyScope> = scopes
            .iter()
            .filter_map(|s| parse_scope(s))
            .collect();

        if !parsed_scopes.is_empty() {
            api_key.scopes = parsed_scopes;
        }
    }

    if let Some(rate_limit) = req.rate_limit {
        api_key.rate_limit = Some(rate_limit);
    }

    if let Some(is_active) = req.is_active {
        api_key.is_active = is_active;
    }

    api_key.updated_at = Utc::now();

    // Save updates
    let value = serde_json::to_value(&api_key)
        .map_err(|e| AppError::Internal(format!("Failed to serialize API key: {}", e)))?;

    storage
        .update(ApiKey::collection_name(), api_key.id, value)
        .await?;

    Ok(Json(api_key.into()))
}

/// Delete an API key
pub async fn delete_api_key(
    State(state): State<Arc<AppState>>,
    Path((tenant_external_id, key_id)): Path<(String, Uuid)>,
) -> AppResult<Json<serde_json::Value>> {
    let storage = state.storage.default_storage()?;

    // Get tenant
    let tenant_values = storage
        .list(Tenant::collection_name(), &QueryParams::default())
        .await?;

    let tenant: Tenant = tenant_values
        .into_iter()
        .filter_map(|v| serde_json::from_value(v).ok())
        .find(|t: &Tenant| t.external_id == tenant_external_id)
        .ok_or_else(|| AppError::NotFound("Tenant not found".into()))?;

    // Get the API key to verify tenant ownership
    let key_value = storage
        .read(ApiKey::collection_name(), key_id)
        .await?
        .ok_or_else(|| AppError::NotFound("API key not found".into()))?;

    let api_key: ApiKey = serde_json::from_value(key_value)
        .map_err(|e| AppError::Internal(format!("Failed to parse API key: {}", e)))?;

    // Verify tenant ownership
    if api_key.tenant_id != tenant.id {
        return Err(AppError::NotFound("API key not found".into()));
    }

    // Delete the key
    storage
        .delete(ApiKey::collection_name(), key_id)
        .await?;

    Ok(Json(serde_json::json!({ "deleted": true })))
}

/// Revoke (deactivate) an API key
pub async fn revoke_api_key(
    State(state): State<Arc<AppState>>,
    Path((tenant_external_id, key_id)): Path<(String, Uuid)>,
) -> AppResult<Json<ApiKeyResponse>> {
    let storage = state.storage.default_storage()?;

    // Get tenant
    let tenant_values = storage
        .list(Tenant::collection_name(), &QueryParams::default())
        .await?;

    let tenant: Tenant = tenant_values
        .into_iter()
        .filter_map(|v| serde_json::from_value(v).ok())
        .find(|t: &Tenant| t.external_id == tenant_external_id)
        .ok_or_else(|| AppError::NotFound("Tenant not found".into()))?;

    // Get the API key
    let key_value = storage
        .read(ApiKey::collection_name(), key_id)
        .await?
        .ok_or_else(|| AppError::NotFound("API key not found".into()))?;

    let mut api_key: ApiKey = serde_json::from_value(key_value)
        .map_err(|e| AppError::Internal(format!("Failed to parse API key: {}", e)))?;

    // Verify tenant ownership
    if api_key.tenant_id != tenant.id {
        return Err(AppError::NotFound("API key not found".into()));
    }

    // Revoke
    api_key.is_active = false;
    api_key.updated_at = Utc::now();

    let value = serde_json::to_value(&api_key)
        .map_err(|e| AppError::Internal(format!("Failed to serialize API key: {}", e)))?;

    storage
        .update(ApiKey::collection_name(), api_key.id, value)
        .await?;

    Ok(Json(api_key.into()))
}

/// Parse scope string to ApiKeyScope
fn parse_scope(scope: &str) -> Option<ApiKeyScope> {
    match scope.to_lowercase().as_str() {
        "read" => Some(ApiKeyScope::Read),
        "write" => Some(ApiKeyScope::Write),
        "delete" => Some(ApiKeyScope::Delete),
        "admin" => Some(ApiKeyScope::Admin),
        _ => None,
    }
}
