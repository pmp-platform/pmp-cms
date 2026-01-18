mod cached_storage;
mod config;
mod factory;
mod filesystem;
mod memory;
#[cfg(feature = "redis")]
mod redis;
mod registry;
mod traits;

pub use cached_storage::CachedStorage;
pub use config::{CacheConfig, CacheType};
pub use factory::CacheFactory;
pub use filesystem::FilesystemCache;
pub use memory::InMemoryCache;
#[cfg(feature = "redis")]
pub use redis::RedisCache;
pub use registry::{CacheInfo, CacheRegistry};
pub use traits::{Cache, CacheEntry, CacheExt, CacheKey, CacheStats};
