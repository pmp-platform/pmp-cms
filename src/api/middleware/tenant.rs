use std::sync::Arc;

use axum::{
    body::Body,
    extract::{Path, State},
    http::Request,
    middleware::Next,
    response::Response,
};
use uuid::Uuid;

use crate::{
    domain::Tenant,
    error::AppError,
    storage::{QueryParams, StorageExt},
    AppState,
};

#[derive(Debug, Clone)]
pub struct TenantContext {
    pub tenant_id: Uuid,
    pub tenant_external_id: String,
}

pub async fn tenant_middleware(
    State(state): State<Arc<AppState>>,
    Path(tenant_external_id): Path<String>,
    mut request: Request<Body>,
    next: Next,
) -> Result<Response, AppError> {
    let storage = state.storage.default_storage()?;

    let tenants: Vec<Tenant> = storage
        .list_typed(Tenant::collection_name(), &QueryParams::default())
        .await?;

    let tenant = tenants
        .into_iter()
        .find(|t| t.external_id == tenant_external_id)
        .ok_or_else(|| AppError::NotFound(format!("Tenant '{}' not found", tenant_external_id)))?;

    let tenant_context = TenantContext {
        tenant_id: tenant.id,
        tenant_external_id: tenant.external_id,
    };

    request.extensions_mut().insert(tenant_context);

    Ok(next.run(request).await)
}
