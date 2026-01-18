//! StorageAware trait implementations for domain models

use crate::storage::StorageAware;

use super::{Category, EntityType, Environment, Role, Tag, Tenant, User, UserGroup, Workflow};

impl StorageAware for Tenant {
    fn storage_id(&self) -> Option<&str> {
        self.storage_id.as_deref()
    }
}

impl StorageAware for Environment {
    fn storage_id(&self) -> Option<&str> {
        self.storage_id.as_deref()
    }
}

impl StorageAware for User {
    fn storage_id(&self) -> Option<&str> {
        self.storage_id.as_deref()
    }
}

impl StorageAware for Role {
    fn storage_id(&self) -> Option<&str> {
        self.storage_id.as_deref()
    }
}

impl StorageAware for UserGroup {
    fn storage_id(&self) -> Option<&str> {
        self.storage_id.as_deref()
    }
}

impl StorageAware for Tag {
    fn storage_id(&self) -> Option<&str> {
        self.storage_id.as_deref()
    }
}

impl StorageAware for Category {
    fn storage_id(&self) -> Option<&str> {
        self.storage_id.as_deref()
    }
}

impl StorageAware for EntityType {
    fn storage_id(&self) -> Option<&str> {
        self.storage_id.as_deref()
    }
}

impl StorageAware for Workflow {
    fn storage_id(&self) -> Option<&str> {
        self.storage_id.as_deref()
    }
}
