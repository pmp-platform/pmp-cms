use serde::Deserialize;
use uuid::Uuid;

#[derive(Deserialize)]
pub struct TenantPath {
    pub tenant_external_id: String,
}

#[derive(Deserialize)]
pub struct TenantResourcePath {
    pub tenant_external_id: String,
    pub id: Uuid,
}

#[derive(Deserialize)]
pub struct TenantVersionPath {
    pub tenant_external_id: String,
    pub id: Uuid,
    pub version: u32,
}
