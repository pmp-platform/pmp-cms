//! PostgreSQL Storage Integration Tests
//!
//! These tests require a PostgreSQL database to be running.
//! Set the DATABASE_URL environment variable to run these tests:
//!
//! ```bash
//! DATABASE_URL=postgres://user:pass@localhost/pmp_cms_test cargo test --test postgres_integration
//! ```
//!
//! Or use docker:
//! ```bash
//! docker run -d --name pmp-pg -e POSTGRES_PASSWORD=test -e POSTGRES_DB=pmp_cms_test -p 5432:5432 postgres:15
//! DATABASE_URL=postgres://postgres:test@localhost/pmp_cms_test cargo test --test postgres_integration
//! ```

use pmp_cms::storage::{PostgresOptions, PostgresStorage, QueryParams, Storage};
use serde_json::json;
use uuid::Uuid;

fn get_database_url() -> Option<String> {
    std::env::var("DATABASE_URL").ok()
}

async fn create_test_storage() -> Option<PostgresStorage> {
    let url = get_database_url()?;

    let options = PostgresOptions {
        max_connections: 2,
        min_connections: 1,
        connect_timeout_secs: 5,
        idle_timeout_secs: 60,
        run_migrations: true,
    };

    PostgresStorage::new("test-storage", &url, options).await.ok()
}

async fn cleanup_collection(storage: &PostgresStorage, collection: &str) {
    // Clean up test data
    let items = storage
        .list(collection, &QueryParams::default())
        .await
        .unwrap_or_default();

    for item in items {
        if let Some(id) = item.get("id").and_then(|v| v.as_str()) {
            if let Ok(uuid) = Uuid::parse_str(id) {
                let _ = storage.delete(collection, uuid).await;
            }
        }
    }
}

#[tokio::test]
async fn test_postgres_health_check() {
    let Some(storage) = create_test_storage().await else {
        eprintln!("Skipping test: DATABASE_URL not set");
        return;
    };

    let healthy = storage.health_check().await.unwrap();
    assert!(healthy);
}

#[tokio::test]
async fn test_postgres_create_and_read() {
    let Some(storage) = create_test_storage().await else {
        eprintln!("Skipping test: DATABASE_URL not set");
        return;
    };

    let collection = "test_items";
    cleanup_collection(&storage, collection).await;

    let id = Uuid::new_v4();
    let data = json!({
        "id": id.to_string(),
        "name": "Test Item",
        "value": 42
    });

    // Create
    storage.create(collection, id, data.clone()).await.unwrap();

    // Read
    let result = storage.read(collection, id).await.unwrap();
    assert!(result.is_some());

    let read_data = result.unwrap();
    assert_eq!(read_data["name"], "Test Item");
    assert_eq!(read_data["value"], 42);

    // Cleanup
    storage.delete(collection, id).await.unwrap();
}

#[tokio::test]
async fn test_postgres_update() {
    let Some(storage) = create_test_storage().await else {
        eprintln!("Skipping test: DATABASE_URL not set");
        return;
    };

    let collection = "test_items";
    let id = Uuid::new_v4();

    let data = json!({
        "id": id.to_string(),
        "name": "Original",
        "value": 1
    });

    storage.create(collection, id, data).await.unwrap();

    // Update
    let updated_data = json!({
        "id": id.to_string(),
        "name": "Updated",
        "value": 2
    });

    storage
        .update(collection, id, updated_data.clone())
        .await
        .unwrap();

    // Verify
    let result = storage.read(collection, id).await.unwrap().unwrap();
    assert_eq!(result["name"], "Updated");
    assert_eq!(result["value"], 2);

    // Cleanup
    storage.delete(collection, id).await.unwrap();
}

#[tokio::test]
async fn test_postgres_delete() {
    let Some(storage) = create_test_storage().await else {
        eprintln!("Skipping test: DATABASE_URL not set");
        return;
    };

    let collection = "test_items";
    let id = Uuid::new_v4();

    let data = json!({
        "id": id.to_string(),
        "name": "To Delete"
    });

    storage.create(collection, id, data).await.unwrap();

    // Delete
    let deleted = storage.delete(collection, id).await.unwrap();
    assert!(deleted);

    // Verify
    let result = storage.read(collection, id).await.unwrap();
    assert!(result.is_none());

    // Delete non-existent
    let deleted_again = storage.delete(collection, id).await.unwrap();
    assert!(!deleted_again);
}

#[tokio::test]
async fn test_postgres_list() {
    let Some(storage) = create_test_storage().await else {
        eprintln!("Skipping test: DATABASE_URL not set");
        return;
    };

    let collection = "test_list_items";
    cleanup_collection(&storage, collection).await;

    // Create multiple items
    let mut ids = Vec::new();

    for i in 0..5 {
        let id = Uuid::new_v4();
        ids.push(id);

        let data = json!({
            "id": id.to_string(),
            "name": format!("Item {}", i),
            "order": i
        });
        storage.create(collection, id, data).await.unwrap();
    }

    // List all
    let items = storage
        .list(collection, &QueryParams::default())
        .await
        .unwrap();
    assert_eq!(items.len(), 5);

    // List with pagination
    let params = QueryParams {
        limit: Some(2),
        offset: Some(0),
        ..Default::default()
    };

    let items = storage.list(collection, &params).await.unwrap();
    assert_eq!(items.len(), 2);

    // Cleanup
    for id in ids {
        storage.delete(collection, id).await.unwrap();
    }
}

#[tokio::test]
async fn test_postgres_count() {
    let Some(storage) = create_test_storage().await else {
        eprintln!("Skipping test: DATABASE_URL not set");
        return;
    };

    let collection = "test_count_items";
    cleanup_collection(&storage, collection).await;

    // Create items
    let mut ids = Vec::new();

    for i in 0..3 {
        let id = Uuid::new_v4();
        ids.push(id);

        let data = json!({
            "id": id.to_string(),
            "index": i
        });
        storage.create(collection, id, data).await.unwrap();
    }

    let count = storage
        .count(collection, &QueryParams::default())
        .await
        .unwrap();
    assert_eq!(count, 3);

    // Cleanup
    for id in ids {
        storage.delete(collection, id).await.unwrap();
    }
}

#[tokio::test]
async fn test_postgres_exists() {
    let Some(storage) = create_test_storage().await else {
        eprintln!("Skipping test: DATABASE_URL not set");
        return;
    };

    let collection = "test_exists";
    let id = Uuid::new_v4();

    // Should not exist
    let exists = storage.exists(collection, id).await.unwrap();
    assert!(!exists);

    // Create
    let data = json!({ "id": id.to_string() });
    storage.create(collection, id, data).await.unwrap();

    // Should exist
    let exists = storage.exists(collection, id).await.unwrap();
    assert!(exists);

    // Cleanup
    storage.delete(collection, id).await.unwrap();
}

#[tokio::test]
async fn test_postgres_duplicate_create_fails() {
    let Some(storage) = create_test_storage().await else {
        eprintln!("Skipping test: DATABASE_URL not set");
        return;
    };

    let collection = "test_duplicate";
    let id = Uuid::new_v4();

    let data = json!({ "id": id.to_string(), "name": "First" });
    storage.create(collection, id, data).await.unwrap();

    // Try to create duplicate
    let data2 = json!({ "id": id.to_string(), "name": "Second" });
    let result = storage.create(collection, id, data2).await;
    assert!(result.is_err());

    // Cleanup
    storage.delete(collection, id).await.unwrap();
}

#[tokio::test]
async fn test_postgres_transaction() {
    let Some(storage) = create_test_storage().await else {
        eprintln!("Skipping test: DATABASE_URL not set");
        return;
    };

    let collection = "test_transaction";
    cleanup_collection(&storage, collection).await;

    let id1 = Uuid::new_v4();
    let id2 = Uuid::new_v4();

    // Successful transaction
    let result: Result<(), pmp_cms::error::AppError> = storage
        .in_transaction(|mut tx| {
            Box::pin(async move {
                let data1 = json!({ "id": id1.to_string(), "name": "Item 1" });
                PostgresStorage::create_in_tx(&mut tx, collection, id1, &data1).await?;

                let data2 = json!({ "id": id2.to_string(), "name": "Item 2" });
                PostgresStorage::create_in_tx(&mut tx, collection, id2, &data2).await?;

                tx.commit()
                    .await
                    .map_err(|e| pmp_cms::error::AppError::Storage(e.to_string()))?;
                Ok(())
            })
        })
        .await;

    assert!(result.is_ok());

    // Verify both items exist
    assert!(storage.exists(collection, id1).await.unwrap());
    assert!(storage.exists(collection, id2).await.unwrap());

    // Cleanup
    storage.delete(collection, id1).await.unwrap();
    storage.delete(collection, id2).await.unwrap();
}
