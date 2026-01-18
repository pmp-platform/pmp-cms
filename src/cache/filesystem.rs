use std::{
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use tokio::{
    fs,
    io::{AsyncReadExt, AsyncWriteExt},
};

use crate::error::{AppError, AppResult};

use super::traits::{Cache, CacheStats};

/// Stored cache entry with metadata
#[derive(Debug, Serialize, Deserialize)]
struct StoredEntry {
    value: serde_json::Value,
    expires_at: Option<u64>, // Unix timestamp in seconds
    created_at: u64,
}

impl StoredEntry {
    fn new(value: serde_json::Value, ttl: Option<Duration>) -> Self {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();

        let expires_at = ttl.map(|d| now + d.as_secs());

        Self {
            value,
            expires_at,
            created_at: now,
        }
    }

    fn is_expired(&self) -> bool {
        if let Some(expires_at) = self.expires_at {
            let now = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_secs();
            return now > expires_at;
        }
        false
    }
}

/// Filesystem-based cache implementation with TTL support
pub struct FilesystemCache {
    id: String,
    base_path: PathBuf,
    default_ttl: Option<Duration>,
    hits: AtomicU64,
    misses: AtomicU64,
}

impl FilesystemCache {
    pub async fn new(id: impl Into<String>, path: impl Into<PathBuf>) -> AppResult<Self> {
        let base_path = path.into();

        fs::create_dir_all(&base_path).await.map_err(|e| {
            AppError::Storage(format!("Failed to create cache directory: {}", e))
        })?;

        Ok(Self {
            id: id.into(),
            base_path,
            default_ttl: Some(Duration::from_secs(3600)),
            hits: AtomicU64::new(0),
            misses: AtomicU64::new(0),
        })
    }

    pub fn with_ttl(mut self, ttl: Option<Duration>) -> Self {
        self.default_ttl = ttl;
        self
    }

    fn key_to_path(&self, key: &str) -> PathBuf {
        // Hash the key to create a valid filename
        let hash = format!("{:x}", md5_hash(key));
        self.base_path.join(format!("{}.json", hash))
    }

    async fn read_entry(&self, key: &str) -> AppResult<Option<StoredEntry>> {
        let path = self.key_to_path(key);

        if !path.exists() {
            return Ok(None);
        }

        let mut file = match fs::File::open(&path).await {
            Ok(f) => f,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => {
                return Err(AppError::Storage(format!("Failed to open cache file: {}", e)))
            }
        };

        let mut contents = String::new();
        file.read_to_string(&mut contents).await.map_err(|e| {
            AppError::Storage(format!("Failed to read cache file: {}", e))
        })?;

        let entry: StoredEntry = serde_json::from_str(&contents).map_err(|e| {
            AppError::Storage(format!("Failed to parse cache entry: {}", e))
        })?;

        Ok(Some(entry))
    }

    async fn write_entry(&self, key: &str, entry: &StoredEntry) -> AppResult<()> {
        let path = self.key_to_path(key);

        let contents = serde_json::to_string_pretty(entry).map_err(|e| {
            AppError::Storage(format!("Failed to serialize cache entry: {}", e))
        })?;

        let mut file = fs::File::create(&path).await.map_err(|e| {
            AppError::Storage(format!("Failed to create cache file: {}", e))
        })?;

        file.write_all(contents.as_bytes()).await.map_err(|e| {
            AppError::Storage(format!("Failed to write cache file: {}", e))
        })?;

        Ok(())
    }

    async fn list_cache_files(&self) -> AppResult<Vec<PathBuf>> {
        let mut entries = Vec::new();
        let mut dir = fs::read_dir(&self.base_path).await.map_err(|e| {
            AppError::Storage(format!("Failed to read cache directory: {}", e))
        })?;

        while let Some(entry) = dir.next_entry().await.map_err(|e| {
            AppError::Storage(format!("Failed to read directory entry: {}", e))
        })? {
            let path = entry.path();

            if path.extension().map(|e| e == "json").unwrap_or(false) {
                entries.push(path);
            }
        }

        Ok(entries)
    }
}

#[async_trait]
impl Cache for FilesystemCache {
    fn id(&self) -> &str {
        &self.id
    }

    fn cache_type(&self) -> &str {
        "filesystem"
    }

    async fn health_check(&self) -> AppResult<bool> {
        Ok(self.base_path.exists())
    }

    async fn get(&self, key: &str) -> AppResult<Option<serde_json::Value>> {
        match self.read_entry(key).await? {
            Some(entry) if !entry.is_expired() => {
                self.hits.fetch_add(1, Ordering::Relaxed);
                Ok(Some(entry.value))
            }
            Some(_) => {
                // Entry is expired, delete it
                self.misses.fetch_add(1, Ordering::Relaxed);
                let path = self.key_to_path(key);
                let _ = fs::remove_file(path).await;
                Ok(None)
            }
            None => {
                self.misses.fetch_add(1, Ordering::Relaxed);
                Ok(None)
            }
        }
    }

    async fn set(
        &self,
        key: &str,
        value: serde_json::Value,
        ttl: Option<Duration>,
    ) -> AppResult<()> {
        let effective_ttl = ttl.or(self.default_ttl);
        let entry = StoredEntry::new(value, effective_ttl);
        self.write_entry(key, &entry).await
    }

    async fn delete(&self, key: &str) -> AppResult<bool> {
        let path = self.key_to_path(key);

        match fs::remove_file(path).await {
            Ok(_) => Ok(true),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
            Err(e) => Err(AppError::Storage(format!(
                "Failed to delete cache file: {}",
                e
            ))),
        }
    }

    async fn exists(&self, key: &str) -> AppResult<bool> {
        match self.read_entry(key).await? {
            Some(entry) => Ok(!entry.is_expired()),
            None => Ok(false),
        }
    }

    async fn clear(&self) -> AppResult<()> {
        let files = self.list_cache_files().await?;

        for path in files {
            let _ = fs::remove_file(path).await;
        }

        self.hits.store(0, Ordering::Relaxed);
        self.misses.store(0, Ordering::Relaxed);
        Ok(())
    }

    async fn stats(&self) -> AppResult<CacheStats> {
        let files = self.list_cache_files().await?;
        let mut entries = 0;
        let mut size_bytes: u64 = 0;

        for path in files {
            if let Ok(metadata) = fs::metadata(&path).await {
                // Check if entry is expired
                if let Ok(Some(entry)) = self.read_entry_from_path(&path).await {
                    if !entry.is_expired() {
                        entries += 1;
                        size_bytes += metadata.len();
                    }
                }
            }
        }

        Ok(CacheStats {
            hits: self.hits.load(Ordering::Relaxed),
            misses: self.misses.load(Ordering::Relaxed),
            entries,
            size_bytes: Some(size_bytes),
        })
    }

    async fn keys(&self, pattern: &str) -> AppResult<Vec<String>> {
        // For filesystem cache, we need to store keys separately
        // or scan all files. For now, return empty as we hash keys.
        // In a production implementation, you'd maintain a key index.
        let _ = pattern;
        Ok(Vec::new())
    }
}

impl FilesystemCache {
    async fn read_entry_from_path(&self, path: &PathBuf) -> AppResult<Option<StoredEntry>> {
        if !path.exists() {
            return Ok(None);
        }

        let mut file = match fs::File::open(path).await {
            Ok(f) => f,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => {
                return Err(AppError::Storage(format!("Failed to open cache file: {}", e)))
            }
        };

        let mut contents = String::new();
        file.read_to_string(&mut contents).await.map_err(|e| {
            AppError::Storage(format!("Failed to read cache file: {}", e))
        })?;

        let entry: StoredEntry = serde_json::from_str(&contents).map_err(|e| {
            AppError::Storage(format!("Failed to parse cache entry: {}", e))
        })?;

        Ok(Some(entry))
    }
}

/// Simple hash function for key to filename conversion
fn md5_hash(input: &str) -> u128 {
    // Simple hash implementation (not cryptographically secure, but fine for caching)
    let mut hash: u128 = 0;

    for (i, byte) in input.bytes().enumerate() {
        hash = hash.wrapping_add((byte as u128).wrapping_mul((i as u128).wrapping_add(1)));
        hash = hash.wrapping_mul(31);
        hash ^= hash >> 17;
    }
    hash
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    async fn create_test_cache() -> (FilesystemCache, TempDir) {
        let temp_dir = TempDir::new().unwrap();
        let cache = FilesystemCache::new("test", temp_dir.path())
            .await
            .unwrap();
        (cache, temp_dir)
    }

    #[tokio::test]
    async fn test_set_and_get() {
        let (cache, _temp) = create_test_cache().await;
        let value = serde_json::json!({"name": "test"});

        cache.set("key1", value.clone(), None).await.unwrap();
        let result = cache.get("key1").await.unwrap();

        assert_eq!(result, Some(value));
    }

    #[tokio::test]
    async fn test_get_missing() {
        let (cache, _temp) = create_test_cache().await;
        let result = cache.get("missing").await.unwrap();

        assert_eq!(result, None);
    }

    #[tokio::test]
    async fn test_delete() {
        let (cache, _temp) = create_test_cache().await;
        let value = serde_json::json!({"name": "test"});

        cache.set("key1", value, None).await.unwrap();
        let deleted = cache.delete("key1").await.unwrap();

        assert!(deleted);
        assert_eq!(cache.get("key1").await.unwrap(), None);
    }

    #[tokio::test]
    async fn test_exists() {
        let (cache, _temp) = create_test_cache().await;
        let value = serde_json::json!({"name": "test"});

        assert!(!cache.exists("key1").await.unwrap());
        cache.set("key1", value, None).await.unwrap();
        assert!(cache.exists("key1").await.unwrap());
    }

    #[tokio::test]
    async fn test_ttl_expiration() {
        let (cache, _temp) = create_test_cache().await;
        let cache = cache.with_ttl(None);
        let value = serde_json::json!({"name": "test"});

        // Set with very short TTL (1 second is minimum for filesystem)
        cache
            .set("key1", value, Some(Duration::from_secs(1)))
            .await
            .unwrap();

        // Should exist immediately
        assert!(cache.exists("key1").await.unwrap());

        // Wait for expiration
        tokio::time::sleep(Duration::from_secs(2)).await;

        // Should be expired
        assert!(!cache.exists("key1").await.unwrap());
    }

    #[tokio::test]
    async fn test_clear() {
        let (cache, _temp) = create_test_cache().await;

        for i in 0..5 {
            cache
                .set(&format!("key{}", i), serde_json::json!(i), None)
                .await
                .unwrap();
        }

        cache.clear().await.unwrap();
        let stats = cache.stats().await.unwrap();

        assert_eq!(stats.entries, 0);
    }

    #[tokio::test]
    async fn test_stats() {
        let (cache, _temp) = create_test_cache().await;
        let value = serde_json::json!({"name": "test"});

        cache.set("key1", value.clone(), None).await.unwrap();
        cache.get("key1").await.unwrap(); // hit
        cache.get("key2").await.unwrap(); // miss

        let stats = cache.stats().await.unwrap();

        assert_eq!(stats.entries, 1);
        assert_eq!(stats.hits, 1);
        assert_eq!(stats.misses, 1);
    }

    #[test]
    fn test_md5_hash() {
        let hash1 = md5_hash("test");
        let hash2 = md5_hash("test");
        let hash3 = md5_hash("other");

        assert_eq!(hash1, hash2);
        assert_ne!(hash1, hash3);
    }
}
