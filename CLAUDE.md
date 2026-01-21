# PMP-CMS

## Project Type
Rust CMS with jQuery/Tailwind UI

## Key Architecture
- **Multi-tenancy**: All resources scoped via `/api/v1/tenants/:tenant_external_id/...`
- **Versioning**: Category, EntityType, Entity split into base + version tables
- **Environments**: Content can be promoted/demoted between environments
- **Storage trait**: Per-model storage assignment (InMemory, Filesystem, PostgreSQL)

## Structure
```
src/api/           - Axum handlers, routes, middleware, DTOs
src/backup/        - Tenant backup/restore (export, import, ZIP archive)
src/cache/         - Cache trait, registry, implementations (memory, filesystem, redis)
src/domain/        - Models with tenant_id and versioning
src/import/        - YAML import functionality
src/job/           - Background job queue, handlers, executor
src/scheduler.rs   - Content scheduler CLI command
src/storage/       - Storage trait, registry, config, factory, implementations
src/schema.rs      - JSON Schema validation utilities
static/            - Admin UI (jQuery + Tailwind CSS CDN)
resources/examples - Example YAML files for --import flag
migrations/        - PostgreSQL schema migrations (dbmate)
db/seeds/          - PostgreSQL seed data (dbmate)
tests/hurl/        - Hurl integration test files
bin/               - Shell scripts (up, down, integration-test)
```

## Storage System
- **StorageConfig**: Configuration model (id, name, type, connection, options)
- **StorageFactory**: Creates storage instances from config
- **StorageRegistry**: Manages multiple storage backends (Storage + FileStorage)
- **StorageResolver**: Routes storage by model's storage_id
- **StorageAware trait**: Implemented by models with storage_id
- **Storage trait**: CRUD operations for JSON records
- **FileStorage trait**: Binary file operations (store, get, delete)
- **InMemoryStorage**: HashMap-based, for dev/testing
- **FilesystemStorage**: JSON files + binary files on disk (implements both Storage and FileStorage)
- **PostgresStorage**: JSONB-based PostgreSQL storage with connection pooling and transactions
- **StorageMigration**: Migrate data between storage backends via CLI

## Domain Models
- **Tenant**: Multi-tenancy root
- **Environment**: Deployment environments (dev, staging, prod)
- **User**: Auth with tenant_id, validated email/password/name
- **Role**: Permissions per resource (CRUD), default roles: admin, editor, author, viewer
- **UserGroup**: Hierarchical groups with parent_id, role_ids inheritance
- **Tag**: Simple tagging with tenant_id
- **Category + CategoryVersion**: Versioned categories
- **EntityType + EntityTypeVersion**: Versioned schemas with form_schema and relations
- **Entity + EntityVersion**: Versioned content
- **AttachmentType**: File type config (MIME types, max size, storage_id for file backend)
- **Attachment**: File metadata (filename, mime_type, size, storage_path)
- **EntityVersion.attachment_ids**: Links entities to attachments (many-to-many)

## Default Roles
- **admin**: Full CRUD on all resources
- **editor**: Full CRUD on content (categories, tags, entities, attachments), read-only on system
- **author**: Create/read/update entities and attachments, read-only on others
- **viewer**: Read-only access to content resources
- Use `create_default_roles(tenant_id)` to generate all four
- API: `POST /api/v1/tenants/:tenant/roles/initialize-defaults` to create defaults for a tenant

## Group Hierarchy
- Groups support parent_id for hierarchical structure
- Roles are inherited from parent groups automatically
- RBAC traverses the entire ancestry chain for permission checks
- Circular references are validated and rejected

## User Validation
- **Email**: Valid format with @ and domain, max 254 chars
- **Password**: Min 8 chars, requires uppercase, lowercase, and digit
- **Name**: Non-empty, max 255 chars

## EntityType Features
- **schema**: JSON Schema for data validation
- **form_schema**: Optional UI rendering configuration
  - `fields`: Per-field widget config (type, label, placeholder, etc.)
  - `groups`: Group fields together (collapsible sections)
  - `global`: Form-wide settings (layout, submit label)
  - Widget types: text, textarea, number, spinner, select, multi-select, checkbox, radio, date, datetime, file, rich-text, hidden, attachment, attachments, custom
- **relations**: Define relationships to other entity types
  - Reference by external_id
  - Types: one_to_one, one_to_many, many_to_one, many_to_many
  - Optional: inverse_name, cascade_delete

## Authentication
- **JWT-based**: Login returns access_token, stored in localStorage
- **API Key**: Alternative auth via `X-API-Key` header
- **Auth Routes**:
  - `POST /api/auth/login` - Login with tenant, email, password
  - `POST /api/auth/logout` - Logout (clears token)
- **Middleware**:
  - `auth_middleware` - Validates JWT, extracts CurrentUser
  - `optional_auth_middleware` - Same but doesn't fail without token
  - `api_key_middleware` - Validates X-API-Key header
  - `security_headers_middleware` - Adds security headers (X-Content-Type-Options, X-Frame-Options, CSP, etc.)
  - `require_permission(Resource, Permission)` - RBAC middleware factory
- **JWT Claims**: sub (user_id), tenant_id, email, name, role_ids, group_ids
- **Env**: `JWT_SECRET` - Secret key for JWT signing (default: dev key)
- **Env**: `ENABLE_HSTS` - Set to enable HSTS header (for HTTPS in production)

## API Keys
- **ApiKey model**: tenant_id, name, key_hash, key_prefix, role_ids, scopes, rate_limit, expires_at
- **Scopes**: read, write, delete, admin (admin grants all scopes)
- **Endpoints** (`/api/v1/tenants/:tenant/api-keys`):
  - `POST /` - Create key (returns plain text key once)
  - `GET /` - List keys
  - `GET /:id` - Get key details
  - `PUT /:id` - Update key
  - `DELETE /:id` - Delete key
  - `POST /:id/revoke` - Deactivate key

## Namespaces
- **Namespace model**: tenant_id, external_id, name, description, storage_id
- **Purpose**: Organize entities, attachments, and views into logical groups for scoped content delivery
- **namespace_ids**: Entities, Attachments, and Views have `namespace_ids: Vec<Uuid>` for multi-namespace membership
- **Endpoints** (`/api/v1/tenants/:tenant/namespaces`):
  - `POST /` - Create namespace
  - `GET /` - List namespaces
  - `GET /:id` - Get namespace
  - `PUT /:id` - Update namespace
  - `DELETE /:id` - Delete namespace
- **Query filters**:
  - `?namespace_id=uuid` - Filter entities/attachments/views by namespace UUID
  - `?namespace=external_id` - Filter by namespace external_id

## Audit Logging
- **AuditLog model**: tenant_id, user_id, action, resource_type, resource_id, old_value, new_value, ip_address
- **Actions**: create, read, update, delete, login, logout, password_change, permission_change, export, import
- **Endpoints** (`/api/v1/tenants/:tenant/audit-logs`):
  - `GET /` - List audit logs (filter: user_id, action, resource_type, from_date, to_date)
  - `GET /:id` - Get audit log entry

## Webhooks
- **Webhook model**: tenant_id, external_id, name, url, events, secret, is_active, headers, timeout_secs, max_retries
- **Event types**: entity.*, category.*, entity_type.*, tag.*, user.*, attachment.*, workflow.transition, * (all)
- **WebhookDelivery model**: webhook_id, event_type, payload, status, attempt_count, response info
- **Delivery statuses**: pending, success, failed, retrying
- **Signature**: HMAC-SHA256 via `X-Webhook-Signature` header (format: `sha256=<hex>`)
- **Async dispatch**: Background worker with mpsc channel, exponential backoff (2^n sec, max 5 min)
- **Endpoints** (`/api/v1/tenants/:tenant/webhooks`):
  - `POST /` - Create webhook
  - `GET /` - List webhooks
  - `GET /:id` - Get webhook
  - `PUT /:id` - Update webhook
  - `DELETE /:id` - Delete webhook
  - `POST /:id/test` - Send test payload
  - `POST /:id/regenerate-secret` - Generate new secret
  - `GET /deliveries` - List deliveries (filter: webhook_id, event_type, status, from_date, to_date)
  - `GET /deliveries/:id` - Get delivery details
  - `POST /deliveries/:id/retry` - Retry failed delivery

## Views
- **View model**: tenant_id, external_id, name, description, is_active
- **ViewField model**: view_id, key, name, query, order, depends_on
- **ViewTrigger model**: view_id, trigger_type (event/schedule), event_config, schedule_config
- **ViewOutput model**: view_id, data, generated_at, generation_ms, expires_at
- **Query types**: entities, categories, single_entity, single_category, static
- **Trigger types**: Event (webhook events), Schedule (cron expression)
- **ViewGenerator service**: Executes field queries, topological sort for dependencies
- **ViewEventHandler service**: Handles event-based regeneration with debouncing
- **Endpoints** (`/api/v1/tenants/:tenant/views`):
  - `POST /` - Create view
  - `GET /` - List views
  - `GET /:id` - Get view
  - `PUT /:id` - Update view
  - `DELETE /:id` - Delete view (cascades to fields, triggers, outputs)
  - `GET /:id/fields` - List fields
  - `POST /:id/fields` - Add field
  - `PUT /:id/fields/:field_id` - Update field
  - `DELETE /:id/fields/:field_id` - Delete field
  - `GET /:id/triggers` - List triggers
  - `POST /:id/triggers` - Add trigger
  - `PUT /:id/triggers/:trigger_id` - Update trigger
  - `DELETE /:id/triggers/:trigger_id` - Delete trigger
  - `GET /:id/output` - Get cached output (auto-generates if missing/expired)
  - `POST /:id/regenerate` - Force regenerate output

## Cache System
- **CacheConfig**: Configuration model (id, name, type, connection, ttl, max_entries)
- **CacheFactory**: Creates cache instances from config
- **CacheRegistry**: Manages multiple cache backends
- **Cache trait**: get, set, delete, clear, stats, keys operations
- **InMemoryCache**: HashMap-based with TTL and eviction
- **FilesystemCache**: JSON files with TTL metadata
- **RedisCache**: Redis-based (requires `redis` feature)
- **CachedStorage**: Wrapper that caches read operations

## Cache Endpoints
- `GET /api/v1/caches` - List cache backends
- `GET /api/v1/caches/health` - Cache health check
- `GET /api/v1/caches/stats` - Cache statistics
- `GET /api/v1/caches/:id` - Get cache info
- `GET /api/v1/caches/:id/stats` - Get cache stats
- `POST /api/v1/caches/clear` - Clear caches (optional cache_id, pattern)

## API Routes
- `GET /api/v1/health` - Health check
- `GET /api/v1/stats` - Application statistics (uptime, storage, cache, pool metrics)
- `GET /api/v1/storages` - List storage backends
- `GET /api/v1/storages/health` - Storage health check
- `GET /api/v1/caches` - List cache backends
- `GET /api/v1/caches/health` - Cache health check
- `POST /api/auth/login` - JWT login
- `POST /api/auth/logout` - Logout
- `/api/v1/tenants` - Tenant CRUD (top-level)
- `/api/v1/tenants/:tenant/environments` - Environment CRUD
- `/api/v1/tenants/:tenant/namespaces` - Namespace CRUD
- `/api/v1/tenants/:tenant/users` - User CRUD (with email/password/name validation)
- `/api/v1/tenants/:tenant/roles` - Role CRUD
- `/api/v1/tenants/:tenant/roles/initialize-defaults` - Create default roles (admin, editor, author, viewer)
- `/api/v1/tenants/:tenant/groups` - UserGroup CRUD (with parent_id for hierarchy)
- `/api/v1/tenants/:tenant/tags` - Tag CRUD + autocomplete
- `/api/v1/tenants/:tenant/categories` - Category CRUD + versioning
- `/api/v1/tenants/:tenant/entity-types` - EntityType CRUD + versioning
- `/api/v1/tenants/:tenant/entities` - Entity CRUD + versioning
- `/api/v1/tenants/:tenant/workflows` - Workflow CRUD
- `/api/v1/tenants/:tenant/attachment-types` - AttachmentType CRUD
- `/api/v1/tenants/:tenant/attachments` - Attachment management
- `/api/v1/tenants/:tenant/audit-logs` - Audit log query
- `/api/v1/tenants/:tenant/api-keys` - API key management
- `/api/v1/tenants/:tenant/webhooks` - Webhook management + deliveries
- `/api/v1/tenants/:tenant/views` - View management + fields + triggers + output
- `/api/v1/tenants/:tenant/backup` - Backup export/import/validate
- `/api/v1/tenants/:tenant/jobs` - Background job management

## Attachment Endpoints
- `POST /attachment-types` - Create attachment type
- `GET /attachment-types` - List attachment types
- `GET /attachment-types/:id` - Get attachment type
- `PUT /attachment-types/:id` - Update attachment type
- `DELETE /attachment-types/:id` - Delete attachment type
- `GET /attachments` - List attachments (filter: attachment_type_id, mime_type)
- `POST /attachments/upload/:attachment_type_id` - Upload file (multipart form)
- `GET /attachments/:id` - Get attachment metadata
- `GET /attachments/:id/download` - Download file
- `PUT /attachments/:id` - Update metadata
- `DELETE /attachments/:id` - Delete attachment

## Versioning Endpoints (Categories, EntityTypes, Entities)
- `GET /:id/versions` - List all versions
- `GET /:id/versions/:version` - Get specific version
- `POST /:id/promote` - Add environment to version
- `POST /:id/demote` - Remove environment from version
- `?environment_id=:uuid` - Filter by environment

## Workflow Endpoints (Entities)
- `GET /:id/transitions` - Get available workflow transitions
- `POST /:id/transition` - Execute workflow transition
- `GET /:id/workflow-history` - Get transition history

## Translation Endpoints (Entities, Categories)
- `GET /:id/translations` - List translations for latest version
- `GET /:id/translations/:locale` - Get translation by locale (ISO 639-1)
- `PUT /:id/translations/:locale` - Create/update translation
- `DELETE /:id/translations/:locale` - Delete translation
- `?locale=:code` - Get content in specified locale (falls back to main language)
- `GET /tenants/:tenant/translations/export?type=entities|categories|all` - Bulk export
- `POST /tenants/:tenant/translations/import` - Bulk import

## Content Scheduling
- **EntityVersion fields**: `publish_at`, `unpublish_at` (optional DateTime)
- **ScheduledStatus enum**: None, Scheduled, Published, Expired (computed from dates)
- **Validation**: unpublish_at must be after publish_at

### Scheduling Endpoints
- `PUT /entities/:id/schedule` - Set publish_at and unpublish_at
- `DELETE /entities/:id/schedule` - Clear scheduling dates
- `GET /entities/scheduled` - List all scheduled content
- `GET /entities/expiring?days=7` - List content expiring soon
- `POST /entities/bulk-schedule` - Bulk set/clear schedules

### Scheduling Query Parameters
- `?scheduled_status=scheduled|published|expired|none` - Filter by schedule status
- `?include_scheduled=true` - Include future (scheduled) content
- `?include_expired=true` - Include expired content

### Scheduler CLI
- `cargo run -- scheduler` - Process auto-publish/unpublish
- `--tenant <id>` - Process specific tenant only
- `--batch-size <n>` - Limit entities per run (default: 100)
- `--dry-run` - Preview changes without applying

## Public API (Content Delivery)
- **No authentication required** for read-only access
- **Environment.is_public**: Flag to enable public access
- **Filters**: Only `status: published`, non-scheduled, non-expired content
- **Endpoints** (`/api/v1/public/tenants/:tenant/...`):
  - `GET /entities` - List published entities
  - `GET /entities/:id` - Get single entity
  - `GET /categories` - List categories
  - `GET /categories/:id` - Get single category
  - `GET /tags` - List tags
  - `GET /tags/:id` - Get single tag
  - `GET /attachments/:id/download` - Download attachment
  - `GET /views/:id/output` - Get view output
- **Query params**: `?environment=ext_id`, `?page=N`, `?per_page=N`, `?q=search`
- **Rate limiting**: Separate limits via `PUBLIC_RATE_LIMIT_RPS`, `PUBLIC_RATE_LIMIT_BURST`

## CDN Integration
- **Cache headers**: ETag, Cache-Control, CDN-Cache-Control
- **Cache tags**: Surrogate-Key (Fastly/Varnish), Cache-Tag (CloudFlare)
- **Compression**: gzip and brotli via Accept-Encoding
- **Conditional requests**: If-None-Match → 304 Not Modified
- **Invalidation endpoints** (`/api/v1/cdn/...`):
  - `POST /invalidate` - Invalidate by cache keys
  - `POST /batch-invalidate` - Invalidate by tenant/resources
- **URL signing**: HMAC-SHA256 for secure attachment URLs
- **Env**: `URL_SIGNING_SECRET`, `URL_SIGNING_EXPIRES_SECS`, `URL_SIGNING_REQUIRED`
- **Docs**: See [doc/CDN_INTEGRATION.md](doc/CDN_INTEGRATION.md)

## Backup / Restore
- **Export formats**: ZIP (with attachments), JSON, YAML
- **Backup versions**: V2 (default, per-file structure), V1 (legacy single-file)
- **Namespace filtering**: Export/import specific namespaces only
- **Full tenant export**: All collections including attachments, optionally audit logs
- **Import options**: Skip, Overwrite, or Fail on conflicts
- **Dry run**: Preview import changes without writing
- **CLI Commands**:
  - `cargo run -- export <tenant> -o backup.zip` - Export tenant to ZIP (V2 format)
  - `cargo run -- export <tenant> -o backup.json --format json` - Export as JSON
  - `cargo run -- export <tenant> -o backup.zip --attachments` - Include attachment files
  - `cargo run -- export <tenant> -o backup.zip --audit-logs` - Include audit logs
  - `cargo run -- export <tenant> -o backup.zip --namespaces ns1,ns2` - Filter by namespaces
  - `cargo run -- export <tenant> -o backup.zip --legacy-format` - Use V1 format
  - `cargo run -- restore backup.zip` - Restore from backup
  - `cargo run -- restore backup.zip --tenant new-tenant` - Restore to different tenant
  - `cargo run -- restore backup.zip --conflict overwrite` - Overwrite existing records
  - `cargo run -- restore backup.zip --dry-run` - Preview changes
  - `cargo run -- restore backup.zip --namespaces ns1,ns2` - Filter import by namespaces
- **API Endpoints** (`/api/v1/tenants/:tenant/backup`):
  - `POST /export` - Export tenant data (JSON body: format, include_attachments, include_audit_logs, namespaces[], legacy_format)
  - `POST /import` - Import from backup (multipart: file, target_tenant, conflict_resolution, dry_run, namespaces)
  - `POST /validate` - Validate backup file
- **V2 ZIP structure** (default):
  ```
  backup-{tenant}-{timestamp}.zip
  ├── manifest.json
  ├── tenant.json
  ├── environments/{external_id}.json
  ├── namespaces/{external_id}.json
  ├── entities/{external_id}.json
  ├── attachments/
  │   ├── metadata/{external_id}.json
  │   └── files/{storage_path}
  └── ...
  ```
- **V1 ZIP structure** (legacy):
  ```
  backup-{tenant}-{timestamp}.zip
  ├── manifest.json
  ├── data/backup.json
  └── attachments/
  ```
- **Collections exported**: tenants, environments, namespaces, roles, user_groups, users, tags, categories, category_versions, category_translations, entity_types, entity_type_versions, entities, entity_versions, entity_translations, workflows, workflow_history, attachment_types, attachments, api_keys, webhooks, webhook_deliveries, views, view_fields, view_triggers, view_outputs, audit_logs

## Background Jobs
- **Job model**: tenant_id, external_id, job_type, status, payload, result, error, priority, retries, max_retries, timestamps
- **Job types**: backup, restore, content_scheduler, view_scheduler, custom:<name>
- **Job statuses**: pending, running, completed, failed, cancelled
- **JobQueue service**: enqueue, dequeue, mark_started, mark_completed, mark_failed, cancel, retry
- **JobExecutor**: Registers handlers, processes jobs in batches, supports daemon mode
- **Built-in handlers**: BackupHandler, RestoreHandler, ContentSchedulerHandler, ViewSchedulerHandler
- **Endpoints** (`/api/v1/tenants/:tenant/jobs`):
  - `POST /` - Create job
  - `GET /` - List jobs (filter: job_type, status, created_by, from_date, to_date)
  - `GET /stats` - Job statistics
  - `GET /:id` - Get job
  - `POST /:id/cancel` - Cancel pending job
  - `POST /:id/retry` - Retry failed job
  - `POST /:id/execute` - Force execute job immediately
- **CLI**:
  - `cargo run -- job-worker` - Run worker daemon
  - `--tenant <id>` - Process only specific tenant
  - `--once` - Run once then exit
  - `--batch-size <n>` - Jobs per batch (default: 10)
  - `--poll-interval <secs>` - Daemon poll interval (default: 5)
  - `--job-types backup,restore` - Filter by job types

## Current Milestone
See [doc/ROADMAP.md](doc/ROADMAP.md)

## CLI Commands
```bash
cargo build                                    # Build
cargo run                                      # Run API server (default)
cargo run -- serve                             # Run API server explicitly
cargo run -- run                               # Run API server
cargo run -- run -i resources/examples         # Run with import from directory
cargo run -- run -i file.yaml -i dir/          # Run with import (files + dirs)
cargo run -- -s config.yaml serve              # Run with storage config
cargo run -- import file.yaml                  # Import YAML file
cargo run -- import resources/examples         # Import from directory
cargo run -- import a.yaml b.yaml dir/         # Import files and directories
cargo run -- migrate --source mem --target pg  # Migrate data between storages
cargo run -- migrate --source mem --target pg --dry-run  # Dry run migration
cargo run -- migrate --source mem --target pg --collections tenants,users  # Migrate specific collections
cargo run -- scheduler                         # Process scheduled content (auto-publish/unpublish)
cargo run -- scheduler --tenant my-tenant      # Process only specific tenant
cargo run -- scheduler --dry-run               # Preview changes without applying
cargo run -- view-scheduler                    # Process scheduled view regenerations
cargo run -- view-scheduler --tenant my-tenant # Process only specific tenant
cargo run -- view-scheduler --dry-run          # Preview changes without applying
cargo run -- export my-tenant -o backup.zip    # Export tenant to ZIP backup
cargo run -- export my-tenant -o backup.json --format json  # Export as JSON
cargo run -- export my-tenant -o backup.zip --attachments   # Include attachment files
cargo run -- restore backup.zip                # Restore from backup file
cargo run -- restore backup.zip --tenant new-tenant         # Restore to new tenant
cargo run -- restore backup.zip --conflict overwrite        # Overwrite existing records
cargo run -- restore backup.zip --dry-run      # Preview restore without writing
cargo run -- job-worker                        # Run job worker daemon
cargo run -- job-worker --once                 # Process jobs once then exit
cargo run -- job-worker --tenant my-tenant     # Process only specific tenant
cargo run -- job-worker --job-types backup,restore  # Filter by job types
cargo test                                     # Run tests
```

## Docker Compose & Scripts
```bash
bin/up.sh [profile]     # Start Docker (default|postgres|test|integration|migrate|seed)
bin/down.sh [profile]   # Stop Docker
bin/integration-test.sh [test-file]  # Run hurl integration tests
# Windows: use .bat instead of .sh
```
- **Profiles**: `default` (postgres:5431), `test`, `integration` (app + hurl), `load-tests` (app + k6), `migrate`, `seed`
- **Dev DB**: `postgres://pmp:pmp_secret@localhost:5431/pmp_cms`
- **Test DB**: Internal only (no exposed port)

## Database Seeding
```bash
bin/up.sh seed          # Run migrations + seed data
bin/up.sh migrate       # Run migrations only
```
- **Seed location**: `db/seeds/001_seed_data.sql`
- **Demo tenant**: `demo-tenant`
- **Demo users** (password: `Password123`):
  - `admin@demo.local` - Admin role
  - `editor@demo.local` - Editor role
  - `author@demo.local` - Author role
- **Seed includes**: Tenant, environments (dev/staging/prod), roles, groups, users, tags, categories, entity types (article/page/product), sample entities, attachment types, workflow, views with triggers, webhook

## Integration Tests
```bash
bin/integration-test.sh              # Run all hurl tests
bin/integration-test.sh 01_health.hurl  # Run specific test
```

## Load Testing
```bash
bin/load-test.sh                       # Run quick test (default)
bin/load-test.sh quick-test.js         # Run quick 30s test
bin/load-test.sh scenarios.js          # Full test suite (smoke, load, stress)
# Windows: use .bat instead of .sh
```
- **Location**: `tests/hurl/` - Hurl HTTP test files
- **Tests**: 01_health, 02_tenants, 03_auth, 04_users_roles_groups, 05_environments, 06_tags, 07_categories, 08_entity_types, 09_entities, 10_workflows, 11_attachments, 12_translations, 13_views, 14_public_api, 15_cdn, 16_jobs, 18_namespaces, 19_backup_v2
- **Docker**: Builds app with Dockerfile, runs hurl container for tests

## Entity Search
- `GET /api/v1/tenants/:tenant/entities?q=search_term` - Full-text search across external_id and data
- `GET /api/v1/tenants/:tenant/entities?status=published` - Filter by status (draft, pending, published, archived)

## API Documentation
- `/swagger-ui/` - Swagger UI with interactive API documentation
- `/api-docs/openapi.json` - OpenAPI 3.0 JSON specification

## Environment Variables
- `SERVER_HOST` - API host (default: 127.0.0.1)
- `SERVER_PORT` - API port (default: 3000)
- `STORAGE_CONFIG` - Path to storage config YAML/JSON file
- `STORAGE_PATH` - Default storage path (default: ./data)
- `DATABASE_URL` - PostgreSQL connection URL (for integration tests)
- `JWT_SECRET` - Secret key for JWT signing (default: dev key, change in production)
- `RATE_LIMIT_RPS` - Rate limit requests per second (default: 100)
- `RATE_LIMIT_BURST` - Rate limit burst size (default: 50)
- `PUBLIC_RATE_LIMIT_RPS` - Public API rate limit requests per second (default: 50)
- `PUBLIC_RATE_LIMIT_BURST` - Public API rate limit burst size (default: 25)
- `URL_SIGNING_SECRET` - Secret for signed URLs (falls back to JWT_SECRET)
- `URL_SIGNING_EXPIRES_SECS` - Default signed URL expiration (default: 3600)
- `URL_SIGNING_REQUIRED` - Require signed URLs for attachments (default: false)

## PostgreSQL Storage Options
```yaml
storages:
  - id: pg-main
    name: PostgreSQL Main
    type: postgres
    connection: postgres://user:pass@localhost/pmp_cms
    options:
      max_connections: 10
      min_connections: 1
      connect_timeout_secs: 30
      idle_timeout_secs: 600
      run_migrations: true
```
