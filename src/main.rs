use std::path::PathBuf;
use std::sync::Arc;

use clap::{Parser, Subcommand};
use pmp_cms::{
    api::create_router,
    cache::{CacheRegistry, InMemoryCache},
    config::Config,
    import::Importer,
    scheduler::{Scheduler, SchedulerOptions},
    storage::{load_or_default, MigrationOptions, StorageMigration, StorageResolver},
    AppState,
};
use tower_http::{cors::CorsLayer, trace::TraceLayer};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[derive(Parser)]
#[command(name = "pmp-cms")]
#[command(about = "PMP Content Management System", long_about = None)]
struct Cli {
    /// Path to storage configuration file (YAML or JSON)
    #[arg(short, long, global = true)]
    storage_config: Option<PathBuf>,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Start the API server (default)
    Serve,
    /// Start the API server with optional data import
    Run {
        /// YAML files or directories to import before starting
        #[arg(short, long, num_args = 1..)]
        import: Option<Vec<PathBuf>>,
    },
    /// Import data from YAML files or directories
    Import {
        /// YAML files or directories to import
        #[arg(required = true)]
        paths: Vec<PathBuf>,
    },
    /// Migrate data between storage backends
    Migrate {
        /// Source storage ID
        #[arg(long, required = true)]
        source: String,
        /// Target storage ID
        #[arg(long, required = true)]
        target: String,
        /// Collections to migrate (comma-separated, default: all)
        #[arg(long)]
        collections: Option<String>,
        /// Overwrite existing records in target
        #[arg(long, default_value = "false")]
        overwrite: bool,
        /// Dry run - show what would be migrated without writing
        #[arg(long, default_value = "false")]
        dry_run: bool,
    },
    /// Run the content scheduler to process auto-publish/unpublish
    Scheduler {
        /// Only process entities for this tenant (external_id)
        #[arg(long)]
        tenant: Option<String>,
        /// Number of entities to process per batch
        #[arg(long, default_value = "100")]
        batch_size: usize,
        /// Dry run - show what would be changed without writing
        #[arg(long, default_value = "false")]
        dry_run: bool,
    },
}

#[tokio::main]
async fn main() {
    init_tracing();

    let cli = Cli::parse();
    let storage_config_path = cli
        .storage_config
        .as_ref()
        .map(|p| p.to_string_lossy().to_string());

    match cli.command.unwrap_or(Commands::Serve) {
        Commands::Serve => run_server(storage_config_path, None).await,
        Commands::Run { import } => run_server(storage_config_path, import).await,
        Commands::Import { paths } => run_import(paths, storage_config_path).await,
        Commands::Migrate {
            source,
            target,
            collections,
            overwrite,
            dry_run,
        } => run_migrate(storage_config_path, source, target, collections, overwrite, dry_run).await,
        Commands::Scheduler {
            tenant,
            batch_size,
            dry_run,
        } => run_scheduler(storage_config_path, tenant, batch_size, dry_run).await,
    }
}

async fn run_server(storage_config_path: Option<String>, import_paths: Option<Vec<PathBuf>>) {
    let config = Config::from_env();
    let addr = config.server_addr();

    let storage = setup_storage(storage_config_path.or(config.storage_config.clone())).await;

    if let Some(paths) = import_paths {
        import_from_paths(&storage, &paths, true).await;
    }

    // Setup default in-memory cache
    let cache = setup_default_cache();
    tracing::info!("Cache initialized: {:?}", cache.list_cache_ids());

    let state = Arc::new(AppState::new(storage, config).with_cache(cache));

    let app = create_router(state)
        .layer(TraceLayer::new_for_http())
        .layer(CorsLayer::permissive());

    tracing::info!("Starting server on {}", addr);

    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn run_import(paths: Vec<PathBuf>, storage_config_path: Option<String>) {
    let config = Config::from_env();
    let storage = setup_storage(storage_config_path.or(config.storage_config)).await;

    import_from_paths(&storage, &paths, false).await;
}

async fn run_migrate(
    storage_config_path: Option<String>,
    source: String,
    target: String,
    collections: Option<String>,
    overwrite: bool,
    dry_run: bool,
) {
    let config = Config::from_env();
    let storage = setup_storage(storage_config_path.or(config.storage_config)).await;

    let migration = match StorageMigration::from_registry(storage.registry(), &source, &target) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("Failed to create migration: {}", e);
            std::process::exit(1);
        }
    };

    let options = MigrationOptions {
        collections: collections.map(|c| c.split(',').map(|s| s.trim().to_string()).collect()),
        skip_existing: !overwrite,
        dry_run,
    };

    if dry_run {
        println!("Dry run mode - no data will be written");
    }

    println!(
        "Migrating data from '{}' to '{}'...",
        source, target
    );

    match migration.migrate(&options).await {
        Ok(stats) => {
            println!("{}", stats);

            if dry_run {
                println!("\nThis was a dry run. No data was actually migrated.");
            }
        }
        Err(e) => {
            eprintln!("Migration failed: {}", e);
            std::process::exit(1);
        }
    }
}

async fn run_scheduler(
    storage_config_path: Option<String>,
    tenant: Option<String>,
    batch_size: usize,
    dry_run: bool,
) {
    let config = Config::from_env();
    let storage = setup_storage(storage_config_path.or(config.storage_config)).await;

    // Resolve tenant external_id to tenant_id if provided
    let tenant_id = if let Some(tenant_external_id) = tenant {
        match resolve_tenant_id(&storage, &tenant_external_id).await {
            Some(id) => Some(id),
            None => {
                eprintln!("Tenant '{}' not found", tenant_external_id);
                std::process::exit(1);
            }
        }
    } else {
        None
    };

    let options = SchedulerOptions {
        tenant_id,
        batch_size,
        dry_run,
    };

    let scheduler = Scheduler::new(&storage, options);

    match scheduler.run().await {
        Ok(stats) => {
            println!("{}", stats);

            if dry_run {
                println!("\nThis was a dry run. No changes were actually made.");
            }
        }
        Err(e) => {
            eprintln!("Scheduler failed: {}", e);
            std::process::exit(1);
        }
    }
}

async fn resolve_tenant_id(storage: &StorageResolver, external_id: &str) -> Option<uuid::Uuid> {
    use pmp_cms::domain::Tenant;
    use pmp_cms::storage::{QueryParams, StorageExt};

    let tenant_storage = storage.default_storage().ok()?;
    let params = QueryParams::default();
    let tenants: Vec<Tenant> = tenant_storage.list_typed("tenants", &params).await.ok()?;

    tenants
        .into_iter()
        .find(|t| t.external_id == external_id)
        .map(|t| t.id)
}

async fn import_from_paths(storage: &StorageResolver, paths: &[PathBuf], use_tracing: bool) {
    let yaml_files = resolve_yaml_paths(paths);

    if yaml_files.is_empty() {
        let msg = "No YAML files found to import";

        if use_tracing {
            tracing::warn!("{}", msg);
        } else {
            eprintln!("{}", msg);
        }
        return;
    }

    if use_tracing {
        tracing::info!("Found {} YAML file(s) to import", yaml_files.len());
    }

    let importer = match Importer::new(storage) {
        Ok(i) => i,
        Err(e) => {
            eprintln!("Failed to create importer: {}", e);
            std::process::exit(1);
        }
    };

    let file_paths: Vec<&std::path::Path> = yaml_files.iter().map(|p| p.as_path()).collect();

    match importer.import_files(&file_paths).await {
        Ok(stats) => {
            if use_tracing {
                tracing::info!("Import completed:\n{}", stats);
            } else {
                println!("{}", stats);
            }
        }
        Err(e) => {
            eprintln!("Import failed: {}", e);
            std::process::exit(1);
        }
    }
}

fn resolve_yaml_paths(paths: &[PathBuf]) -> Vec<PathBuf> {
    let mut files = Vec::new();

    for path in paths {
        if path.is_file() {
            if is_yaml_file(path) {
                files.push(path.clone());
            } else {
                eprintln!("Warning: {:?} is not a YAML file, skipping", path);
            }
        } else if path.is_dir() {
            files.extend(find_yaml_in_directory(path));
        } else {
            eprintln!("Warning: {:?} does not exist, skipping", path);
        }
    }

    files.sort();
    files
}

fn find_yaml_in_directory(dir: &PathBuf) -> Vec<PathBuf> {
    let mut files = Vec::new();

    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();

            if path.is_file() && is_yaml_file(&path) {
                files.push(path);
            }
        }
    }

    files
}

fn is_yaml_file(path: &PathBuf) -> bool {
    path.extension()
        .map(|ext| ext == "yaml" || ext == "yml")
        .unwrap_or(false)
}

fn init_tracing() {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "pmp_cms=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();
}

async fn setup_storage(config_path: Option<String>) -> StorageResolver {
    match load_or_default(config_path.as_deref()).await {
        Ok(resolver) => {
            tracing::info!(
                "Storage initialized: {:?}",
                resolver.registry().list_storage_ids()
            );
            resolver
        }
        Err(e) => {
            eprintln!("Failed to initialize storage: {}", e);
            std::process::exit(1);
        }
    }
}

fn setup_default_cache() -> CacheRegistry {
    let mut registry = CacheRegistry::new();
    let cache = Arc::new(InMemoryCache::new("default"));
    registry.register(cache);
    registry
}
