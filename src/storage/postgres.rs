use async_trait::async_trait;
use serde::Serialize;
use sqlx::{postgres::PgPoolOptions, PgPool, Postgres, Row, Transaction};
use std::future::Future;
use uuid::Uuid;

use super::traits::{QueryParams, Storage};
use crate::error::{AppError, AppResult};

/// Connection pool statistics
#[derive(Debug, Clone, Serialize)]
pub struct PoolStats {
    /// Current number of connections in the pool
    pub size: u32,
    /// Number of idle connections
    pub num_idle: usize,
    /// Maximum number of connections allowed
    pub max_connections: u32,
    /// Minimum number of connections to maintain
    pub min_connections: u32,
}

/// PostgreSQL storage configuration options
#[derive(Debug, Clone)]
pub struct PostgresOptions {
    pub max_connections: u32,
    pub min_connections: u32,
    pub connect_timeout_secs: u64,
    pub idle_timeout_secs: u64,
    pub run_migrations: bool,
}

impl Default for PostgresOptions {
    fn default() -> Self {
        Self {
            max_connections: 10,
            min_connections: 1,
            connect_timeout_secs: 30,
            idle_timeout_secs: 600,
            run_migrations: true,
        }
    }
}

impl PostgresOptions {
    pub fn from_storage_config(config: &super::StorageConfig) -> Self {
        Self {
            max_connections: config.get_option("max_connections").unwrap_or(10),
            min_connections: config.get_option("min_connections").unwrap_or(1),
            connect_timeout_secs: config.get_option("connect_timeout_secs").unwrap_or(30),
            idle_timeout_secs: config.get_option("idle_timeout_secs").unwrap_or(600),
            run_migrations: config.get_option("run_migrations").unwrap_or(true),
        }
    }
}

/// PostgreSQL-based storage implementation
pub struct PostgresStorage {
    id: String,
    pool: PgPool,
}

impl PostgresStorage {
    /// Create a new PostgreSQL storage with connection pool
    pub async fn new(
        id: impl Into<String>,
        connection_url: &str,
        options: PostgresOptions,
    ) -> AppResult<Self> {
        let id = id.into();

        let pool = PgPoolOptions::new()
            .max_connections(options.max_connections)
            .min_connections(options.min_connections)
            .acquire_timeout(std::time::Duration::from_secs(options.connect_timeout_secs))
            .idle_timeout(std::time::Duration::from_secs(options.idle_timeout_secs))
            .connect(connection_url)
            .await
            .map_err(|e| AppError::Storage(format!("Failed to connect to PostgreSQL: {}", e)))?;

        let storage = Self { id, pool };

        if options.run_migrations {
            storage.run_migrations().await?;
        }

        Ok(storage)
    }

    /// Run database migrations
    async fn run_migrations(&self) -> AppResult<()> {
        let migrations = [
            include_str!("../../migrations/001_initial_schema.sql"),
            include_str!("../../migrations/002_performance_indexes.sql"),
        ];

        for (i, migration_sql) in migrations.iter().enumerate() {
            sqlx::query(migration_sql)
                .execute(&self.pool)
                .await
                .map_err(|e| {
                    AppError::Storage(format!("Migration {} failed: {}", i + 1, e))
                })?;
        }

        tracing::info!("PostgreSQL migrations completed for storage '{}'", self.id);
        Ok(())
    }

    /// Get a reference to the connection pool
    pub fn pool(&self) -> &PgPool {
        &self.pool
    }

    /// Get connection pool statistics
    pub fn pool_stats(&self) -> PoolStats {
        PoolStats {
            size: self.pool.size(),
            num_idle: self.pool.num_idle(),
            max_connections: self.pool.options().get_max_connections(),
            min_connections: self.pool.options().get_min_connections(),
        }
    }

    /// Begin a new transaction
    pub async fn begin_transaction(&self) -> AppResult<Transaction<'_, Postgres>> {
        self.pool
            .begin()
            .await
            .map_err(|e| AppError::Storage(format!("Failed to begin transaction: {}", e)))
    }

    /// Execute operations within a transaction using a callback
    ///
    /// Example:
    /// ```ignore
    /// storage.in_transaction(|mut tx| async move {
    ///     PostgresStorage::create_in_tx(&mut tx, "users", id, &data).await?;
    ///     PostgresStorage::create_in_tx(&mut tx, "roles", role_id, &role_data).await?;
    ///     tx.commit().await.map_err(|e| AppError::Storage(e.to_string()))?;
    ///     Ok(())
    /// }).await?;
    /// ```
    pub async fn in_transaction<F, T>(&self, f: F) -> AppResult<T>
    where
        F: for<'c> FnOnce(Transaction<'c, Postgres>) -> std::pin::Pin<Box<dyn Future<Output = AppResult<T>> + Send + 'c>>,
        T: Send,
    {
        let tx = self.begin_transaction().await?;
        f(tx).await
    }

    /// Create a record within a transaction
    pub async fn create_in_tx(
        tx: &mut Transaction<'_, Postgres>,
        collection: &str,
        id: Uuid,
        data: &serde_json::Value,
    ) -> AppResult<()> {
        sqlx::query(
            r#"
            INSERT INTO storage_data (collection, id, data)
            VALUES ($1, $2, $3)
            "#,
        )
        .bind(collection)
        .bind(id)
        .bind(data)
        .execute(&mut **tx)
        .await
        .map_err(|e| {
            if e.to_string().contains("duplicate key") {
                AppError::Validation(format!(
                    "Record with id {} already exists in {}",
                    id, collection
                ))
            } else {
                AppError::Storage(format!("Failed to create record: {}", e))
            }
        })?;

        Ok(())
    }

    /// Update a record within a transaction
    pub async fn update_in_tx(
        tx: &mut Transaction<'_, Postgres>,
        collection: &str,
        id: Uuid,
        data: &serde_json::Value,
    ) -> AppResult<()> {
        let result = sqlx::query(
            r#"
            UPDATE storage_data
            SET data = $3
            WHERE collection = $1 AND id = $2
            "#,
        )
        .bind(collection)
        .bind(id)
        .bind(data)
        .execute(&mut **tx)
        .await
        .map_err(|e| AppError::Storage(format!("Failed to update record: {}", e)))?;

        if result.rows_affected() == 0 {
            return Err(AppError::NotFound(format!(
                "Record {} not found in {}",
                id, collection
            )));
        }

        Ok(())
    }

    /// Delete a record within a transaction
    pub async fn delete_in_tx(
        tx: &mut Transaction<'_, Postgres>,
        collection: &str,
        id: Uuid,
    ) -> AppResult<bool> {
        let result = sqlx::query(
            r#"
            DELETE FROM storage_data
            WHERE collection = $1 AND id = $2
            "#,
        )
        .bind(collection)
        .bind(id)
        .execute(&mut **tx)
        .await
        .map_err(|e| AppError::Storage(format!("Failed to delete record: {}", e)))?;

        Ok(result.rows_affected() > 0)
    }
}

#[async_trait]
impl Storage for PostgresStorage {
    fn id(&self) -> &str {
        &self.id
    }

    fn storage_type(&self) -> &str {
        "postgres"
    }

    async fn health_check(&self) -> AppResult<bool> {
        sqlx::query("SELECT 1")
            .fetch_one(&self.pool)
            .await
            .map(|_| true)
            .map_err(|e| AppError::Storage(format!("Health check failed: {}", e)))
    }

    async fn create(
        &self,
        collection: &str,
        id: Uuid,
        data: serde_json::Value,
    ) -> AppResult<()> {
        sqlx::query(
            r#"
            INSERT INTO storage_data (collection, id, data)
            VALUES ($1, $2, $3)
            "#,
        )
        .bind(collection)
        .bind(id)
        .bind(&data)
        .execute(&self.pool)
        .await
        .map_err(|e| {
            if e.to_string().contains("duplicate key") {
                AppError::Validation(format!(
                    "Record with id {} already exists in {}",
                    id, collection
                ))
            } else {
                AppError::Storage(format!("Failed to create record: {}", e))
            }
        })?;

        Ok(())
    }

    async fn read(&self, collection: &str, id: Uuid) -> AppResult<Option<serde_json::Value>> {
        let row = sqlx::query(
            r#"
            SELECT data FROM storage_data
            WHERE collection = $1 AND id = $2
            "#,
        )
        .bind(collection)
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::Storage(format!("Failed to read record: {}", e)))?;

        Ok(row.map(|r| r.get("data")))
    }

    async fn update(
        &self,
        collection: &str,
        id: Uuid,
        data: serde_json::Value,
    ) -> AppResult<()> {
        let result = sqlx::query(
            r#"
            UPDATE storage_data
            SET data = $3
            WHERE collection = $1 AND id = $2
            "#,
        )
        .bind(collection)
        .bind(id)
        .bind(&data)
        .execute(&self.pool)
        .await
        .map_err(|e| AppError::Storage(format!("Failed to update record: {}", e)))?;

        if result.rows_affected() == 0 {
            return Err(AppError::NotFound(format!(
                "Record {} not found in {}",
                id, collection
            )));
        }

        Ok(())
    }

    async fn delete(&self, collection: &str, id: Uuid) -> AppResult<bool> {
        let result = sqlx::query(
            r#"
            DELETE FROM storage_data
            WHERE collection = $1 AND id = $2
            "#,
        )
        .bind(collection)
        .bind(id)
        .execute(&self.pool)
        .await
        .map_err(|e| AppError::Storage(format!("Failed to delete record: {}", e)))?;

        Ok(result.rows_affected() > 0)
    }

    async fn list(
        &self,
        collection: &str,
        params: &QueryParams,
    ) -> AppResult<Vec<serde_json::Value>> {
        let limit = params.limit.unwrap_or(100);
        let offset = params.offset.unwrap_or(0);

        let order_column = params.order_by.as_deref().unwrap_or("created_at");
        let order_dir = if params.order_desc { "DESC" } else { "ASC" };

        let query = if params.filter.is_some() {
            format!(
                r#"
                SELECT data FROM storage_data
                WHERE collection = $1 AND data @> $2
                ORDER BY {} {}
                LIMIT $3 OFFSET $4
                "#,
                sanitize_order_column(order_column),
                order_dir
            )
        } else {
            format!(
                r#"
                SELECT data FROM storage_data
                WHERE collection = $1
                ORDER BY {} {}
                LIMIT $2 OFFSET $3
                "#,
                sanitize_order_column(order_column),
                order_dir
            )
        };

        let rows = if let Some(ref filter) = params.filter {
            sqlx::query(&query)
                .bind(collection)
                .bind(filter)
                .bind(limit as i64)
                .bind(offset as i64)
                .fetch_all(&self.pool)
                .await
                .map_err(|e| AppError::Storage(format!("Failed to list records: {}", e)))?
        } else {
            sqlx::query(&query)
                .bind(collection)
                .bind(limit as i64)
                .bind(offset as i64)
                .fetch_all(&self.pool)
                .await
                .map_err(|e| AppError::Storage(format!("Failed to list records: {}", e)))?
        };

        Ok(rows.iter().map(|r| r.get("data")).collect())
    }

    async fn count(&self, collection: &str, params: &QueryParams) -> AppResult<usize> {
        let count: i64 = if let Some(ref filter) = params.filter {
            sqlx::query_scalar(
                r#"
                SELECT COUNT(*) FROM storage_data
                WHERE collection = $1 AND data @> $2
                "#,
            )
            .bind(collection)
            .bind(filter)
            .fetch_one(&self.pool)
            .await
        } else {
            sqlx::query_scalar(
                r#"
                SELECT COUNT(*) FROM storage_data
                WHERE collection = $1
                "#,
            )
            .bind(collection)
            .fetch_one(&self.pool)
            .await
        }
        .map_err(|e| AppError::Storage(format!("Failed to count records: {}", e)))?;

        Ok(count as usize)
    }

    async fn exists(&self, collection: &str, id: Uuid) -> AppResult<bool> {
        let exists: bool = sqlx::query_scalar(
            r#"
            SELECT EXISTS(
                SELECT 1 FROM storage_data
                WHERE collection = $1 AND id = $2
            )
            "#,
        )
        .bind(collection)
        .bind(id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| AppError::Storage(format!("Failed to check existence: {}", e)))?;

        Ok(exists)
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// Sanitize order column to prevent SQL injection
fn sanitize_order_column(column: &str) -> String {
    match column {
        "created_at" | "updated_at" => column.to_string(),
        _ => format!("data->>'{}'", column.replace('\'', "''"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_postgres_options_default() {
        let options = PostgresOptions::default();
        assert_eq!(options.max_connections, 10);
        assert_eq!(options.min_connections, 1);
        assert!(options.run_migrations);
    }

    #[test]
    fn test_sanitize_order_column() {
        assert_eq!(sanitize_order_column("created_at"), "created_at");
        assert_eq!(sanitize_order_column("updated_at"), "updated_at");
        assert_eq!(sanitize_order_column("name"), "data->>'name'");
        assert_eq!(sanitize_order_column("test's"), "data->>'test''s'");
    }
}
