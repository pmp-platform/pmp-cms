use std::collections::HashMap;
use std::sync::Arc;

use axum::{extract::State, Json};
use serde::Serialize;

use crate::error::AppResult;
use crate::AppState;

/// Storage information response
#[derive(Debug, Serialize)]
pub struct StorageInfo {
    pub id: String,
    pub storage_type: String,
    pub healthy: bool,
}

/// List all registered storages response
#[derive(Debug, Serialize)]
pub struct StorageListResponse {
    pub default_storage: Option<String>,
    pub storages: Vec<StorageInfo>,
}

/// Storage health check response
#[derive(Debug, Serialize)]
pub struct StorageHealthResponse {
    pub all_healthy: bool,
    pub storages: HashMap<String, bool>,
}

/// List all registered storages
pub async fn list_storages(
    State(state): State<Arc<AppState>>,
) -> AppResult<Json<StorageListResponse>> {
    let registry = state.storage.registry();
    let storage_ids = registry.list_storage_ids();

    let mut storages = Vec::with_capacity(storage_ids.len());

    for id in storage_ids {
        if let Ok(storage) = registry.get(id) {
            let healthy = storage.health_check().await.unwrap_or(false);
            storages.push(StorageInfo {
                id: id.to_string(),
                storage_type: storage.storage_type().to_string(),
                healthy,
            });
        }
    }

    let default_storage = state
        .storage
        .default_storage()
        .ok()
        .map(|s| s.id().to_string());

    Ok(Json(StorageListResponse {
        default_storage,
        storages,
    }))
}

/// Check health of all storages
pub async fn storage_health(
    State(state): State<Arc<AppState>>,
) -> AppResult<Json<StorageHealthResponse>> {
    let health_results = state.storage.registry().health_check_all().await;
    let all_healthy = health_results.values().all(|&v| v);

    Ok(Json(StorageHealthResponse {
        all_healthy,
        storages: health_results,
    }))
}

/// Get a specific storage by ID
pub async fn get_storage(
    State(state): State<Arc<AppState>>,
    axum::extract::Path(storage_id): axum::extract::Path<String>,
) -> AppResult<Json<StorageInfo>> {
    let storage = state.storage.get(&storage_id)?;
    let healthy = storage.health_check().await.unwrap_or(false);

    Ok(Json(StorageInfo {
        id: storage.id().to_string(),
        storage_type: storage.storage_type().to_string(),
        healthy,
    }))
}
