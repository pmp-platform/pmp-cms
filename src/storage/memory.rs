use std::{
    collections::HashMap,
    sync::{Arc, RwLock},
};

use async_trait::async_trait;
use uuid::Uuid;

use crate::error::{AppError, AppResult};

use super::traits::{QueryParams, Storage};

type CollectionData = HashMap<Uuid, serde_json::Value>;

/// In-memory storage implementation for development and testing
pub struct InMemoryStorage {
    id: String,
    data: Arc<RwLock<HashMap<String, CollectionData>>>,
}

impl InMemoryStorage {
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            data: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    fn get_collection(&self, collection: &str) -> AppResult<CollectionData> {
        let data = self
            .data
            .read()
            .map_err(|e| AppError::Storage(format!("Failed to acquire read lock: {}", e)))?;

        Ok(data.get(collection).cloned().unwrap_or_default())
    }

    fn with_collection_mut<F, R>(&self, collection: &str, f: F) -> AppResult<R>
    where
        F: FnOnce(&mut CollectionData) -> AppResult<R>,
    {
        let mut data = self
            .data
            .write()
            .map_err(|e| AppError::Storage(format!("Failed to acquire write lock: {}", e)))?;

        let col = data.entry(collection.to_string()).or_default();
        f(col)
    }
}

#[async_trait]
impl Storage for InMemoryStorage {
    fn id(&self) -> &str {
        &self.id
    }

    fn storage_type(&self) -> &str {
        "memory"
    }

    async fn health_check(&self) -> AppResult<bool> {
        Ok(true)
    }

    async fn create(
        &self,
        collection: &str,
        id: Uuid,
        data: serde_json::Value,
    ) -> AppResult<()> {
        self.with_collection_mut(collection, |col| {
            if col.contains_key(&id) {
                return Err(AppError::Conflict(format!(
                    "Record with id {} already exists",
                    id
                )));
            }
            col.insert(id, data);
            Ok(())
        })
    }

    async fn read(&self, collection: &str, id: Uuid) -> AppResult<Option<serde_json::Value>> {
        let col = self.get_collection(collection)?;
        Ok(col.get(&id).cloned())
    }

    async fn update(
        &self,
        collection: &str,
        id: Uuid,
        data: serde_json::Value,
    ) -> AppResult<()> {
        self.with_collection_mut(collection, |col| {
            if !col.contains_key(&id) {
                return Err(AppError::NotFound(format!(
                    "Record with id {} not found",
                    id
                )));
            }
            col.insert(id, data);
            Ok(())
        })
    }

    async fn delete(&self, collection: &str, id: Uuid) -> AppResult<bool> {
        self.with_collection_mut(collection, |col| Ok(col.remove(&id).is_some()))
    }

    async fn list(
        &self,
        collection: &str,
        params: &QueryParams,
    ) -> AppResult<Vec<serde_json::Value>> {
        let col = self.get_collection(collection)?;
        let mut items: Vec<(Uuid, serde_json::Value)> = col.into_iter().collect();

        if let Some(order_by) = &params.order_by {
            items.sort_by(|a, b| {
                let val_a = a.1.get(order_by);
                let val_b = b.1.get(order_by);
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
            .map(|(_, v)| v)
            .collect();

        Ok(items)
    }

    async fn count(&self, collection: &str, _params: &QueryParams) -> AppResult<usize> {
        let col = self.get_collection(collection)?;
        Ok(col.len())
    }

    async fn exists(&self, collection: &str, id: Uuid) -> AppResult<bool> {
        let col = self.get_collection(collection)?;
        Ok(col.contains_key(&id))
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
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

    #[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
    struct TestItem {
        id: Uuid,
        name: String,
        value: i32,
    }

    #[tokio::test]
    async fn test_create_and_read() {
        let storage = InMemoryStorage::new("test");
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
    async fn test_update() {
        let storage = InMemoryStorage::new("test");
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
    async fn test_delete() {
        let storage = InMemoryStorage::new("test");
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
    async fn test_list() {
        let storage = InMemoryStorage::new("test");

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
    async fn test_list_with_pagination() {
        let storage = InMemoryStorage::new("test");

        for i in 0..10 {
            let id = Uuid::new_v4();
            let item = TestItem {
                id,
                name: format!("item_{}", i),
                value: i,
            };
            storage.create_typed("items", id, &item).await.unwrap();
        }

        let params = QueryParams {
            limit: Some(3),
            offset: Some(2),
            ..Default::default()
        };
        let items: Vec<TestItem> = storage.list_typed("items", &params).await.unwrap();

        assert_eq!(items.len(), 3);
    }
}
