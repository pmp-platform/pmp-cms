use std::sync::Arc;

use crate::error::AppResult;

use super::{FileStorage, Storage, StorageRegistry};

/// Trait for models that can specify their storage backend
pub trait StorageAware {
    /// Get the storage ID for this model (None = use default)
    fn storage_id(&self) -> Option<&str>;
}

/// Resolves storage for models based on their storage_id
pub struct StorageResolver {
    registry: StorageRegistry,
}

impl StorageResolver {
    pub fn new(registry: StorageRegistry) -> Self {
        Self { registry }
    }

    /// Get storage for a model that implements StorageAware
    pub fn for_model<T: StorageAware>(&self, model: &T) -> AppResult<Arc<dyn Storage>> {
        self.registry.get_or_default(model.storage_id())
    }

    /// Get storage by ID or default if None
    pub fn resolve(&self, storage_id: Option<&str>) -> AppResult<Arc<dyn Storage>> {
        self.registry.get_or_default(storage_id)
    }

    /// Get the default storage
    pub fn default_storage(&self) -> AppResult<Arc<dyn Storage>> {
        self.registry.default_storage()
    }

    /// Get storage by specific ID
    pub fn get(&self, storage_id: &str) -> AppResult<Arc<dyn Storage>> {
        self.registry.get(storage_id)
    }

    /// Get file storage by ID or default if None
    pub fn resolve_file_storage(
        &self,
        storage_id: Option<&str>,
    ) -> AppResult<Arc<dyn FileStorage>> {
        self.registry.get_file_storage_or_default(storage_id)
    }

    /// Get file storage by specific ID
    pub fn get_file_storage(&self, storage_id: &str) -> AppResult<Arc<dyn FileStorage>> {
        self.registry.get_file_storage(storage_id)
    }

    /// Get the underlying registry (for registration and health checks)
    pub fn registry(&self) -> &StorageRegistry {
        &self.registry
    }

    /// Get mutable reference to registry (for registration)
    pub fn registry_mut(&mut self) -> &mut StorageRegistry {
        &mut self.registry
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::InMemoryStorage;

    struct TestModel {
        storage_id: Option<String>,
    }

    impl StorageAware for TestModel {
        fn storage_id(&self) -> Option<&str> {
            self.storage_id.as_deref()
        }
    }

    #[tokio::test]
    async fn test_resolve_default() {
        let mut registry = StorageRegistry::new();
        registry.register(Arc::new(InMemoryStorage::new("default")));

        let resolver = StorageResolver::new(registry);
        let storage = resolver.resolve(None).unwrap();

        assert_eq!(storage.id(), "default");
    }

    #[tokio::test]
    async fn test_resolve_specific() {
        let mut registry = StorageRegistry::new();
        registry.register(Arc::new(InMemoryStorage::new("default")));
        registry.register(Arc::new(InMemoryStorage::new("custom")));

        let resolver = StorageResolver::new(registry);
        let storage = resolver.resolve(Some("custom")).unwrap();

        assert_eq!(storage.id(), "custom");
    }

    #[tokio::test]
    async fn test_for_model_with_storage_id() {
        let mut registry = StorageRegistry::new();
        registry.register(Arc::new(InMemoryStorage::new("default")));
        registry.register(Arc::new(InMemoryStorage::new("custom")));

        let resolver = StorageResolver::new(registry);
        let model = TestModel {
            storage_id: Some("custom".to_string()),
        };

        let storage = resolver.for_model(&model).unwrap();
        assert_eq!(storage.id(), "custom");
    }

    #[tokio::test]
    async fn test_for_model_without_storage_id() {
        let mut registry = StorageRegistry::new();
        registry.register(Arc::new(InMemoryStorage::new("default")));

        let resolver = StorageResolver::new(registry);
        let model = TestModel { storage_id: None };

        let storage = resolver.for_model(&model).unwrap();
        assert_eq!(storage.id(), "default");
    }
}
