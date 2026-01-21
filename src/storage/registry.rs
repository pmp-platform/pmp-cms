use std::{collections::HashMap, sync::Arc};

use crate::error::{AppError, AppResult};

use super::traits::{FileStorage, Storage};

/// Registry for managing multiple storage backends
#[derive(Clone)]
pub struct StorageRegistry {
    storages: HashMap<String, Arc<dyn Storage>>,
    file_storages: HashMap<String, Arc<dyn FileStorage>>,
    default_storage_id: Option<String>,
}

impl StorageRegistry {
    pub fn new() -> Self {
        Self {
            storages: HashMap::new(),
            file_storages: HashMap::new(),
            default_storage_id: None,
        }
    }

    /// Register a storage backend
    pub fn register(&mut self, storage: Arc<dyn Storage>) {
        let id = storage.id().to_string();

        if self.default_storage_id.is_none() {
            self.default_storage_id = Some(id.clone());
        }
        self.storages.insert(id, storage);
    }

    /// Register a file storage backend
    pub fn register_file_storage(&mut self, storage: Arc<dyn FileStorage>) {
        let id = storage.id().to_string();
        self.file_storages.insert(id, storage);
    }

    /// Set the default storage
    pub fn set_default(&mut self, storage_id: &str) -> AppResult<()> {
        if !self.storages.contains_key(storage_id) {
            return Err(AppError::NotFound(format!(
                "Storage '{}' not found",
                storage_id
            )));
        }
        self.default_storage_id = Some(storage_id.to_string());
        Ok(())
    }

    /// Get a storage by ID
    pub fn get(&self, storage_id: &str) -> AppResult<Arc<dyn Storage>> {
        self.storages
            .get(storage_id)
            .cloned()
            .ok_or_else(|| AppError::NotFound(format!("Storage '{}' not found", storage_id)))
    }

    /// Get the default storage
    pub fn default_storage(&self) -> AppResult<Arc<dyn Storage>> {
        let id = self
            .default_storage_id
            .as_ref()
            .ok_or_else(|| AppError::Storage("No default storage configured".to_string()))?;

        self.get(id)
    }

    /// Get storage by ID or default if None
    pub fn get_or_default(&self, storage_id: Option<&str>) -> AppResult<Arc<dyn Storage>> {
        match storage_id {
            Some(id) => self.get(id),
            None => self.default_storage(),
        }
    }

    /// Get a file storage by ID
    pub fn get_file_storage(&self, storage_id: &str) -> AppResult<Arc<dyn FileStorage>> {
        self.file_storages
            .get(storage_id)
            .cloned()
            .ok_or_else(|| {
                AppError::NotFound(format!("File storage '{}' not found", storage_id))
            })
    }

    /// Get file storage by ID or default file storage if None
    pub fn get_file_storage_or_default(
        &self,
        storage_id: Option<&str>,
    ) -> AppResult<Arc<dyn FileStorage>> {
        match storage_id {
            Some(id) => self.get_file_storage(id),
            None => {
                let id = self
                    .default_storage_id
                    .as_ref()
                    .ok_or_else(|| AppError::Storage("No default storage configured".to_string()))?;

                self.get_file_storage(id)
            }
        }
    }

    /// List all registered storage IDs
    pub fn list_storage_ids(&self) -> Vec<&str> {
        self.storages.keys().map(|s| s.as_str()).collect()
    }

    /// Check health of all storages
    pub async fn health_check_all(&self) -> HashMap<String, bool> {
        let mut results = HashMap::new();

        for (id, storage) in &self.storages {
            let healthy = storage.health_check().await.unwrap_or(false);
            results.insert(id.clone(), healthy);
        }

        results
    }
}

impl Default for StorageRegistry {
    fn default() -> Self {
        Self::new()
    }
}
