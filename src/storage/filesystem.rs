use std::path::PathBuf;

use async_trait::async_trait;
use tokio::fs;
use tokio::io::AsyncWriteExt;
use uuid::Uuid;

use crate::error::{AppError, AppResult};

use super::traits::{FileStorage, QueryParams, Storage};

/// Filesystem-based storage implementation
/// Stores each collection as a directory and each record as a JSON file
pub struct FilesystemStorage {
    id: String,
    base_path: PathBuf,
    pretty_print: bool,
}

impl FilesystemStorage {
    pub async fn new(
        id: impl Into<String>,
        base_path: impl Into<PathBuf>,
        pretty_print: bool,
    ) -> AppResult<Self> {
        let base_path = base_path.into();

        fs::create_dir_all(&base_path).await.map_err(|e| {
            AppError::Storage(format!(
                "Failed to create base directory '{}': {}",
                base_path.display(),
                e
            ))
        })?;

        Ok(Self {
            id: id.into(),
            base_path,
            pretty_print,
        })
    }

    fn collection_path(&self, collection: &str) -> PathBuf {
        self.base_path.join(collection)
    }

    fn record_path(&self, collection: &str, id: Uuid) -> PathBuf {
        self.collection_path(collection).join(format!("{}.json", id))
    }

    async fn ensure_collection_dir(&self, collection: &str) -> AppResult<()> {
        let path = self.collection_path(collection);

        fs::create_dir_all(&path).await.map_err(|e| {
            AppError::Storage(format!(
                "Failed to create collection directory '{}': {}",
                path.display(),
                e
            ))
        })?;

        Ok(())
    }

    fn serialize_data(&self, data: &serde_json::Value) -> AppResult<String> {
        if self.pretty_print {
            serde_json::to_string_pretty(data)
        } else {
            serde_json::to_string(data)
        }
        .map_err(|e| AppError::Storage(format!("Serialization error: {}", e)))
    }

    fn files_path(&self) -> PathBuf {
        self.base_path.join("_files")
    }

    fn tenant_files_path(&self, tenant_id: &str) -> PathBuf {
        self.files_path().join(tenant_id)
    }
}

#[async_trait]
impl Storage for FilesystemStorage {
    fn id(&self) -> &str {
        &self.id
    }

    fn storage_type(&self) -> &str {
        "filesystem"
    }

    async fn health_check(&self) -> AppResult<bool> {
        match fs::metadata(&self.base_path).await {
            Ok(meta) => Ok(meta.is_dir()),
            Err(_) => Ok(false),
        }
    }

    async fn create(
        &self,
        collection: &str,
        id: Uuid,
        data: serde_json::Value,
    ) -> AppResult<()> {
        self.ensure_collection_dir(collection).await?;
        let path = self.record_path(collection, id);

        if path.exists() {
            return Err(AppError::Conflict(format!(
                "Record with id {} already exists",
                id
            )));
        }

        let content = self.serialize_data(&data)?;
        let mut file = fs::File::create(&path).await.map_err(|e| {
            AppError::Storage(format!("Failed to create file '{}': {}", path.display(), e))
        })?;

        file.write_all(content.as_bytes()).await.map_err(|e| {
            AppError::Storage(format!("Failed to write file '{}': {}", path.display(), e))
        })?;

        Ok(())
    }

    async fn read(&self, collection: &str, id: Uuid) -> AppResult<Option<serde_json::Value>> {
        let path = self.record_path(collection, id);

        match fs::read_to_string(&path).await {
            Ok(content) => {
                let data: serde_json::Value = serde_json::from_str(&content)
                    .map_err(|e| AppError::Storage(format!("Failed to parse JSON: {}", e)))?;
                Ok(Some(data))
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(AppError::Storage(format!(
                "Failed to read file '{}': {}",
                path.display(),
                e
            ))),
        }
    }

    async fn update(
        &self,
        collection: &str,
        id: Uuid,
        data: serde_json::Value,
    ) -> AppResult<()> {
        let path = self.record_path(collection, id);

        if !path.exists() {
            return Err(AppError::NotFound(format!(
                "Record with id {} not found",
                id
            )));
        }

        let content = self.serialize_data(&data)?;
        let mut file = fs::File::create(&path).await.map_err(|e| {
            AppError::Storage(format!("Failed to create file '{}': {}", path.display(), e))
        })?;

        file.write_all(content.as_bytes()).await.map_err(|e| {
            AppError::Storage(format!("Failed to write file '{}': {}", path.display(), e))
        })?;

        Ok(())
    }

    async fn delete(&self, collection: &str, id: Uuid) -> AppResult<bool> {
        let path = self.record_path(collection, id);

        match fs::remove_file(&path).await {
            Ok(_) => Ok(true),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
            Err(e) => Err(AppError::Storage(format!(
                "Failed to delete file '{}': {}",
                path.display(),
                e
            ))),
        }
    }

    async fn list(
        &self,
        collection: &str,
        params: &QueryParams,
    ) -> AppResult<Vec<serde_json::Value>> {
        let dir_path = self.collection_path(collection);

        if !dir_path.exists() {
            return Ok(Vec::new());
        }

        let mut entries = fs::read_dir(&dir_path).await.map_err(|e| {
            AppError::Storage(format!(
                "Failed to read directory '{}': {}",
                dir_path.display(),
                e
            ))
        })?;

        let mut items = Vec::new();

        while let Some(entry) = entries.next_entry().await.map_err(|e| {
            AppError::Storage(format!("Failed to read directory entry: {}", e))
        })? {
            let path = entry.path();

            if path.extension().map_or(false, |ext| ext == "json") {
                match fs::read_to_string(&path).await {
                    Ok(content) => {
                        if let Ok(data) = serde_json::from_str::<serde_json::Value>(&content) {
                            items.push(data);
                        }
                    }
                    Err(_) => continue,
                }
            }
        }

        if let Some(order_by) = &params.order_by {
            items.sort_by(|a, b| {
                let val_a = a.get(order_by);
                let val_b = b.get(order_by);
                let cmp = compare_json_values(val_a, val_b);

                if params.order_desc {
                    cmp.reverse()
                } else {
                    cmp
                }
            });
        }

        let offset = params.offset.unwrap_or(0);
        let items: Vec<serde_json::Value> = items
            .into_iter()
            .skip(offset)
            .take(params.limit.unwrap_or(usize::MAX))
            .collect();

        Ok(items)
    }

    async fn count(&self, collection: &str, _params: &QueryParams) -> AppResult<usize> {
        let dir_path = self.collection_path(collection);

        if !dir_path.exists() {
            return Ok(0);
        }

        let mut entries = fs::read_dir(&dir_path).await.map_err(|e| {
            AppError::Storage(format!(
                "Failed to read directory '{}': {}",
                dir_path.display(),
                e
            ))
        })?;

        let mut count = 0;

        while let Some(entry) = entries.next_entry().await.map_err(|e| {
            AppError::Storage(format!("Failed to read directory entry: {}", e))
        })? {
            let path = entry.path();

            if path.extension().map_or(false, |ext| ext == "json") {
                count += 1;
            }
        }

        Ok(count)
    }

    async fn exists(&self, collection: &str, id: Uuid) -> AppResult<bool> {
        let path = self.record_path(collection, id);
        Ok(path.exists())
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

#[async_trait]
impl FileStorage for FilesystemStorage {
    fn id(&self) -> &str {
        &self.id
    }

    fn storage_type(&self) -> &str {
        "filesystem"
    }

    async fn health_check(&self) -> AppResult<bool> {
        match fs::metadata(&self.base_path).await {
            Ok(meta) => Ok(meta.is_dir()),
            Err(_) => Ok(false),
        }
    }

    async fn store_file(
        &self,
        tenant_id: &str,
        filename: &str,
        data: &[u8],
    ) -> AppResult<String> {
        let tenant_dir = self.tenant_files_path(tenant_id);

        fs::create_dir_all(&tenant_dir).await.map_err(|e| {
            AppError::Storage(format!(
                "Failed to create tenant files directory '{}': {}",
                tenant_dir.display(),
                e
            ))
        })?;

        let file_id = Uuid::new_v4();
        let extension = std::path::Path::new(filename)
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("");

        let storage_filename = if extension.is_empty() {
            file_id.to_string()
        } else {
            format!("{}.{}", file_id, extension)
        };

        let file_path = tenant_dir.join(&storage_filename);
        let storage_path = format!("{}/{}", tenant_id, storage_filename);

        let mut file = fs::File::create(&file_path).await.map_err(|e| {
            AppError::Storage(format!("Failed to create file '{}': {}", file_path.display(), e))
        })?;

        file.write_all(data).await.map_err(|e| {
            AppError::Storage(format!("Failed to write file '{}': {}", file_path.display(), e))
        })?;

        Ok(storage_path)
    }

    async fn get_file(&self, path: &str) -> AppResult<Vec<u8>> {
        let full_path = self.files_path().join(path);

        fs::read(&full_path).await.map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                AppError::NotFound(format!("File not found: {}", path))
            } else {
                AppError::Storage(format!("Failed to read file '{}': {}", full_path.display(), e))
            }
        })
    }

    async fn delete_file(&self, path: &str) -> AppResult<bool> {
        let full_path = self.files_path().join(path);

        match fs::remove_file(&full_path).await {
            Ok(_) => Ok(true),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
            Err(e) => Err(AppError::Storage(format!(
                "Failed to delete file '{}': {}",
                full_path.display(),
                e
            ))),
        }
    }

    async fn file_exists(&self, path: &str) -> AppResult<bool> {
        let full_path = self.files_path().join(path);
        Ok(full_path.exists())
    }
}

fn compare_json_values(
    a: Option<&serde_json::Value>,
    b: Option<&serde_json::Value>,
) -> std::cmp::Ordering {
    use std::cmp::Ordering;

    match (a, b) {
        (None, None) => Ordering::Equal,
        (None, Some(_)) => Ordering::Less,
        (Some(_), None) => Ordering::Greater,
        (Some(a), Some(b)) => {
            if let (Some(a_str), Some(b_str)) = (a.as_str(), b.as_str()) {
                return a_str.cmp(b_str);
            }

            if let (Some(a_num), Some(b_num)) = (a.as_f64(), b.as_f64()) {
                return a_num.partial_cmp(&b_num).unwrap_or(Ordering::Equal);
            }

            if let (Some(a_bool), Some(b_bool)) = (a.as_bool(), b.as_bool()) {
                return a_bool.cmp(&b_bool);
            }

            Ordering::Equal
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::StorageExt;
    use serde::{Deserialize, Serialize};
    use tempfile::TempDir;

    #[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
    struct TestItem {
        id: Uuid,
        name: String,
        value: i32,
    }

    async fn create_test_storage() -> (FilesystemStorage, TempDir) {
        let temp_dir = TempDir::new().unwrap();
        let storage = FilesystemStorage::new("test", temp_dir.path(), true)
            .await
            .unwrap();
        (storage, temp_dir)
    }

    #[tokio::test]
    async fn test_create_and_read() {
        let (storage, _temp_dir) = create_test_storage().await;
        let id = Uuid::new_v4();
        let item = TestItem {
            id,
            name: "test".to_string(),
            value: 42,
        };

        storage.create_typed("items", id, &item).await.unwrap();
        let read: Option<TestItem> = storage.read_typed("items", id).await.unwrap();

        assert_eq!(read, Some(item));
    }

    #[tokio::test]
    async fn test_create_duplicate_fails() {
        let (storage, _temp_dir) = create_test_storage().await;
        let id = Uuid::new_v4();
        let item = TestItem {
            id,
            name: "test".to_string(),
            value: 42,
        };

        storage.create_typed("items", id, &item).await.unwrap();
        let result = storage.create_typed("items", id, &item).await;

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_update() {
        let (storage, _temp_dir) = create_test_storage().await;
        let id = Uuid::new_v4();
        let item = TestItem {
            id,
            name: "test".to_string(),
            value: 42,
        };

        storage.create_typed("items", id, &item).await.unwrap();

        let updated = TestItem {
            id,
            name: "updated".to_string(),
            value: 100,
        };
        storage.update_typed("items", id, &updated).await.unwrap();

        let read: Option<TestItem> = storage.read_typed("items", id).await.unwrap();
        assert_eq!(read, Some(updated));
    }

    #[tokio::test]
    async fn test_update_nonexistent_fails() {
        let (storage, _temp_dir) = create_test_storage().await;
        let id = Uuid::new_v4();
        let item = TestItem {
            id,
            name: "test".to_string(),
            value: 42,
        };

        let result = storage.update_typed("items", id, &item).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_delete() {
        let (storage, _temp_dir) = create_test_storage().await;
        let id = Uuid::new_v4();
        let item = TestItem {
            id,
            name: "test".to_string(),
            value: 42,
        };

        storage.create_typed("items", id, &item).await.unwrap();
        let deleted = storage.delete("items", id).await.unwrap();

        assert!(deleted);

        let read: Option<TestItem> = storage.read_typed("items", id).await.unwrap();
        assert!(read.is_none());
    }

    #[tokio::test]
    async fn test_delete_nonexistent() {
        let (storage, _temp_dir) = create_test_storage().await;
        let id = Uuid::new_v4();

        let deleted = storage.delete("items", id).await.unwrap();
        assert!(!deleted);
    }

    #[tokio::test]
    async fn test_list() {
        let (storage, _temp_dir) = create_test_storage().await;

        for i in 0..5 {
            let id = Uuid::new_v4();
            let item = TestItem {
                id,
                name: format!("item_{}", i),
                value: i,
            };
            storage.create_typed("items", id, &item).await.unwrap();
        }

        let items: Vec<TestItem> = storage
            .list_typed("items", &QueryParams::default())
            .await
            .unwrap();

        assert_eq!(items.len(), 5);
    }

    #[tokio::test]
    async fn test_list_empty_collection() {
        let (storage, _temp_dir) = create_test_storage().await;

        let items: Vec<TestItem> = storage
            .list_typed("nonexistent", &QueryParams::default())
            .await
            .unwrap();

        assert!(items.is_empty());
    }

    #[tokio::test]
    async fn test_list_with_pagination() {
        let (storage, _temp_dir) = create_test_storage().await;

        for i in 0..10 {
            let id = Uuid::new_v4();
            let item = TestItem {
                id,
                name: format!("item_{:02}", i),
                value: i,
            };
            storage.create_typed("items", id, &item).await.unwrap();
        }

        let params = QueryParams {
            limit: Some(3),
            offset: Some(2),
            order_by: Some("name".to_string()),
            ..Default::default()
        };
        let items: Vec<TestItem> = storage.list_typed("items", &params).await.unwrap();

        assert_eq!(items.len(), 3);
    }

    #[tokio::test]
    async fn test_count() {
        let (storage, _temp_dir) = create_test_storage().await;

        for i in 0..5 {
            let id = Uuid::new_v4();
            let item = TestItem {
                id,
                name: format!("item_{}", i),
                value: i,
            };
            storage.create_typed("items", id, &item).await.unwrap();
        }

        let count = storage.count("items", &QueryParams::default()).await.unwrap();
        assert_eq!(count, 5);
    }

    #[tokio::test]
    async fn test_exists() {
        let (storage, _temp_dir) = create_test_storage().await;
        let id = Uuid::new_v4();
        let item = TestItem {
            id,
            name: "test".to_string(),
            value: 42,
        };

        assert!(!storage.exists("items", id).await.unwrap());

        storage.create_typed("items", id, &item).await.unwrap();

        assert!(storage.exists("items", id).await.unwrap());
    }

    #[tokio::test]
    async fn test_health_check() {
        let (storage, _temp_dir) = create_test_storage().await;
        assert!(Storage::health_check(&storage).await.unwrap());
    }

    #[tokio::test]
    async fn test_storage_metadata() {
        let (storage, _temp_dir) = create_test_storage().await;
        assert_eq!(Storage::id(&storage), "test");
        assert_eq!(Storage::storage_type(&storage), "filesystem");
    }
}
