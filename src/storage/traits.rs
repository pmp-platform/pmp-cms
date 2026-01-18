use async_trait::async_trait;
use std::any::Any;
use uuid::Uuid;

use crate::error::AppResult;

/// Query parameters for filtering and pagination
#[derive(Debug, Clone, Default)]
pub struct QueryParams {
    pub filter: Option<serde_json::Value>,
    pub limit: Option<usize>,
    pub offset: Option<usize>,
    pub order_by: Option<String>,
    pub order_desc: bool,
}

/// Generic storage trait for CRUD operations using JSON values
#[async_trait]
pub trait Storage: Send + Sync {
    /// Get storage identifier
    fn id(&self) -> &str;

    /// Get storage type name
    fn storage_type(&self) -> &str;

    /// Check if storage is healthy
    async fn health_check(&self) -> AppResult<bool>;

    /// Create a new record
    async fn create(
        &self,
        collection: &str,
        id: Uuid,
        data: serde_json::Value,
    ) -> AppResult<()>;

    /// Read a record by ID
    async fn read(&self, collection: &str, id: Uuid) -> AppResult<Option<serde_json::Value>>;

    /// Update an existing record
    async fn update(
        &self,
        collection: &str,
        id: Uuid,
        data: serde_json::Value,
    ) -> AppResult<()>;

    /// Delete a record by ID
    async fn delete(&self, collection: &str, id: Uuid) -> AppResult<bool>;

    /// List records with optional filtering
    async fn list(
        &self,
        collection: &str,
        params: &QueryParams,
    ) -> AppResult<Vec<serde_json::Value>>;

    /// Count records in collection
    async fn count(&self, collection: &str, params: &QueryParams) -> AppResult<usize>;

    /// Check if record exists
    async fn exists(&self, collection: &str, id: Uuid) -> AppResult<bool>;

    /// Get as Any for downcasting
    fn as_any(&self) -> &dyn Any;
}

/// Extension trait for typed storage operations
#[async_trait]
pub trait StorageExt: Storage {
    async fn create_typed<T>(&self, collection: &str, id: Uuid, data: &T) -> AppResult<()>
    where
        T: serde::Serialize + Send + Sync,
    {
        let value = serde_json::to_value(data)
            .map_err(|e| crate::error::AppError::Storage(format!("Serialization error: {}", e)))?;
        self.create(collection, id, value).await
    }

    async fn read_typed<T>(&self, collection: &str, id: Uuid) -> AppResult<Option<T>>
    where
        T: serde::de::DeserializeOwned + Send,
    {
        match self.read(collection, id).await? {
            Some(value) => {
                let item = serde_json::from_value(value).map_err(|e| {
                    crate::error::AppError::Storage(format!("Deserialization error: {}", e))
                })?;
                Ok(Some(item))
            }
            None => Ok(None),
        }
    }

    async fn update_typed<T>(&self, collection: &str, id: Uuid, data: &T) -> AppResult<()>
    where
        T: serde::Serialize + Send + Sync,
    {
        let value = serde_json::to_value(data)
            .map_err(|e| crate::error::AppError::Storage(format!("Serialization error: {}", e)))?;
        self.update(collection, id, value).await
    }

    async fn list_typed<T>(&self, collection: &str, params: &QueryParams) -> AppResult<Vec<T>>
    where
        T: serde::de::DeserializeOwned + Send,
    {
        let values = self.list(collection, params).await?;
        values
            .into_iter()
            .map(|v| {
                serde_json::from_value(v).map_err(|e| {
                    crate::error::AppError::Storage(format!("Deserialization error: {}", e))
                })
            })
            .collect()
    }
}

impl<T: Storage + ?Sized> StorageExt for T {}

/// Trait for file/blob storage operations (filesystem, S3, etc.)
#[async_trait]
pub trait FileStorage: Send + Sync {
    /// Get storage identifier
    fn id(&self) -> &str;

    /// Get storage type name
    fn storage_type(&self) -> &str;

    /// Check if storage is healthy
    async fn health_check(&self) -> AppResult<bool>;

    /// Store a file and return the storage path/key
    async fn store_file(
        &self,
        tenant_id: &str,
        filename: &str,
        data: &[u8],
    ) -> AppResult<String>;

    /// Retrieve a file by its storage path/key
    async fn get_file(&self, path: &str) -> AppResult<Vec<u8>>;

    /// Delete a file by its storage path/key
    async fn delete_file(&self, path: &str) -> AppResult<bool>;

    /// Check if a file exists
    async fn file_exists(&self, path: &str) -> AppResult<bool>;
}
