# Backup V2 Tests
# Tests backup export with namespace filtering and V2 format options

# Setup: Create tenant for backup tests
POST {{base_url}}/api/v1/tenants
Content-Type: application/json
{
    "name": "Backup V2 Test Tenant",
    "external_id": "backup-v2-tenant"
}
HTTP 201


# Setup: Create environment
POST {{base_url}}/api/v1/tenants/backup-v2-tenant/environments
Content-Type: application/json
{
    "name": "Production",
    "external_id": "prod"
}
HTTP 201
[Captures]
prod_env_id: jsonpath "$.id"


# Setup: Create entity type
POST {{base_url}}/api/v1/tenants/backup-v2-tenant/entity-types
Content-Type: application/json
{
    "name": "Page",
    "external_id": "page",
    "schema": {
        "type": "object",
        "properties": {
            "title": { "type": "string" },
            "body": { "type": "string" }
        }
    }
}
HTTP 201
[Captures]
page_type_id: jsonpath "$.id"


# Setup: Create namespaces
POST {{base_url}}/api/v1/tenants/backup-v2-tenant/namespaces
Content-Type: application/json
{
    "name": "Website",
    "external_id": "website"
}
HTTP 201
[Captures]
website_ns_id: jsonpath "$.id"


POST {{base_url}}/api/v1/tenants/backup-v2-tenant/namespaces
Content-Type: application/json
{
    "name": "Mobile App",
    "external_id": "mobile"
}
HTTP 201
[Captures]
mobile_ns_id: jsonpath "$.id"


# Setup: Create entities in different namespaces
POST {{base_url}}/api/v1/tenants/backup-v2-tenant/entities
Content-Type: application/json
{
    "entity_type_id": "{{page_type_id}}",
    "external_id": "website-home",
    "data": {
        "title": "Website Home",
        "body": "Welcome to our website"
    },
    "status": "published",
    "namespace_ids": ["{{website_ns_id}}"]
}
HTTP 201
[Captures]
website_entity_id: jsonpath "$.id"


POST {{base_url}}/api/v1/tenants/backup-v2-tenant/entities
Content-Type: application/json
{
    "entity_type_id": "{{page_type_id}}",
    "external_id": "mobile-home",
    "data": {
        "title": "Mobile Home",
        "body": "Welcome to our app"
    },
    "status": "published",
    "namespace_ids": ["{{mobile_ns_id}}"]
}
HTTP 201
[Captures]
mobile_entity_id: jsonpath "$.id"


POST {{base_url}}/api/v1/tenants/backup-v2-tenant/entities
Content-Type: application/json
{
    "entity_type_id": "{{page_type_id}}",
    "external_id": "shared-about",
    "data": {
        "title": "About Us",
        "body": "Shared content"
    },
    "status": "published",
    "namespace_ids": ["{{website_ns_id}}", "{{mobile_ns_id}}"]
}
HTTP 201
[Captures]
shared_entity_id: jsonpath "$.id"


# ==================== BACKUP EXPORT TESTS ====================

# Test: Export full tenant backup (default V2 format)
POST {{base_url}}/api/v1/tenants/backup-v2-tenant/backup/export
Content-Type: application/json
{
    "format": "json"
}
HTTP 200
[Asserts]
jsonpath "$.manifest.version" == "2.0"
jsonpath "$.manifest.tenant_external_id" == "backup-v2-tenant"
jsonpath "$.data.namespaces" count == 2
jsonpath "$.data.entities" count == 3


# Test: Export with namespace filter - website only
POST {{base_url}}/api/v1/tenants/backup-v2-tenant/backup/export
Content-Type: application/json
{
    "format": "json",
    "namespaces": ["website"]
}
HTTP 200
[Asserts]
jsonpath "$.manifest.version" == "2.0"
jsonpath "$.manifest.namespace_filter" count == 1
jsonpath "$.manifest.namespace_filter[0]" == "website"
jsonpath "$.data.entities" count == 2


# Test: Export with namespace filter - mobile only
POST {{base_url}}/api/v1/tenants/backup-v2-tenant/backup/export
Content-Type: application/json
{
    "format": "json",
    "namespaces": ["mobile"]
}
HTTP 200
[Asserts]
jsonpath "$.manifest.namespace_filter[0]" == "mobile"
jsonpath "$.data.entities" count == 2


# Test: Export with legacy V1 format
POST {{base_url}}/api/v1/tenants/backup-v2-tenant/backup/export
Content-Type: application/json
{
    "format": "json",
    "legacy_format": true
}
HTTP 200
[Asserts]
jsonpath "$.manifest.version" == "1.0"
jsonpath "$.data.entities" count == 3


# Test: Export with multiple namespace filter
POST {{base_url}}/api/v1/tenants/backup-v2-tenant/backup/export
Content-Type: application/json
{
    "format": "json",
    "namespaces": ["website", "mobile"]
}
HTTP 200
[Asserts]
jsonpath "$.manifest.namespace_filter" count == 2
jsonpath "$.data.entities" count == 3


# ==================== BACKUP VALIDATION ====================

# Test: Validate backup structure
POST {{base_url}}/api/v1/tenants/backup-v2-tenant/backup/export
Content-Type: application/json
{
    "format": "json"
}
HTTP 200
[Asserts]
jsonpath "$.manifest" exists
jsonpath "$.manifest.created_at" exists
jsonpath "$.manifest.checksum" exists
jsonpath "$.manifest.collections" exists
jsonpath "$.data" exists
jsonpath "$.data.tenant" exists
jsonpath "$.data.environments" exists
jsonpath "$.data.namespaces" exists


# ==================== CLEANUP ====================

DELETE {{base_url}}/api/v1/tenants/backup-v2-tenant/entities/{{website_entity_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/backup-v2-tenant/entities/{{mobile_entity_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/backup-v2-tenant/entities/{{shared_entity_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/backup-v2-tenant/namespaces/{{website_ns_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/backup-v2-tenant/namespaces/{{mobile_ns_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/backup-v2-tenant/entity-types/{{page_type_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/backup-v2-tenant/environments/{{prod_env_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/backup-v2-tenant
HTTP 204
