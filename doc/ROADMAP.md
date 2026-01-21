# PMP-CMS Roadmap

## Overview

A flexible CMS built with Rust (API) and jQuery + Tailwind CSS (UI). Key architectural features:
- **Per-model storage**: Models can have their own storage implementation assigned
- **Multi-tenancy**: All resources are scoped to tenants
- **Versioning**: Categories, EntityTypes, and Entities support version history
- **Environments**: Content can be promoted/demoted between environments (dev, staging, production)
- **CLI with YAML import**: Bulk data import from YAML files

---

## Milestone 1: Project Foundation (COMPLETED)

### 1.1 Project Setup
- [x] Initialize Cargo workspace
- [x] Configure dependencies (axum, serde, tokio, sqlx, uuid, chrono)
- [x] Set up project structure
- [x] Configure logging and error handling

### 1.2 Storage Abstraction Layer
- [x] Define `Storage` trait with generic CRUD operations
- [x] Define `StorageRegistry` to manage multiple storage backends
- [x] Storage configuration schema (type, connection, options)
- [x] Storage factory pattern

### 1.3 Storage Implementations
- [x] `InMemoryStorage` - for development/testing
- [x] `FilesystemStorage` - JSON files on disk
- [x] Unit tests for each implementation

### 1.4 Core Domain Models
- [x] `User` entity (with storage_id, external_id, tenant_id)
- [x] `Category` entity with versioning (Category + CategoryVersion)
- [x] `EntityType` with versioning (EntityType + EntityTypeVersion)
- [x] `Entity` with versioning (Entity + EntityVersion)
- [x] `Tag` entity (with storage_id, external_id, tenant_id)
- [x] `Workflow` entities (with storage_id, external_id, tenant_id)
- [x] `Role` entity (with storage_id, external_id, tenant_id)
- [x] `UserGroup` entity (with storage_id, external_id, tenant_id)
- [x] `Tenant` entity for multi-tenancy
- [x] `Environment` entity for deployment environments

### 1.5 External ID System
- [x] All models have `external_id` field (max 100 chars, alphanumeric + hyphens)
- [x] Default value: UUID (same as id)
- [x] Validation: `[a-zA-Z0-9-]+` pattern
- [x] Unique per model (Entity: unique per entity_type_id + external_id)
- [x] Updatable via PUT requests

---

## Milestone 2: Multi-tenancy & Environments (COMPLETED)

### 2.1 Tenant Model
- [x] `Tenant` model (id, external_id, name, description, storage_id)
- [x] Tenant CRUD API endpoints
- [x] All resources scoped to tenant via URL: `/api/v1/tenants/:tenant_external_id/...`

### 2.2 Environment Model
- [x] `Environment` model (id, tenant_id, external_id, name, description)
- [x] Environment CRUD API endpoints
- [x] Environments scoped to tenant

### 2.3 Content Versioning
- [x] Category split into Category (base) + CategoryVersion
- [x] EntityType split into EntityType (base) + EntityTypeVersion
- [x] Entity split into Entity (base) + EntityVersion
- [x] Each version can be assigned to multiple environments
- [x] Default: Get latest version
- [x] Filter by environment: `?environment_id=:uuid`

### 2.4 Version Promotion
- [x] `POST /:id/promote` - Add environment to version
- [x] `POST /:id/demote` - Remove environment from version
- [x] `GET /:id/versions` - List all versions
- [x] `GET /:id/versions/:version` - Get specific version

### 2.5 CLI & Data Import (COMPLETED)
- [x] CLI with clap (serve, import commands)
- [x] YAML import for all models
- [x] Cross-reference resolution via external_id
- [x] Versioned model import (creates base + v1)
- [x] Sample import file (examples/import-sample.yaml)

---

## Milestone 3: Storage Configuration System (COMPLETED)

### 3.1 Storage Registry
- [x] `StorageConfig` model (id, name, type, connection, options)
- [x] Runtime storage registration
- [x] Storage health checks
- [x] Default storage fallback

### 3.2 Per-Model Storage Mapping
- [x] Users, Categories, Tags, Workflows, EntityTypes have storage_id
- [x] StorageAware trait for per-model storage routing
- [x] StorageResolver for dynamic storage resolution at runtime
- [x] Storage configuration loading from YAML/JSON files
- [x] Storage management API endpoints (GET /api/v1/storages, GET /api/v1/storages/health)
- [x] Storage migration utilities (CLI command: `cargo run -- migrate`)

---

## Milestone 4: Categories & Tags (COMPLETED)

### 4.1 Categories (with Versioning)
- [x] Category model (id, tenant_id, external_id)
- [x] CategoryVersion model (version data, environment_ids)
- [x] Hierarchical support (parent_id on version)
- [x] CRUD API endpoints with versioning

### 4.2 Tags
- [x] Tag model (id, tenant_id, name, slug)
- [x] CRUD API endpoints
- [x] Tag autocomplete

---

## Milestone 5: Entities (Content) (COMPLETED)

### 5.1 Entity Schema System
- [x] EntityType model (id, tenant_id, external_id)
- [x] EntityTypeVersion model (name, schema, environment_ids)
- [x] JSON Schema validation
- [x] CRUD for EntityType with versioning

### 5.2 Entity Management
- [x] Entity model (id, tenant_id, external_id, entity_type_id)
- [x] EntityVersion model (data, status, category_ids, tag_ids, environment_ids)
- [x] Storage resolved from EntityType.storage_id
- [x] Entity-Category many-to-many relationship (category_ids on version)
- [x] Entity-Tag many-to-many relationship (tag_ids on version)
- [x] CRUD API with versioning
- [x] Filtering by external_ids, category_ids, category_external_ids, environment_id

---

## Milestone 6: Workflows (COMPLETED)

### 6.1 Workflow Definition
- [x] Workflow model (id, tenant_id, name, entity_type_id, storage_id)
- [x] WorkflowStep model (with is_initial, is_final flags)
- [x] WorkflowTransition model with role-based permissions
- [x] WorkflowHistory model for audit log

### 6.2 Workflow Execution
- [x] Status transitions
- [x] Transition validation (from current step)
- [x] Audit log (WorkflowHistory)

### 6.3 Workflow API
- [x] CRUD for workflows (/api/v1/tenants/:tenant/workflows)
- [x] GET /api/v1/tenants/:tenant/entities/:id/transitions
- [x] POST /api/v1/tenants/:tenant/entities/:id/transition
- [x] GET /api/v1/tenants/:tenant/entities/:id/workflow-history

---

## Milestone 7: PostgreSQL Storage (COMPLETED)

### 7.1 Database Schema
- [x] Migrations with sqlx-cli
- [x] All core tables with tenant_id and versioning (JSONB-based flexible schema)

### 7.2 PostgresStorage Implementation
- [x] Implement `Storage` trait
- [x] Connection pooling (PgPoolOptions)
- [x] Transaction support (begin_transaction, in_transaction, *_in_tx methods)
- [x] Integration tests (tests/postgres_integration.rs)

---

## Milestone 8: Admin UI (COMPLETED)

### 8.1 UI Foundation
- [x] Static file serving
- [x] Base layout with Tailwind CSS
- [x] jQuery AJAX utilities
- [x] Tenant selector

### 8.2 Management Pages
- [x] Dashboard
- [x] Storage configurations page
- [x] Categories page
- [x] Tags page
- [x] EntityTypes page
- [x] Entities page
- [x] Environments page
- [x] Workflows page

### 8.3 Entity Editor
- [x] Dynamic form from JSON schema
- [x] Version comparison
- [x] Environment promotion UI
- [x] Workflow transitions UI

---

## Milestone 9: Advanced Features (COMPLETED)

- [x] Full-text search (entity search via `q` parameter across external_id and data fields)
- [ ] Media management (deferred to Milestone 12: Attachments)
- [x] API rate limiting (governor-based middleware with configurable RPS/burst via env vars)
- [x] OpenAPI documentation (Swagger UI at /swagger-ui/, schema documentation for all DTOs)

---

## Milestone 10: User & Access Management (COMPLETED)

### 10.1 Role Management
- [x] Role model (id, tenant_id, name, description, permissions)
- [x] CRUD API endpoints for roles
- [x] Permission definitions (create, read, update, delete per resource)
- [x] Default roles (admin, editor, author, viewer) - `create_default_roles()` function
- [x] POST /roles/initialize-defaults endpoint to create all default roles for a tenant

### 10.2 User Group Management
- [x] UserGroup model (id, tenant_id, name, description, role_ids)
- [x] CRUD API endpoints for groups
- [x] Group hierarchy support (parent_id field with circular reference validation)
- [x] RBAC inherits roles from parent groups (recursive traversal)

### 10.3 User Domain
- [x] User model (id, tenant_id, email, password_hash, name, role_ids, group_ids)
- [x] Password hashing (argon2)
- [x] User-Role many-to-many relationship
- [x] User-Group many-to-many relationship
- [x] User validation (email, password strength, name)

### 10.4 User API
- [x] POST /api/v1/tenants/:tenant/users
- [x] GET /api/v1/tenants/:tenant/users
- [x] GET /api/v1/tenants/:tenant/users/:id
- [x] PUT /api/v1/tenants/:tenant/users/:id
- [x] DELETE /api/v1/tenants/:tenant/users/:id

### 10.5 Authentication
- [x] POST /api/auth/login (JWT)
- [x] POST /api/auth/logout
- [x] Auth middleware (validates JWT tokens, extracts CurrentUser)
- [x] Role-based access control (RBAC with check_permission and require_permission middleware)

### 10.6 Admin UI (Auth)
- [x] Login UI (login screen, error handling, token storage)
- [x] Users page (list, create, edit, delete with roles/groups assignment)
- [x] Roles page (list, create, edit, delete with permissions editor)
- [x] Groups page (list, create, edit, delete with role assignment)
- [x] User info display and logout button in sidebar

---

## Milestone 11: Translations (COMPLETED)

### 11.1 Translation Models
- [x] `EntityTranslation` model (id, entity_version_id, locale, data)
- [x] `CategoryTranslation` model (id, category_version_id, locale, name, description)
- [x] Locale validation (ISO 639-1 codes)
- [x] Main language stored in base version (unchanged)

### 11.2 Translation API
- [x] `GET /api/v1/tenants/:tenant/entities/:id/translations` - List translations
- [x] `GET /api/v1/tenants/:tenant/entities/:id/translations/:locale` - Get by locale
- [x] `PUT /api/v1/tenants/:tenant/entities/:id/translations/:locale` - Create/update
- [x] `DELETE /api/v1/tenants/:tenant/entities/:id/translations/:locale` - Delete
- [x] Same endpoints for categories

### 11.3 Translation Features
- [x] Fallback to main language when translation missing
- [x] `?locale=:code` query parameter for content retrieval
- [x] Translation completeness status (via list translations endpoint)
- [x] Bulk translation export/import (JSON/YAML)

### 11.4 Admin UI (Translations)
- [x] Translation editor per entity/category
- [x] Side-by-side comparison with main language
- [x] Translation status indicators (in translation modal)

---

## Milestone 12: Attachments (COMPLETED)

### 12.1 AttachmentType Model
- [x] `AttachmentType` model (id, tenant_id, external_id, name, storage_id)
- [x] Allowed MIME types configuration (with wildcard pattern matching)
- [x] Max file size configuration
- [x] Storage resolved from AttachmentType.storage_id (via FileStorage trait)

### 12.2 Attachment Model
- [x] `Attachment` model (id, tenant_id, external_id, attachment_type_id, filename, mime_type, size, path, metadata)
- [x] File upload handling (multipart form upload)
- [ ] Thumbnail generation (optional, for images) - deferred

### 12.3 Attachment API
- [x] `POST /api/v1/tenants/:tenant/attachment-types` - CRUD for types
- [x] `POST /api/v1/tenants/:tenant/attachments/upload/:attachment_type_id` - Upload file
- [x] `GET /api/v1/tenants/:tenant/attachments/:id` - Get metadata
- [x] `GET /api/v1/tenants/:tenant/attachments/:id/download` - Download file
- [x] `PUT /api/v1/tenants/:tenant/attachments/:id` - Update metadata
- [x] `DELETE /api/v1/tenants/:tenant/attachments/:id` - Delete

### 12.4 Entity-Attachment Integration
- [x] Link attachments to entities (attachment_ids on EntityVersion)
- [x] Attachment field type in EntityType schema (widget types: `attachment`, `attachments`)

### 12.5 Admin UI (Attachments)
- [x] AttachmentTypes management page
- [x] Attachments management page with upload
- [x] Attachment picker widget in entity editor
- [x] Attachment browser/picker modal

---

## Milestone 13: Caching Layer (COMPLETED)

### 13.1 Cache Abstraction
- [x] Define `Cache` trait with get, set, delete, clear, stats, keys operations
- [x] TTL (time-to-live) support for cached entries
- [x] Cache key generation strategy (CacheKey utility with model, collection, tenant patterns)
- [x] `CacheRegistry` to manage multiple cache backends

### 13.2 Cache Implementations
- [x] `InMemoryCache` - HashMap-based with TTL eviction and max entries
- [x] `FilesystemCache` - JSON files on disk with TTL metadata
- [x] `RedisCache` - Redis-based distributed cache (requires `redis` feature)
- [x] Unit tests for each implementation (39 tests)

### 13.3 Cache Configuration
- [x] `CacheConfig` model (id, name, type, connection, default_ttl_secs, max_entries, options)
- [x] `CacheFactory` creates cache instances from configuration
- [x] `CacheType` enum (Memory, Filesystem, Redis)
- [x] Default cache fallback via CacheRegistry

### 13.4 Cache Strategies
- [x] Read-through caching via CachedStorage wrapper (check cache first, then storage)
- [x] Write-through caching (cache on create, update cache on update)
- [x] Cache deletion on record delete
- [ ] Cache warming utilities (deferred - not implemented)

### 13.5 Cache Integration
- [x] `CachedStorage` wrapper integrates with Storage trait
- [x] Cache health check endpoint (`GET /api/v1/caches/health`)
- [x] Cache statistics endpoint (`GET /api/v1/caches/stats`)
- [x] Cache clear endpoint (`POST /api/v1/caches/clear`) with pattern support
- [x] Individual cache endpoints (`GET /api/v1/caches/:id`, `GET /api/v1/caches/:id/stats`)

### 13.6 Admin UI (Caching)
- [x] Cache backends page with cards display
- [x] Cache statistics display (hits, misses, hit rate, entries, size)
- [x] Manual cache clear buttons (individual and all caches)
- [x] Refresh stats button

---

## Milestone 14: Content Scheduling (COMPLETED)

### 14.1 Scheduling Fields
- [x] Add `publish_at` field to EntityVersion (optional DateTime)
- [x] Add `unpublish_at` field to EntityVersion (optional DateTime)
- [x] Add `scheduled_status` enum (None, Scheduled, Published, Expired)
- [x] Validation: unpublish_at must be after publish_at

### 14.2 Scheduling Logic
- [x] Auto-compute effective status based on current time (scheduled_status method)
- [x] Filter content by effective status in list endpoints
- [x] `?include_scheduled=true` to include future content (for editors)
- [x] `?include_expired=true` to include past content (for editors)
- [x] `?scheduled_status=scheduled|published|expired|none` filter parameter

### 14.3 Scheduling API
- [x] `PUT /entities/:id/schedule` - Set publish_at and unpublish_at
- [x] `DELETE /entities/:id/schedule` - Clear scheduling dates
- [x] `GET /entities/scheduled` - List all scheduled content
- [x] `GET /entities/expiring?days=7` - List content expiring soon
- [x] `POST /entities/bulk-schedule` - Bulk set/clear schedules

### 14.4 Scheduler CLI Command
- [x] `cargo run -- scheduler` - CLI command for cron/k8s
- [x] `--tenant <id>` - Process specific tenant only
- [x] `--batch-size <n>` - Limit entities per run
- [x] `--dry-run` - Preview changes without applying
- [x] Auto-publish entities when publish_at is reached
- [x] Auto-unpublish (archive) entities when unpublish_at is reached

### 14.5 Admin UI (Scheduling)
- [x] Date/time pickers for publish_at and unpublish_at in entity editor
- [x] Schedule validation with error display
- [x] Clear schedule button
- [x] Scheduled content calendar view (calendar.js component)
- [x] Visual indicators for scheduled/expired content in lists (badges with time countdown)
- [x] Bulk selection with checkboxes in entity list
- [x] Bulk schedule modal for setting/clearing schedules
- [x] Schedule filters (scheduled_status, include_expired)
- [x] Quick filters: "View Scheduled", "Expiring Soon"

---

## Milestone 15: Integration Tests (COMPLETED)

### 15.1 Docker Infrastructure
- [x] Multi-stage Dockerfile for Rust application
- [x] Docker Compose with `integration` profile
- [x] App container with health checks
- [x] Hurl container for HTTP testing
- [x] PostgreSQL test database container

### 15.2 Test Runner Scripts
- [x] `bin/integration-test.sh` (Linux/Mac)
- [x] `bin/integration-test.bat` (Windows)
- [x] Run all tests or specific test file
- [x] Auto-cleanup of containers

### 15.3 Hurl Test Files
- [x] `01_health.hurl` - Health and storage endpoints
- [x] `02_tenants.hurl` - Tenant CRUD
- [x] `03_auth.hurl` - JWT authentication
- [x] `04_users_roles_groups.hurl` - RBAC system
- [x] `05_environments.hurl` - Environment management
- [x] `06_tags.hurl` - Tags with autocomplete
- [x] `07_categories.hurl` - Category versioning
- [x] `08_entity_types.hurl` - Entity type schemas
- [x] `09_entities.hurl` - Entities with scheduling
- [x] `10_workflows.hurl` - Workflow transitions
- [x] `11_attachments.hurl` - Attachment types and files
- [x] `12_translations.hurl` - Translation CRUD

---

## Milestone 16: Comprehensive Integration Tests (COMPLETED)

### 16.1 Workflow Operations
- [x] Entity workflow transitions (GET /:id/transitions)
- [x] Execute workflow transition (POST /:id/transition)
- [x] Workflow history (GET /:id/workflow-history)
- [x] Invalid transition rejection (400/404)
- [x] Transition with comment/metadata

### 16.2 Attachment File Operations
- [x] Multipart file upload (POST /attachments/upload/:type_id)
- [x] File download (GET /attachments/:id/download)
- [x] MIME type validation
- [x] Invalid MIME type rejection (400)
- [x] Attachment metadata update

### 16.3 Cache System
- [x] Get individual cache (GET /caches/:id)
- [x] Cache statistics (GET /caches/:id/stats)
- [x] All cache stats (GET /caches/stats)
- [x] Clear specific cache (POST /caches/clear with cache_id)
- [x] Clear by pattern (POST /caches/clear with pattern)
- [x] Clear non-existent cache (404)

### 16.4 Storage System
- [x] Get individual storage (GET /storages/:id)
- [x] Non-existent storage (404)

### 16.5 Translation Bulk Operations
- [x] Bulk import translations (POST /translations/import)
- [x] Import entities and categories
- [x] Import validation errors (non-existent entity, invalid locale)
- [x] Import updates existing translations

### 16.6 RBAC Permission Enforcement
- [ ] Permission denied (403 responses) - Skipped: RBAC middleware not enforced by default
- [ ] Role-based limitations - Deferred

### 16.7 Scheduling Edge Cases
- [x] Filter by scheduled_status parameter
- [x] include_scheduled and include_expired query params
- [x] Invalid schedule rejection (unpublish before publish)
- [x] Schedule with only publish_at
- [x] Schedule with only unpublish_at
- [x] Bulk schedule clear

### 16.8 API Documentation
- [x] OpenAPI JSON endpoint (/api-docs/openapi.json)
- [x] Swagger UI accessibility (/swagger-ui/)

---

## Milestone 17: Integration Test Edge Cases (COMPLETED)

### 17.1 Pagination Tests
- [x] List entities with limit parameter
- [x] List entities with offset parameter
- [x] Pagination edge cases (limit=0 uses default, very large limit works)
- [x] Empty results with offset beyond data

### 17.2 404 Not Found Tests
- [x] GET non-existent user, role, group
- [x] GET non-existent tag, category, entity type
- [x] GET non-existent entity, environment, workflow
- [x] GET non-existent attachment type, attachment
- [x] PUT/DELETE non-existent resources
- [x] Invalid UUID format handling (returns 400)

### 17.3 Entity Type Relations
- [x] Create entity type with one_to_one relation
- [x] Create entity type with one_to_many relation
- [x] Create entity type with many_to_one relation
- [x] Create entity type with many_to_many relation
- [x] Relation with inverse_name
- [x] Invalid relation type (returns 422)
- Note: Non-existent target type is not validated (documented behavior)

### 17.4 Schema Validation Edge Cases
- [x] Entity data maxLength constraint violation
- [x] Entity data minLength constraint violation
- [x] Entity data pattern constraint violation
- [x] Entity data enum constraint violation
- [x] Entity data type mismatch (string vs number)

### 17.5 Invalid Reference Tests
- [x] Entity with non-existent category_ids (currently succeeds - documented behavior)
- [x] Entity with non-existent tag_ids (currently succeeds - documented behavior)
- [x] Promote to non-existent environment (404)
- [x] Workflow transition with invalid step_id (400/404)

### 17.6 Circular Reference Detection
- [x] Category with circular parent_id chain (400)
- [x] Group with circular parent_id chain (400)
- [x] Self-reference detection (400)

### 17.7 File Upload Edge Cases
- [x] Upload file over size limit (400)
- [x] Upload empty file (0 bytes) - succeeds
- [x] Attachment filter by mime_type parameter
- [x] Attachment filter by attachment_type_id parameter

### 17.8 Translation Edge Cases
- [x] Export translations (entities, categories, all)
- [x] Import with empty/invalid structure (returns 0 imports)
- [x] Import for non-existent entity (returns error in response)
- [x] Invalid locale validation (400)
- [x] Unicode and special characters support

### 17.9 Uniqueness Validation
- [x] Cross-tenant uniqueness tested (same external_id in different tenants succeeds)
- Note: Uniqueness is NOT enforced at API level for in-memory storage
- Note: Database-level constraints apply when using PostgreSQL storage

---

## Milestone 18: Performance (COMPLETED)

### 18.1 Load Testing
- [x] Set up k6 load testing framework
- [x] Create load test scenarios (smoke, load, stress)
- [x] Establish performance baselines
- [x] Document performance characteristics in tests/load/README.md

### 18.2 Query Optimization
- [x] Add database indexes for common query patterns (002_performance_indexes.sql)
- [x] Indexes for tenant+collection, entity_type, status, scheduling, FTS
- [x] Partial indexes for collection-specific queries

### 18.3 Caching Strategies
- [x] Add Cache-Control headers middleware
- [x] Path-based cache configuration (static, health, content endpoints)
- [x] Vary header for content negotiation
- [x] ETag generation utilities (for future use)

### 18.4 Connection Pooling
- [x] Configurable pool settings (max/min connections, timeouts)
- [x] Pool statistics endpoint (GET /api/v1/stats)
- [x] Unified stats endpoint with storage, cache, and pool metrics

---

## Milestone 19: Security (COMPLETED)

### 19.1 RBAC Enforcement
- [x] Security headers middleware (X-Content-Type-Options, X-Frame-Options, X-XSS-Protection, CSP, etc.)
- [x] Optional auth middleware on tenant-scoped routes
- [x] Extended Resource enum with Attachments, AttachmentTypes, Translations, Storages, Caches
- [x] HSTS support via ENABLE_HSTS env var

### 19.2 Audit Logging
- [x] AuditLog model (tenant_id, user_id, action, resource_type, resource_id, old_value, new_value, ip, user_agent)
- [x] AuditAction enum (Create, Read, Update, Delete, Login, Logout, PasswordChange, PermissionChange, Export, Import)
- [x] AuditLogger service for logging operations
- [x] Audit log query API (`GET /tenants/:tenant/audit-logs`, `GET /tenants/:tenant/audit-logs/:id`)
- [x] Query filtering by user, action, resource type, date range

### 19.3 API Key Authentication
- [x] ApiKey model (tenant_id, name, key_hash, key_prefix, role_ids, scopes, rate_limit, expires_at)
- [x] ApiKeyScope enum (Read, Write, Delete, Admin)
- [x] API key middleware with X-API-Key header validation
- [x] API key management endpoints (CRUD + revoke)
- [x] Secure key generation with SHA-256 hashing

### 19.4 Rate Limiting Enhancements
- [x] Rate limit headers (X-RateLimit-Limit, X-RateLimit-Remaining, X-RateLimit-Reset)
- [x] Headers included on both successful and rate-limited responses
- [x] Retry-After header on 429 responses

---

## Milestone 20: Webhooks (COMPLETED)

### 20.1 Webhook Model
- [x] Create Webhook model (tenant_id, url, events, secret, active, headers, timeout, max_retries)
- [x] Webhook CRUD API endpoints
- [x] Webhook event types (entity.*, category.*, entity_type.*, tag.*, user.*, attachment.*, workflow.*)
- [x] Webhook signature generation (HMAC-SHA256)

### 20.2 Event Dispatch
- [x] Async webhook delivery queue (mpsc channel with background worker)
- [x] Retry logic with exponential backoff (2^n seconds, max 5 minutes)
- [x] Webhook delivery logs (WebhookDelivery model)
- [x] Dead letter queue for failed webhooks (DeliveryStatus::Failed after max retries)

### 20.3 Webhook Management
- [x] Test webhook endpoint (POST /:id/test)
- [x] Webhook delivery history API (GET /deliveries, GET /deliveries/:id)
- [x] Regenerate secret endpoint (POST /:id/regenerate-secret)
- [x] Retry failed delivery endpoint (POST /deliveries/:id/retry)
- [x] Admin UI for webhook management (CRUD, test, status)

---

## Milestone 21: Views Feature (COMPLETED)

### 21.1 Domain Models
- [x] `View` model (id, tenant_id, external_id, name, description, is_active)
- [x] `ViewField` model (id, view_id, key, name, query, order, depends_on)
- [x] `ViewTrigger` model (id, view_id, trigger_type, event_config, schedule_config)
- [x] `ViewOutput` model (id, view_id, data, generated_at, generation_ms, expires_at)
- [x] Query types: Entities, Categories, SingleEntity, SingleCategory, Static
- [x] Trigger types: Event (webhook-based), Schedule (cron-based)

### 21.2 ViewGenerator Service
- [x] Load view fields sorted by dependencies (topological sort)
- [x] Execute field queries (entities, categories, single entity/category, static)
- [x] Query filtering (entity type, category, tag, status, environment)
- [x] Query sorting and pagination
- [x] Build combined JSON output

### 21.3 View API Endpoints
- [x] `POST /views` - Create view
- [x] `GET /views` - List views
- [x] `GET /views/:id` - Get view
- [x] `PUT /views/:id` - Update view
- [x] `DELETE /views/:id` - Delete view
- [x] `GET /views/:id/fields` - List fields
- [x] `POST /views/:id/fields` - Add field
- [x] `PUT /views/:id/fields/:field_id` - Update field
- [x] `DELETE /views/:id/fields/:field_id` - Delete field
- [x] `GET /views/:id/triggers` - List triggers
- [x] `POST /views/:id/triggers` - Add trigger
- [x] `PUT /views/:id/triggers/:trigger_id` - Update trigger
- [x] `DELETE /views/:id/triggers/:trigger_id` - Delete trigger
- [x] `GET /views/:id/output` - Get cached output
- [x] `POST /views/:id/regenerate` - Force regenerate

### 21.4 Event Triggers
- [x] ViewEventHandler service
- [x] Subscribe to webhook events (entity.created, entity.updated, etc.)
- [x] Event pattern matching (entity.*, category.*, etc.)
- [x] Entity type and category filtering
- [x] Debounce support (configurable per trigger)

### 21.5 Schedule Triggers
- [x] Cron expression parsing (using `cron` crate)
- [x] ViewScheduler CLI command (`cargo run -- view-scheduler`)
- [x] `--tenant` filter option
- [x] `--batch-size` option
- [x] `--dry-run` mode
- [x] Next run time calculation

---

## Milestone 22: Content Delivery ✓

### 22.1 Public API
- [x] Read-only public endpoints (no auth required)
- [x] Configure public access per environment (`is_public` flag)
- [x] Public API rate limiting (PUBLIC_RATE_LIMIT_RPS/BURST)
- [x] API versioning (v1)

### 22.2 Content Delivery Optimization
- [x] HTTP caching headers (Cache-Control, ETag, CDN-Cache-Control)
- [x] Conditional requests (If-None-Match → 304 Not Modified)
- [x] Content compression (gzip, brotli via tower-http)
- [x] Vary header for cache key variations

### 22.3 CDN Integration
- [x] Cache invalidation API (`/api/v1/cdn/invalidate`, `/batch-invalidate`)
- [x] Surrogate keys (Surrogate-Key for Fastly/Varnish, Cache-Tag for CloudFlare)
- [x] CDN configuration documentation (`doc/CDN_INTEGRATION.md`)
- [x] Attachment URL signing (HMAC-SHA256)

---

## Milestone 23: Backup / Restore (COMPLETED)

### 23.1 Data Export
- [x] Full tenant export (JSON/YAML/ZIP)
- [x] Export with attachments (ZIP archive)
- [x] Export CLI command (`cargo run -- export`)
- [x] Export API endpoint (`POST /backup/export`)
- [x] Export formats: JSON, YAML, ZIP

### 23.2 Data Import
- [x] Full tenant import with conflict resolution (Skip, Overwrite, Fail)
- [x] Dry-run mode for import preview
- [x] Import progress reporting (ImportStats)
- [x] Import CLI command (`cargo run -- restore`)
- [x] Import API endpoint (`POST /backup/import`)
- [x] Validate backup endpoint (`POST /backup/validate`)
- [x] Import to different tenant support

### 23.3 Scheduled Backups (Deferred)
- [ ] Backup configuration (schedule, retention, destination)
- [ ] Backup to filesystem or S3-compatible storage
- [ ] Backup encryption
- [ ] Backup notifications

### 23.4 Point-in-Time Recovery (Deferred)
- [ ] Soft delete with retention period
- [ ] Version history retention policies
- [ ] Restore deleted content API

---

## Milestone 24: UI Polish (COMPLETED)

### 24.1 Entity Editor Improvements
- [x] Drag-and-drop field reordering (Sortable.js)
- [x] Rich text editor (Quill.js integration)
- [x] Image upload with preview (existing attachment picker)
- [x] Autosave drafts (localStorage with 30s delay)

### 24.2 Bulk Operations
- [x] Select all / deselect all (existing)
- [x] Bulk delete with confirmation
- [x] Bulk status change (dropdown selector)
- [x] Bulk environment promotion

### 24.3 Navigation & UX
- [x] Breadcrumb navigation
- [x] Keyboard shortcuts (Ctrl+K, Ctrl+N, Ctrl+S, Escape, ?)
- [x] Quick search (Cmd+K with debounced API calls)
- [x] Recent items sidebar (up to 5 items)

### 24.4 Dashboard Enhancements
- [x] Content statistics charts (Chart.js - status, types, schedule)
- [x] Recent activity feed (audit logs)
- [x] Scheduled content widget (upcoming publications)
- [x] Quick actions (enhanced with more options)

---

## Milestone 25: Search

### 25.1 Search Backend Integration
- [ ] Search trait abstraction
- [ ] Meilisearch implementation
- [ ] Elasticsearch implementation (optional)
- [ ] In-memory search fallback

### 25.2 Indexing
- [ ] Automatic indexing on content changes
- [ ] Batch reindexing CLI command
- [ ] Index configuration per entity type
- [ ] Multi-language search support

### 25.3 Search API
- [ ] Full-text search endpoint
- [ ] Faceted search (filter by category, tag, type)
- [ ] Search suggestions / autocomplete
- [ ] Highlight matching terms

### 25.4 Admin UI
- [ ] Global search in header
- [ ] Advanced search filters
- [ ] Search results page
- [ ] Search analytics

---

## Milestone 26: Background Jobs (COMPLETED)

### 26.1 Job Model
- [x] `Job` model (id, tenant_id, external_id, job_type, status, payload, result, error, priority, retries, max_retries, timestamps)
- [x] `JobType` enum (Backup, Restore, ContentScheduler, ViewScheduler, Custom)
- [x] `JobStatus` enum (Pending, Running, Completed, Failed, Cancelled)
- [x] `JobQuery` for filtering jobs
- [x] `JobStats` for aggregated statistics

### 26.2 Job Service Layer
- [x] `JobHandler` trait for implementing job handlers
- [x] `JobQueue` service (enqueue, dequeue, mark_started, mark_completed, mark_failed, cancel, retry)
- [x] `JobExecutor` for processing jobs with registered handlers
- [x] Built-in handlers: BackupHandler, RestoreHandler, ContentSchedulerHandler, ViewSchedulerHandler
- [x] Daemon mode with configurable poll interval
- [x] Single-run mode (`--once` flag)

### 26.3 Job API Endpoints
- [x] `POST /api/v1/tenants/:tenant/jobs` - Create job
- [x] `GET /api/v1/tenants/:tenant/jobs` - List jobs (filter: job_type, status, created_by, date range)
- [x] `GET /api/v1/tenants/:tenant/jobs/stats` - Get job statistics
- [x] `GET /api/v1/tenants/:tenant/jobs/:id` - Get job details
- [x] `POST /api/v1/tenants/:tenant/jobs/:id/cancel` - Cancel pending job
- [x] `POST /api/v1/tenants/:tenant/jobs/:id/retry` - Retry failed job
- [x] `POST /api/v1/tenants/:tenant/jobs/:id/execute` - Force execute job immediately

### 26.4 CLI Command
- [x] `cargo run -- job-worker` - Run job worker daemon
- [x] `--tenant <id>` - Filter by tenant
- [x] `--once` - Run once then exit
- [x] `--batch-size <n>` - Jobs per batch (default: 10)
- [x] `--poll-interval <secs>` - Poll interval (default: 5)
- [x] `--job-types <types>` - Filter by comma-separated job types

### 26.5 Integration Tests
- [x] `tests/hurl/16_jobs.hurl` - Comprehensive job tests
- [x] Job CRUD operations
- [x] Job execution with result verification
- [x] Job cancellation
- [x] Job retry with max_retries validation
- [x] Error cases (404, validation errors)

---

## Milestone 27: Namespaces (COMPLETED)

### 27.1 Namespace Model
- [x] `Namespace` model (id, tenant_id, external_id, name, description, storage_id)
- [x] Namespace CRUD API endpoints
- [x] Namespaces scoped to tenant

### 27.2 Resource-Namespace Associations
- [x] `namespace_ids[]` field on Entity (many-to-many)
- [x] `namespace_ids[]` field on Attachment (many-to-many)
- [x] `namespace_ids[]` field on View (many-to-many)
- [x] Filter resources by namespace: `?namespace_id=:uuid` or `?namespace=:external_id`
- [x] Assign/unassign resources to namespaces via API

### 27.3 Namespace API
- [x] `POST /api/v1/tenants/:tenant/namespaces` - Create namespace
- [x] `GET /api/v1/tenants/:tenant/namespaces` - List namespaces
- [x] `GET /api/v1/tenants/:tenant/namespaces/:id` - Get namespace
- [x] `PUT /api/v1/tenants/:tenant/namespaces/:id` - Update namespace
- [x] `DELETE /api/v1/tenants/:tenant/namespaces/:id` - Delete namespace
- [ ] `GET /api/v1/tenants/:tenant/namespaces/:id/entities` - List entities in namespace (use ?namespace filter instead)
- [ ] `GET /api/v1/tenants/:tenant/namespaces/:id/attachments` - List attachments in namespace (use ?namespace filter instead)
- [ ] `GET /api/v1/tenants/:tenant/namespaces/:id/views` - List views in namespace (use ?namespace filter instead)

### 27.4 Backup Format Refactor (Per-File Structure)
- [x] Refactor ZIP structure: each record as individual JSON file
- [x] V2 ZIP structure:
  ```
  backup-{tenant}-{timestamp}.zip
  ├── manifest.json
  ├── tenant.json
  ├── environments/{external_id}.json
  ├── namespaces/{external_id}.json
  ├── roles/{external_id}.json
  ├── users/{external_id}.json
  ├── categories/{external_id}.json
  ├── entity-types/{external_id}.json
  ├── entities/{external_id}.json
  ├── views/{external_id}.json
  ├── attachments/
  │   ├── metadata/{external_id}.json
  │   └── files/{storage_path}
  └── ...
  ```
- [x] Update exporter to write individual JSON files per record (V2 format)
- [x] Update importer to read from per-file structure (V2 format)
- [x] Maintain backward compatibility with V1 single-file format
- [x] Auto-detect format version on import

### 27.5 Namespace-Scoped Backup/Restore
- [x] Export by namespace(s): `--namespaces ns1,ns2`
- [x] Export API: `POST /backup/export` with `namespaces` parameter
- [x] Import to namespace(s): `--namespaces ns1,ns2`
- [x] Import API: `POST /backup/import` with `namespaces` parameter
- [x] Namespace metadata included in backup manifest
- [x] `--legacy-format` CLI flag for V1 format
- [x] Per-file structure enables selective export by namespace

### 27.6 Admin UI (Namespaces)
- [x] Namespace management page (CRUD)
- [x] Namespace selector/filter in entity list
- [x] Namespace selector/filter in attachment list
- [ ] Bulk assign/unassign to namespace
- [ ] Namespace selection in backup/restore UI

### 27.7 Integration Tests
- [x] `tests/hurl/18_namespaces.hurl` - Namespace CRUD and filtering tests
- [x] `tests/hurl/19_backup_v2.hurl` - Backup V2 format and namespace filtering tests

### 27.8 Database Migration
- [x] `migrations/004_namespaces.sql` - GIN index for namespace_ids filtering

---

## Data Model Relationships

```
Tenant
├── Environment[]
├── User[]
├── Role[]
├── UserGroup[]
├── Category[]
├── Tag[]
├── EntityType[]
├── Entity[]
├── Workflow[]
├── AttachmentType[]
├── Attachment[]
├── Job[]
├── Namespace[]
└── View[]

User
├── tenant_id       → Tenant
├── role_ids[]      → Role (many-to-many)
└── group_ids[]     → UserGroup (many-to-many)

UserGroup
├── tenant_id       → Tenant
└── role_ids[]      → Role (many-to-many)

Category (base)
├── tenant_id       → Tenant
└── versions[]      → CategoryVersion

CategoryVersion
├── category_id     → Category
├── parent_id       → Category (optional)
└── environment_ids[]  → Environment (many-to-many)

EntityType (base)
├── tenant_id       → Tenant
└── versions[]      → EntityTypeVersion

EntityTypeVersion
├── entity_type_id  → EntityType
└── environment_ids[]  → Environment (many-to-many)

Entity (base)
├── tenant_id       → Tenant
├── entity_type_id  → EntityType
└── versions[]      → EntityVersion

EntityVersion
├── entity_id       → Entity
├── category_ids[]  → Category (many-to-many)
├── tag_ids[]       → Tag (many-to-many)
├── author_id       → User
├── attachment_ids[] → Attachment (many-to-many)
└── environment_ids[]  → Environment (many-to-many)

EntityTranslation
├── entity_version_id → EntityVersion
└── locale            → ISO 639-1 code

CategoryTranslation
├── category_version_id → CategoryVersion
└── locale              → ISO 639-1 code

AttachmentType (base)
├── tenant_id       → Tenant
└── storage_id      → Storage resolution

Attachment
├── tenant_id         → Tenant
├── attachment_type_id → AttachmentType
└── (storage resolved from AttachmentType)

CacheConfig (Milestone 13)
├── id, name, type, connection, options
└── (similar pattern to StorageConfig)

EntityVersion (Scheduling - Milestone 14)
├── publish_at        → Optional DateTime
├── unpublish_at      → Optional DateTime
└── scheduled_status  → Computed from dates

Namespace (Milestone 27)
├── tenant_id         → Tenant
└── external_id       → Unique per tenant

Entity.namespace_ids[]      → Namespace (many-to-many)
Attachment.namespace_ids[]  → Namespace (many-to-many)
View.namespace_ids[]        → Namespace (many-to-many)

Workflow
├── tenant_id       → Tenant
└── entity_type_id  → EntityType
```

---

## Technical Stack

| Component | Technology |
|-----------|------------|
| API | Axum + Tokio |
| Serialization | Serde |
| Database | PostgreSQL (SQLx) |
| Cache | Redis (Milestone 13) |
| Auth | JWT + Argon2 |
| JSON Schema | jsonschema |
| UI | jQuery + Tailwind CSS |
| Logging | tracing |

---

## Storage Implementations

| Type | Description |
|------|-------------|
| InMemory | HashMap-based, for dev/testing |
| Filesystem | JSON files on disk |
| PostgreSQL | Full relational database |

---

## Cache Implementations (Milestone 13)

| Type | Description |
|------|-------------|
| InMemory | HashMap-based with TTL eviction |
| Filesystem | JSON files with TTL metadata |
| Redis | Distributed cache for production |

---

## Project Structure

```
pmp-cms/
├── src/
│   ├── main.rs
│   ├── lib.rs
│   ├── config.rs
│   ├── error.rs
│   ├── validation.rs
│   ├── api/
│   │   ├── mod.rs
│   │   ├── routes.rs
│   │   ├── middleware/
│   │   │   └── tenant.rs
│   │   ├── handlers/
│   │   │   ├── paths.rs          # Shared path extractors
│   │   │   ├── tenants.rs
│   │   │   ├── environments.rs
│   │   │   ├── categories.rs     # With versioning
│   │   │   ├── entity_types.rs   # With versioning
│   │   │   ├── entities.rs       # With versioning
│   │   │   ├── users.rs
│   │   │   ├── roles.rs
│   │   │   ├── user_groups.rs
│   │   │   ├── tags.rs
│   │   │   └── backup.rs         # Export/Import/Validate
│   │   └── dto/
│   ├── backup/             # Milestone 23
│   │   ├── mod.rs
│   │   ├── data.rs         # BackupData, TenantExport, BackupManifest
│   │   ├── exporter.rs     # Export service
│   │   ├── importer.rs     # Import service
│   │   └── archive.rs      # ZIP handling
│   ├── job/                # Milestone 26
│   │   ├── mod.rs
│   │   ├── traits.rs       # JobHandler trait
│   │   ├── queue.rs        # JobQueue service
│   │   ├── handler.rs      # Built-in job handlers
│   │   └── executor.rs     # JobExecutor
│   ├── domain/
│   │   ├── mod.rs
│   │   ├── tenant.rs
│   │   ├── environment.rs
│   │   ├── user.rs
│   │   ├── role.rs
│   │   ├── user_group.rs
│   │   ├── category.rs           # Category + CategoryVersion
│   │   ├── tag.rs
│   │   ├── entity.rs             # Entity + EntityVersion + EntityType + EntityTypeVersion
│   │   └── workflow.rs
│   ├── storage/
│   │   ├── mod.rs
│   │   ├── traits.rs
│   │   ├── registry.rs
│   │   ├── memory.rs
│   │   ├── filesystem.rs
│   │   └── postgres.rs
│   └── cache/              # Milestone 13
│       ├── mod.rs
│       ├── traits.rs
│       ├── registry.rs
│       ├── memory.rs
│       ├── filesystem.rs
│       └── redis.rs
├── static/
├── migrations/
├── tests/
│   └── hurl/        # Integration tests
├── bin/             # Scripts (up, down, integration-test)
└── doc/
```
