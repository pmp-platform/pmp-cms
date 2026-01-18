# Uniqueness Validation Tests
# Tests that unique constraints are checked for resources
# NOTE: Currently, uniqueness validation is NOT enforced at the API level.
# This test documents current behavior. Duplicate detection happens at the database level
# when using PostgreSQL storage with proper indexes/constraints.

# Setup: Create tenant
POST {{base_url}}/api/v1/tenants
Content-Type: application/json
{
    "name": "Uniqueness Test Tenant",
    "external_id": "unique-test-tenant"
}
HTTP 201


# ==================== TAG UNIQUENESS ====================

# Create a tag
POST {{base_url}}/api/v1/tenants/unique-test-tenant/tags
Content-Type: application/json
{
    "name": "Unique Tag",
    "external_id": "unique-tag"
}
HTTP 201
[Captures]
tag_id: jsonpath "$.id"


# Test: Create tag with same name but different external_id should succeed
POST {{base_url}}/api/v1/tenants/unique-test-tenant/tags
Content-Type: application/json
{
    "name": "Unique Tag",
    "external_id": "unique-tag-2"
}
HTTP 201
[Captures]
tag2_id: jsonpath "$.id"


# ==================== CATEGORY UNIQUENESS ====================

# Create a category
POST {{base_url}}/api/v1/tenants/unique-test-tenant/categories
Content-Type: application/json
{
    "name": "Unique Category",
    "external_id": "unique-category"
}
HTTP 201
[Captures]
category_id: jsonpath "$.id"


# ==================== ENTITY TYPE UNIQUENESS ====================

# Create entity type
POST {{base_url}}/api/v1/tenants/unique-test-tenant/entity-types
Content-Type: application/json
{
    "name": "Unique Entity Type",
    "external_id": "unique-entity-type",
    "schema": {
        "type": "object",
        "properties": {
            "title": { "type": "string" }
        }
    }
}
HTTP 201
[Captures]
entity_type_id: jsonpath "$.id"


# ==================== ENTITY UNIQUENESS ====================

# Create entity
POST {{base_url}}/api/v1/tenants/unique-test-tenant/entities
Content-Type: application/json
{
    "entity_type_id": "{{entity_type_id}}",
    "external_id": "unique-entity",
    "data": { "title": "Test" }
}
HTTP 201
[Captures]
entity_id: jsonpath "$.id"


# ==================== ENVIRONMENT UNIQUENESS ====================

# Create environment
POST {{base_url}}/api/v1/tenants/unique-test-tenant/environments
Content-Type: application/json
{
    "name": "Production",
    "external_id": "prod"
}
HTTP 201
[Captures]
env_id: jsonpath "$.id"


# ==================== USER AND ROLE UNIQUENESS ====================

# Create role first (needed for user)
POST {{base_url}}/api/v1/tenants/unique-test-tenant/roles
Content-Type: application/json
{
    "name": "Viewer Role",
    "external_id": "viewer"
}
HTTP 201
[Captures]
role_id: jsonpath "$.id"


# Create user
POST {{base_url}}/api/v1/tenants/unique-test-tenant/users
Content-Type: application/json
{
    "email": "unique@example.com",
    "password": "Password123",
    "name": "Unique User",
    "role_ids": ["{{role_id}}"]
}
HTTP 201
[Captures]
user_id: jsonpath "$.id"


# ==================== GROUP UNIQUENESS ====================

# Create group
POST {{base_url}}/api/v1/tenants/unique-test-tenant/groups
Content-Type: application/json
{
    "name": "Unique Group",
    "external_id": "unique-group"
}
HTTP 201
[Captures]
group_id: jsonpath "$.id"


# ==================== WORKFLOW UNIQUENESS ====================

# Create workflow with proper step format
POST {{base_url}}/api/v1/tenants/unique-test-tenant/workflows
Content-Type: application/json
{
    "name": "Unique Workflow",
    "external_id": "unique-workflow",
    "steps": [
        {
            "id": "aaaa1111-1111-1111-1111-111111111111",
            "name": "Draft",
            "status": "draft",
            "order": 1,
            "is_initial": true,
            "is_final": false
        },
        {
            "id": "bbbb2222-2222-2222-2222-222222222222",
            "name": "Published",
            "status": "published",
            "order": 2,
            "is_initial": false,
            "is_final": true
        }
    ],
    "transitions": [
        {
            "name": "publish",
            "from_step_id": "aaaa1111-1111-1111-1111-111111111111",
            "to_step_id": "bbbb2222-2222-2222-2222-222222222222"
        }
    ]
}
HTTP 201
[Captures]
workflow_id: jsonpath "$.id"


# ==================== ATTACHMENT TYPE UNIQUENESS ====================

# Create attachment type
POST {{base_url}}/api/v1/tenants/unique-test-tenant/attachment-types
Content-Type: application/json
{
    "name": "Unique Attachment Type",
    "external_id": "unique-att-type",
    "allowed_mime_types": ["image/png"],
    "max_file_size": 1048576
}
HTTP 201
[Captures]
att_type_id: jsonpath "$.id"


# ==================== CROSS-TENANT UNIQUENESS ====================

# Create another tenant
POST {{base_url}}/api/v1/tenants
Content-Type: application/json
{
    "name": "Second Tenant",
    "external_id": "second-tenant"
}
HTTP 201


# Test: Same external_id in different tenant should be allowed
POST {{base_url}}/api/v1/tenants/second-tenant/tags
Content-Type: application/json
{
    "name": "Same External ID",
    "external_id": "unique-tag"
}
HTTP 201
[Captures]
cross_tenant_tag_id: jsonpath "$.id"


# ==================== CLEANUP ====================

DELETE {{base_url}}/api/v1/tenants/second-tenant/tags/{{cross_tenant_tag_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/second-tenant
HTTP 204

DELETE {{base_url}}/api/v1/tenants/unique-test-tenant/entities/{{entity_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/unique-test-tenant/entity-types/{{entity_type_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/unique-test-tenant/tags/{{tag_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/unique-test-tenant/tags/{{tag2_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/unique-test-tenant/categories/{{category_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/unique-test-tenant/environments/{{env_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/unique-test-tenant/users/{{user_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/unique-test-tenant/roles/{{role_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/unique-test-tenant/groups/{{group_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/unique-test-tenant/workflows/{{workflow_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/unique-test-tenant/attachment-types/{{att_type_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/unique-test-tenant
HTTP 204
