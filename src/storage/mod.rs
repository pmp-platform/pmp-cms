mod config;
mod factory;
mod filesystem;
mod loader;
mod memory;
mod migration;
mod postgres;
mod registry;
mod resolver;
mod traits;

pub use config::{StorageConfig, StorageType};
pub use factory::StorageFactory;
pub use filesystem::FilesystemStorage;
pub use loader::{load_or_default, StorageConfigFile};
pub use memory::InMemoryStorage;
pub use migration::{
    MigrationOptions, MigrationStats, StorageMigration, MIGRATABLE_COLLECTIONS,
};
pub use postgres::{PoolStats, PostgresOptions, PostgresStorage};
pub use registry::StorageRegistry;
pub use resolver::{StorageAware, StorageResolver};
pub use traits::{FileStorage, QueryParams, Storage, StorageExt};
