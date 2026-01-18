# PMP-CMS

A flexible content management system with multi-tenancy, versioning, and configurable storage backends.

## Features

- **Multi-tenancy**: All resources scoped to tenants via URL path
- **Content Versioning**: Categories, EntityTypes, and Entities support full version history
- **Environments**: Promote/demote content between environments (dev, staging, production)
- **Flexible Storage**: Each model can use a different storage backend
- **External IDs**: Custom identifiers for external system integration
- **YAML Import**: Bulk import data from YAML files
- **Hierarchical Categories**: Nested category structures
- **Tags**: Flexible content tagging with autocomplete
- **JSON Schema Validation**: Entity data validated against EntityType schema
- **Form Schema**: Define how entity type fields render in forms
- **Relations**: Define relationships between entity types
- **Workflows**: Configurable approval/publishing workflows
- **Role-based Access**: Users, roles, and groups with permissions
- **Default Roles**: Pre-built admin, editor, author, viewer roles
- **Group Hierarchy**: Nested groups with inherited roles
- **User Validation**: Email, password strength, and name validation
- **Storage Migration**: Migrate data between storage backends via CLI
- **Caching Layer**: Configurable cache backends (InMemory, Filesystem, Redis)

## Tech Stack

- **API**: Rust with Axum
- **UI**: jQuery + Tailwind CSS
- **Storage Options**: In-memory, Filesystem (JSON), PostgreSQL
- **Cache Options**: In-memory (with TTL), Filesystem, Redis (optional)

## Quick Start

```bash
# Clone and build
git clone https://github.com/pmp-platform/pmp-cms.git
cd pmp-cms
cargo build

# Run with default in-memory storage
cargo run

# Or explicitly start the server
cargo run -- serve

# Access Admin UI at http://localhost:3000
```

## CLI Commands

```bash
# Start the API server (default)
cargo run -- serve

# Start with data import (files or directories)
cargo run -- run --import resources/examples
cargo run -- run -i file.yaml -i another.yaml
cargo run -- run -i resources/examples -i extra.yaml

# Start with custom storage configuration
cargo run -- --storage-config storage.yaml serve

# Import data (files or directories, no server)
cargo run -- import data.yaml
cargo run -- import resources/examples
cargo run -- import tenants.yaml content/ more-data.yaml

# Migrate data between storage backends
cargo run -- migrate --source memory --target filesystem
cargo run -- migrate --source memory --target postgres --dry-run
cargo run -- migrate --source mem --target pg --collections tenants,users --overwrite

# Show help
cargo run -- --help
cargo run -- run --help
cargo run -- import --help
cargo run -- migrate --help
```

## Environment Variables

| Variable | Description | Default |
|----------|-------------|---------|
| `SERVER_HOST` | API server host | `127.0.0.1` |
| `SERVER_PORT` | API server port | `3000` |
| `STORAGE_CONFIG` | Path to storage config file | None (uses in-memory) |
| `STORAGE_PATH` | Default storage path | `./data` |
| `DATABASE_URL` | PostgreSQL connection URL | None |
| `JWT_SECRET` | JWT signing secret | `dev-secret-key` |

## YAML Import

Import tenants with all their resources from YAML files. The import format supports:
- Tenants, Environments, Roles, Groups, Users, Tags
- Categories, Entity Types, Entities (with versioning)
- Cross-references via external_id

Example YAML structure:
```yaml
tenants:
  - external_id: my-company
    name: My Company

    environments:
      - external_id: dev
        name: Development
      - external_id: prod
        name: Production

    roles:
      - external_id: admin
        name: Administrator
        permissions:
          - resource: "*"
            permissions: [create, read, update, delete]

    users:
      - external_id: admin-user
        email: admin@example.com
        password: secret123
        name: Admin User
        roles: [admin]

    tags:
      - external_id: featured
        name: Featured

    categories:
      - external_id: tech
        name: Technology
        environments: [dev, prod]

    entity_types:
      - external_id: blog-post
        name: Blog Post
        schema:
          type: object
          properties:
            title: { type: string }
            content: { type: string }
          required: [title, content]
        form_schema:
          fields:
            title:
              type: text
              label: Title
              required: true
            content:
              type: rich-text
              label: Content
          global:
            layout: vertical
        relations:
          - name: author
            target: user
            type: many_to_one
        environments: [dev, prod]

    entities:
      - external_id: hello-world
        entity_type: blog-post
        data:
          title: Hello World
          content: Welcome to our blog!
        status: published
        categories: [tech]
        tags: [featured]
        environments: [dev, prod]
```

See [examples/import-sample.yaml](examples/import-sample.yaml) for a complete example.

## API Structure

All tenant-scoped resources use the URL pattern:
```
/api/v1/tenants/{tenant_external_id}/...
```

### Tenant Management (Top-level)

| Method | Path | Description |
|--------|------|-------------|
| POST | `/api/v1/tenants` | Create tenant |
| GET | `/api/v1/tenants` | List tenants |
| GET | `/api/v1/tenants/:id` | Get tenant |
| PUT | `/api/v1/tenants/:id` | Update tenant |
| DELETE | `/api/v1/tenants/:id` | Delete tenant |

### Tenant-scoped Resources

| Resource | Base Path |
|----------|-----------|
| Users | `/api/v1/tenants/:tenant/users` |
| Roles | `/api/v1/tenants/:tenant/roles` |
| Groups | `/api/v1/tenants/:tenant/groups` (supports parent_id hierarchy) |
| Environments | `/api/v1/tenants/:tenant/environments` |
| Categories | `/api/v1/tenants/:tenant/categories` |
| Tags | `/api/v1/tenants/:tenant/tags` |
| Entity Types | `/api/v1/tenants/:tenant/entity-types` |
| Entities | `/api/v1/tenants/:tenant/entities` |

### Role Management

| Method | Path | Description |
|--------|------|-------------|
| POST | `/api/v1/tenants/:tenant/roles/initialize-defaults` | Create default roles (admin, editor, author, viewer) |

Default roles:
- **admin**: Full CRUD on all resources
- **editor**: Full CRUD on content, read-only on system settings
- **author**: Create/update entities and attachments, read-only on others
- **viewer**: Read-only access to content

### Tag Autocomplete

| Method | Path | Description |
|--------|------|-------------|
| GET | `/api/v1/tenants/:tenant/tags/autocomplete?q=prefix` | Search tags by prefix |

Query parameters:
- `q` (required): Prefix to search for
- `limit` (optional): Maximum results to return (default: 10)

### Versioned Resources (Categories, EntityTypes, Entities)

| Method | Path | Description |
|--------|------|-------------|
| POST | `/:resource` | Create (base + v1) |
| GET | `/:resource` | List (latest versions) |
| GET | `/:resource?environment_id=:uuid` | List for environment |
| GET | `/:resource/:id` | Get (latest version) |
| GET | `/:resource/:id?environment_id=:uuid` | Get for environment |
| PUT | `/:resource/:id` | Update (creates new version) |
| DELETE | `/:resource/:id` | Delete (base + all versions) |
| GET | `/:resource/:id/versions` | List all versions |
| GET | `/:resource/:id/versions/:version` | Get specific version |
| POST | `/:resource/:id/promote` | Promote version to environment |
| POST | `/:resource/:id/demote` | Demote version from environment |

### Version Promotion

Promote a specific version to an environment:
```bash
POST /api/v1/tenants/my-tenant/categories/123/promote
Content-Type: application/json

{
  "version": 2,
  "environment_id": "550e8400-e29b-41d4-a716-446655440000"
}
```

Demote a version from an environment:
```bash
POST /api/v1/tenants/my-tenant/categories/123/demote
Content-Type: application/json

{
  "version": 2,
  "environment_id": "550e8400-e29b-41d4-a716-446655440000"
}
```

### Entity Filters

Filter entities using query parameters:
```
GET /api/v1/tenants/:tenant/entities?external_ids=article-1,article-2
GET /api/v1/tenants/:tenant/entities?category_ids=uuid1,uuid2
GET /api/v1/tenants/:tenant/entities?category_external_ids=tech,news
GET /api/v1/tenants/:tenant/entities?environment_id=uuid
```

## Entity Type Schema Features

Entity types support three schema configurations:

### JSON Schema (required)

Standard JSON Schema for data validation:
```json
{
  "schema": {
    "type": "object",
    "properties": {
      "title": { "type": "string", "maxLength": 200 },
      "price": { "type": "number", "minimum": 0 }
    },
    "required": ["title"]
  }
}
```

### Form Schema (optional)

Define how fields render in UI forms:
```json
{
  "form_schema": {
    "fields": {
      "title": {
        "type": "text",
        "label": "Article Title",
        "placeholder": "Enter title...",
        "required": true,
        "order": 1
      },
      "price": {
        "type": "spinner",
        "label": "Price",
        "min": 0,
        "max": 10000,
        "step": 0.01
      },
      "content": {
        "type": "rich-text",
        "label": "Content",
        "rows": 20
      }
    },
    "groups": {
      "metadata": {
        "label": "Metadata",
        "fields": ["title", "price"],
        "collapsible": true
      }
    },
    "global": {
      "layout": "vertical",
      "submit_label": "Save"
    }
  }
}
```

**Widget Types**: text, textarea, number, spinner, select, multi-select, checkbox, radio, date, datetime, file, rich-text, hidden, attachment, attachments, or any custom type name.

**Field Config Options**: type, label, placeholder, help_text, required, readonly, hidden, default_value, min, max, step, rows, options (for select), accept (for file), order, plus any custom properties.

### Relations (optional)

Define relationships to other entity types:
```json
{
  "relations": [
    {
      "name": "author",
      "target": "user",
      "type": "many_to_one",
      "description": "The author of this article"
    },
    {
      "name": "tags",
      "target": "tag",
      "type": "many_to_many"
    },
    {
      "name": "comments",
      "target": "comment",
      "type": "one_to_many",
      "inverse_name": "article",
      "cascade_delete": true
    }
  ]
}
```

**Relation Types**: one_to_one, one_to_many, many_to_one, many_to_many

**Relation Properties**: name (required), target (entity type external_id), type (required), description, inverse_name, cascade_delete.

### Entity-Attachment Integration

Entities can link to multiple attachments via `attachment_ids`:

```json
{
  "entity_type_id": "<uuid>",
  "data": {"title": "My Article"},
  "attachment_ids": ["<attachment-uuid-1>", "<attachment-uuid-2>"]
}
```

Use `attachment` or `attachments` widget types in form_schema to render attachment pickers.

### External ID

All models support an `external_id` field:
- Max 100 characters
- Alphanumeric characters and hyphens only (`[a-zA-Z0-9-]+`)
- Defaults to UUID if not provided
- Unique per model type

```json
{
  "name": "My Article",
  "external_id": "my-custom-id"
}
```

## Example Workflow

```bash
# 1. Create a tenant
curl -X POST http://localhost:3000/api/v1/tenants \
  -H "Content-Type: application/json" \
  -d '{"name": "My Company", "external_id": "my-company"}'

# 2. Create environments
curl -X POST http://localhost:3000/api/v1/tenants/my-company/environments \
  -H "Content-Type: application/json" \
  -d '{"name": "Development", "external_id": "dev"}'

curl -X POST http://localhost:3000/api/v1/tenants/my-company/environments \
  -H "Content-Type: application/json" \
  -d '{"name": "Production", "external_id": "prod"}'

# 3. Create an entity type
curl -X POST http://localhost:3000/api/v1/tenants/my-company/entity-types \
  -H "Content-Type: application/json" \
  -d '{
    "name": "Blog Post",
    "external_id": "blog-post",
    "schema": {"type": "object", "properties": {"title": {"type": "string"}}}
  }'

# 4. Create an entity (v1)
curl -X POST http://localhost:3000/api/v1/tenants/my-company/entities \
  -H "Content-Type: application/json" \
  -d '{
    "entity_type_id": "<entity-type-uuid>",
    "external_id": "my-first-post",
    "data": {"title": "Hello World"}
  }'

# 5. Update entity (creates v2)
curl -X PUT http://localhost:3000/api/v1/tenants/my-company/entities/<entity-uuid> \
  -H "Content-Type: application/json" \
  -d '{"data": {"title": "Hello World - Updated"}}'

# 6. Promote v2 to production
curl -X POST http://localhost:3000/api/v1/tenants/my-company/entities/<entity-uuid>/promote \
  -H "Content-Type: application/json" \
  -d '{"version": 2, "environment_id": "<prod-env-uuid>"}'

# 7. Query production content
curl "http://localhost:3000/api/v1/tenants/my-company/entities?environment_id=<prod-env-uuid>"
```

## Storage System

PMP-CMS uses a flexible storage abstraction that allows different backends:

### Available Backends

| Type | Description | Use Case |
|------|-------------|----------|
| **memory** | In-memory HashMap storage | Development, testing |
| **filesystem** | JSON files on disk | Persistent dev, simple deployments |
| **postgres** | PostgreSQL database | Production (coming soon) |

### Storage Configuration File

Create a YAML configuration file (see `examples/storage-config.yaml`):

```yaml
default_storage: primary

storages:
  - id: primary
    name: Primary Storage
    storage_type: memory

  - id: filesystem
    name: Filesystem Storage
    storage_type: filesystem
    connection: ./data/storage
    options:
      pretty_print: true
```

Then run with:
```bash
cargo run -- --storage-config storage.yaml serve
# Or set environment variable
STORAGE_CONFIG=storage.yaml cargo run
```

### Storage API

| Method | Path | Description |
|--------|------|-------------|
| GET | `/api/v1/storages` | List all storage backends |
| GET | `/api/v1/storages/health` | Check health of all storages |
| GET | `/api/v1/storages/:id` | Get specific storage info |

## Caching System

PMP-CMS includes an optional caching layer to improve read performance.

### Available Cache Backends

| Type | Description | Use Case |
|------|-------------|----------|
| **memory** | In-memory HashMap with TTL | Development, single-instance deployments |
| **filesystem** | JSON files on disk with TTL | Persistent cache, simple deployments |
| **redis** | Redis-based distributed cache | Production, multi-instance deployments |

### Cache Configuration

Add cache configuration to your storage config file:

```yaml
caches:
  - id: primary
    name: Primary Cache
    cache_type: memory
    default_ttl_secs: 300
    max_entries: 10000

  - id: file-cache
    name: Filesystem Cache
    cache_type: filesystem
    connection: ./data/cache
    default_ttl_secs: 3600

  - id: redis-cache
    name: Redis Cache
    cache_type: redis
    connection: redis://localhost:6379
    default_ttl_secs: 300
```

### Redis Support

Redis cache requires the `redis` feature:

```bash
cargo build --features redis
cargo run --features redis
```

### Cache API

| Method | Path | Description |
|--------|------|-------------|
| GET | `/api/v1/caches` | List all cache backends |
| GET | `/api/v1/caches/health` | Check health of all caches |
| GET | `/api/v1/caches/stats` | Get statistics for all caches |
| GET | `/api/v1/caches/:id` | Get specific cache info |
| GET | `/api/v1/caches/:id/stats` | Get statistics for specific cache |
| POST | `/api/v1/caches/clear` | Clear caches (supports cache_id and pattern) |

### Cache Statistics

The cache stats endpoint returns:
- `hits`: Number of cache hits
- `misses`: Number of cache misses
- `hit_rate`: Calculated hit rate (0.0 - 1.0)
- `entries`: Number of cached entries
- `size_bytes`: Approximate size in bytes (if available)

### Programmatic Configuration

```rust
use pmp_cms::storage::{StorageConfig, StorageFactory, StorageRegistry};

// Create configurations
let mem_config = StorageConfig::new_memory("default");
let fs_config = StorageConfig::new_filesystem("persistent", "./data")
    .with_name("Local Storage")
    .with_option("pretty_print", true);

// Create storage instances via factory
let storage = StorageFactory::create(&fs_config).await?;

// Register in registry
let mut registry = StorageRegistry::new();
registry.register(storage);
```

### Filesystem Storage Structure

The filesystem storage organizes data as:
```
{base_path}/
├── tenants/
│   ├── {uuid}.json
│   └── ...
├── users/
│   ├── {uuid}.json
│   └── ...
└── entities/
    ├── {uuid}.json
    └── ...
```

## Admin UI

The Admin UI is a single-page application accessible at the root URL (`/`).

### Features

- **Tenant Selector**: Switch between tenants to manage their resources
- **Categories**: Create, edit, delete categories with versioning
- **Entity Types**: Define entity schemas with JSON Schema support
- **Entities**: Create and manage content instances
- **Tags**: Organize content with tags

### Usage

1. Start the server: `cargo run`
2. Open `http://localhost:3000` in your browser
3. Select a tenant from the dropdown (create one via API first if needed)
4. Navigate to Categories, Entity Types, Entities, or Tags
5. Use the "Create New" button to add items
6. Click Edit/Delete in the table to modify items

## Docker Compose

The project includes Docker Compose configuration for PostgreSQL.

### Profiles

| Profile | Services | Description |
|---------|----------|-------------|
| `default` | postgres | Development PostgreSQL on port 5432 |
| `postgres` | postgres | Same as default |
| `test` | postgres, postgres-test | Both dev (5432) and test (5433) databases |

### Scripts

```bash
# Start environment (default profile)
bin/up.sh                  # Linux/Mac
bin\up.bat                 # Windows

# Start with specific profile
bin/up.sh test             # Linux/Mac
bin\up.bat test            # Windows

# Stop and remove containers
bin/down.sh                # Linux/Mac
bin\down.bat               # Windows

# Run Rust integration tests
bin/test.sh                # Linux/Mac
bin\test.bat               # Windows

# Run hurl API integration tests
bin/integration-test.sh              # Run all tests
bin/integration-test.sh 01_health.hurl  # Run specific test
bin\integration-test.bat             # Windows
```

### Connection Strings

| Database | URL |
|----------|-----|
| Development | `postgres://pmp:pmp_secret@localhost:5432/pmp_cms` |
| Test | `postgres://pmp_test:pmp_test_secret@localhost:5433/pmp_cms_test` |

## Integration Testing

The project includes comprehensive API integration tests using [hurl](https://hurl.dev/).

### Test Files

| File | Description |
|------|-------------|
| `01_health.hurl` | Health check and system endpoints |
| `02_tenants.hurl` | Tenant CRUD operations |
| `03_auth.hurl` | Authentication (login, logout, JWT) |
| `04_users_roles_groups.hurl` | Users, roles, groups, and RBAC |
| `05_environments.hurl` | Environment management |
| `06_tags.hurl` | Tags and autocomplete |
| `07_categories.hurl` | Categories with versioning |
| `08_entity_types.hurl` | Entity types with schemas |
| `09_entities.hurl` | Entities with versioning and scheduling |
| `10_workflows.hurl` | Workflow definitions and transitions |
| `11_attachments.hurl` | Attachment types and files |
| `12_translations.hurl` | Entity and category translations |

### Running Tests

```bash
# Run all integration tests
bin/integration-test.sh           # Linux/Mac
bin\integration-test.bat          # Windows

# Run specific test file
bin/integration-test.sh 01_health.hurl

# Manual: Start the environment
docker compose --profile integration up -d --build

# Manual: Run hurl tests
docker compose --profile integration run --rm hurl \
  --test --glob "**/*.hurl" --variable "base_url=http://app:3000"

# Clean up
docker compose --profile integration down
```

## Project Structure

```
pmp-cms/
├── src/
│   ├── api/          # HTTP handlers, routes, middleware, DTOs
│   ├── domain/       # Business logic and models
│   ├── import/       # YAML import functionality
│   └── storage/      # Storage trait, config, factory, implementations
├── static/           # Admin UI (jQuery + Tailwind CSS)
│   ├── index.html    # SPA entry point
│   └── js/           # JavaScript modules
├── bin/              # Shell scripts for Docker and testing
│   ├── up.sh/.bat    # Start Docker environment
│   ├── down.sh/.bat  # Stop Docker environment
│   └── test.sh/.bat  # Run integration tests
├── resources/
│   └── examples/     # Example YAML files for --import flag
├── migrations/       # PostgreSQL migrations
├── examples/         # Sample YAML import files
├── tests/            # Integration tests
├── docker-compose.yml
└── doc/              # Documentation
```

## Documentation

- [Roadmap](doc/ROADMAP.md) - Development plan and milestones

## License

MIT License - see [LICENSE](LICENSE)
