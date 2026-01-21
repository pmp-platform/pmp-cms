# Edge Cases Tests
# Tests pagination, 404 responses, validation errors, and other edge cases

# Setup: Create tenant
POST {{base_url}}/api/v1/tenants
Content-Type: application/json
{
    "name": "Edge Cases Test Tenant",
    "external_id": "edge-test-tenant"
}
HTTP 201


# Setup: Create entity type for testing
POST {{base_url}}/api/v1/tenants/edge-test-tenant/entity-types
Content-Type: application/json
{
    "name": "Test Article",
    "external_id": "test-article",
    "schema": {
        "type": "object",
        "properties": {
            "title": {
                "type": "string",
                "minLength": 3,
                "maxLength": 100
            },
            "content": { "type": "string" },
            "count": { "type": "integer" },
            "status": {
                "type": "string",
                "enum": ["active", "inactive", "pending"]
            },
            "code": {
                "type": "string",
                "pattern": "^[A-Z]{3}-[0-9]{4}$"
            }
        },
        "required": ["title"]
    }
}
HTTP 201
[Captures]
entity_type_id: jsonpath "$.id"


# Setup: Create multiple entities for pagination tests
POST {{base_url}}/api/v1/tenants/edge-test-tenant/entities
Content-Type: application/json
{
    "entity_type_id": "{{entity_type_id}}",
    "external_id": "article-1",
    "data": { "title": "Article One" }
}
HTTP 201
[Captures]
entity1_id: jsonpath "$.id"

POST {{base_url}}/api/v1/tenants/edge-test-tenant/entities
Content-Type: application/json
{
    "entity_type_id": "{{entity_type_id}}",
    "external_id": "article-2",
    "data": { "title": "Article Two" }
}
HTTP 201
[Captures]
entity2_id: jsonpath "$.id"

POST {{base_url}}/api/v1/tenants/edge-test-tenant/entities
Content-Type: application/json
{
    "entity_type_id": "{{entity_type_id}}",
    "external_id": "article-3",
    "data": { "title": "Article Three" }
}
HTTP 201
[Captures]
entity3_id: jsonpath "$.id"

POST {{base_url}}/api/v1/tenants/edge-test-tenant/entities
Content-Type: application/json
{
    "entity_type_id": "{{entity_type_id}}",
    "external_id": "article-4",
    "data": { "title": "Article Four" }
}
HTTP 201

POST {{base_url}}/api/v1/tenants/edge-test-tenant/entities
Content-Type: application/json
{
    "entity_type_id": "{{entity_type_id}}",
    "external_id": "article-5",
    "data": { "title": "Article Five" }
}
HTTP 201


# ==================== PAGINATION TESTS ====================

# Test: List entities with limit
GET {{base_url}}/api/v1/tenants/edge-test-tenant/entities?limit=2
HTTP 200
[Asserts]
jsonpath "$.data" count == 2


# Test: List entities with limit=1
GET {{base_url}}/api/v1/tenants/edge-test-tenant/entities?limit=1
HTTP 200
[Asserts]
jsonpath "$.data" count == 1


# Test: List entities with offset
GET {{base_url}}/api/v1/tenants/edge-test-tenant/entities?limit=2&offset=2
HTTP 200
[Asserts]
jsonpath "$.data" count == 2


# Test: List entities with offset beyond data (empty result)
GET {{base_url}}/api/v1/tenants/edge-test-tenant/entities?limit=10&offset=100
HTTP 200
[Asserts]
jsonpath "$.data" count == 0


# Test: List entities with default limit (first page)
# Note: limit=0 is treated as default (20 items)
GET {{base_url}}/api/v1/tenants/edge-test-tenant/entities?page=1
HTTP 200


# Test: List with very large limit (should not crash)
GET {{base_url}}/api/v1/tenants/edge-test-tenant/entities?limit=10000
HTTP 200
[Asserts]
jsonpath "$.data" count >= 5


# ==================== INVALID UUID FORMAT TESTS ====================
# Note: Invalid UUID format is a parsing error (400 Bad Request), not a validation error (422)

# Test: Get entity with invalid UUID format
GET {{base_url}}/api/v1/tenants/edge-test-tenant/entities/not-a-valid-uuid
HTTP 400

# Test: Get entity type with invalid UUID format
GET {{base_url}}/api/v1/tenants/edge-test-tenant/entity-types/invalid-uuid-format
HTTP 400

# Test: Update entity with invalid UUID format
PUT {{base_url}}/api/v1/tenants/edge-test-tenant/entities/malformed-uuid
Content-Type: application/json
{
    "data": { "title": "Test" }
}
HTTP 400

# Test: Delete entity with invalid UUID format
DELETE {{base_url}}/api/v1/tenants/edge-test-tenant/entities/xyz123
HTTP 400

# Test: Get user with invalid UUID format
GET {{base_url}}/api/v1/tenants/edge-test-tenant/users/not-uuid
HTTP 400

# Test: Get category with invalid UUID format
GET {{base_url}}/api/v1/tenants/edge-test-tenant/categories/bad-uuid
HTTP 400


# ==================== 404 NOT FOUND TESTS ====================

# Test: Get non-existent entity
GET {{base_url}}/api/v1/tenants/edge-test-tenant/entities/99999999-9999-9999-9999-999999999999
HTTP 404

# Test: Get non-existent entity type
GET {{base_url}}/api/v1/tenants/edge-test-tenant/entity-types/99999999-9999-9999-9999-999999999999
HTTP 404

# Test: Get non-existent category
GET {{base_url}}/api/v1/tenants/edge-test-tenant/categories/99999999-9999-9999-9999-999999999999
HTTP 404

# Test: Get non-existent tag
GET {{base_url}}/api/v1/tenants/edge-test-tenant/tags/99999999-9999-9999-9999-999999999999
HTTP 404

# Test: Get non-existent user
GET {{base_url}}/api/v1/tenants/edge-test-tenant/users/99999999-9999-9999-9999-999999999999
HTTP 404

# Test: Get non-existent role
GET {{base_url}}/api/v1/tenants/edge-test-tenant/roles/99999999-9999-9999-9999-999999999999
HTTP 404

# Test: Get non-existent group
GET {{base_url}}/api/v1/tenants/edge-test-tenant/groups/99999999-9999-9999-9999-999999999999
HTTP 404

# Test: Get non-existent environment
GET {{base_url}}/api/v1/tenants/edge-test-tenant/environments/99999999-9999-9999-9999-999999999999
HTTP 404

# Test: Get non-existent workflow
GET {{base_url}}/api/v1/tenants/edge-test-tenant/workflows/99999999-9999-9999-9999-999999999999
HTTP 404

# Test: Get non-existent attachment type
GET {{base_url}}/api/v1/tenants/edge-test-tenant/attachment-types/99999999-9999-9999-9999-999999999999
HTTP 404

# Test: Get non-existent attachment
GET {{base_url}}/api/v1/tenants/edge-test-tenant/attachments/99999999-9999-9999-9999-999999999999
HTTP 404

# Test: Update non-existent entity
PUT {{base_url}}/api/v1/tenants/edge-test-tenant/entities/99999999-9999-9999-9999-999999999999
Content-Type: application/json
{
    "data": { "title": "Updated" }
}
HTTP 404

# Test: Delete non-existent entity
DELETE {{base_url}}/api/v1/tenants/edge-test-tenant/entities/99999999-9999-9999-9999-999999999999
HTTP 404

# Test: Get non-existent tenant
GET {{base_url}}/api/v1/tenants/non-existent-tenant-xyz
HTTP 404

# Test: Get entity version that doesn't exist
GET {{base_url}}/api/v1/tenants/edge-test-tenant/entities/{{entity1_id}}/versions/999
HTTP 404

# Test: Get entity translations for invalid locale (returns validation error)
GET {{base_url}}/api/v1/tenants/edge-test-tenant/entities/{{entity1_id}}/translations/zz
HTTP 422


# ==================== SCHEMA VALIDATION TESTS ====================

# Test: Entity with title too short (minLength violation)
POST {{base_url}}/api/v1/tenants/edge-test-tenant/entities
Content-Type: application/json
{
    "entity_type_id": "{{entity_type_id}}",
    "external_id": "short-title",
    "data": { "title": "AB" }
}
HTTP 422


# Test: Entity with title too long (maxLength violation)
POST {{base_url}}/api/v1/tenants/edge-test-tenant/entities
Content-Type: application/json
{
    "entity_type_id": "{{entity_type_id}}",
    "external_id": "long-title",
    "data": { "title": "This title is way too long and exceeds the maximum length of one hundred characters that we have defined in our JSON schema for validation purposes" }
}
HTTP 422


# Test: Entity with invalid enum value
POST {{base_url}}/api/v1/tenants/edge-test-tenant/entities
Content-Type: application/json
{
    "entity_type_id": "{{entity_type_id}}",
    "external_id": "invalid-enum",
    "data": {
        "title": "Valid Title",
        "status": "invalid_status"
    }
}
HTTP 422


# Test: Entity with pattern violation
POST {{base_url}}/api/v1/tenants/edge-test-tenant/entities
Content-Type: application/json
{
    "entity_type_id": "{{entity_type_id}}",
    "external_id": "invalid-pattern",
    "data": {
        "title": "Valid Title",
        "code": "invalid-code"
    }
}
HTTP 422


# Test: Entity with valid pattern
POST {{base_url}}/api/v1/tenants/edge-test-tenant/entities
Content-Type: application/json
{
    "entity_type_id": "{{entity_type_id}}",
    "external_id": "valid-pattern",
    "data": {
        "title": "Valid Title",
        "code": "ABC-1234"
    }
}
HTTP 201
[Captures]
pattern_entity_id: jsonpath "$.id"


# Test: Entity with type mismatch (string instead of integer)
POST {{base_url}}/api/v1/tenants/edge-test-tenant/entities
Content-Type: application/json
{
    "entity_type_id": "{{entity_type_id}}",
    "external_id": "type-mismatch",
    "data": {
        "title": "Valid Title",
        "count": "not-a-number"
    }
}
HTTP 422


# Test: Entity with valid integer
POST {{base_url}}/api/v1/tenants/edge-test-tenant/entities
Content-Type: application/json
{
    "entity_type_id": "{{entity_type_id}}",
    "external_id": "valid-integer",
    "data": {
        "title": "Valid Title",
        "count": 42
    }
}
HTTP 201
[Captures]
integer_entity_id: jsonpath "$.id"


# ==================== INVALID REFERENCE TESTS ====================

# Setup: Create a tag for reference tests
POST {{base_url}}/api/v1/tenants/edge-test-tenant/tags
Content-Type: application/json
{
    "name": "Valid Tag",
    "external_id": "valid-tag"
}
HTTP 201
[Captures]
valid_tag_id: jsonpath "$.id"


# Setup: Create a category for reference tests
POST {{base_url}}/api/v1/tenants/edge-test-tenant/categories
Content-Type: application/json
{
    "name": "Valid Category",
    "external_id": "valid-category"
}
HTTP 201
[Captures]
valid_category_id: jsonpath "$.id"


# Test: Entity with non-existent tag_ids
# Note: Currently tag_ids are not validated to exist - this documents current behavior
POST {{base_url}}/api/v1/tenants/edge-test-tenant/entities
Content-Type: application/json
{
    "entity_type_id": "{{entity_type_id}}",
    "external_id": "invalid-tags",
    "data": { "title": "Valid Title" },
    "tag_ids": ["99999999-9999-9999-9999-999999999999"]
}
HTTP 201
[Captures]
invalid_tags_entity_id: jsonpath "$.id"


# Test: Entity with mix of valid and invalid tag_ids
# Note: Currently tag_ids are not validated to exist - this documents current behavior
POST {{base_url}}/api/v1/tenants/edge-test-tenant/entities
Content-Type: application/json
{
    "entity_type_id": "{{entity_type_id}}",
    "external_id": "mixed-tags",
    "data": { "title": "Valid Title" },
    "tag_ids": ["{{valid_tag_id}}", "99999999-9999-9999-9999-999999999999"]
}
HTTP 201
[Captures]
mixed_tags_entity_id: jsonpath "$.id"


# Test: Entity with non-existent category_ids
# Note: Currently category_ids are not validated to exist - this documents current behavior
POST {{base_url}}/api/v1/tenants/edge-test-tenant/entities
Content-Type: application/json
{
    "entity_type_id": "{{entity_type_id}}",
    "external_id": "invalid-categories",
    "data": { "title": "Valid Title" },
    "category_ids": ["99999999-9999-9999-9999-999999999999"]
}
HTTP 201
[Captures]
invalid_cats_entity_id: jsonpath "$.id"


# Test: Entity with valid references
POST {{base_url}}/api/v1/tenants/edge-test-tenant/entities
Content-Type: application/json
{
    "entity_type_id": "{{entity_type_id}}",
    "external_id": "valid-refs",
    "data": { "title": "Valid Title" },
    "tag_ids": ["{{valid_tag_id}}"],
    "category_ids": ["{{valid_category_id}}"]
}
HTTP 201
[Captures]
valid_refs_entity_id: jsonpath "$.id"


# Setup: Create environment for promotion tests
POST {{base_url}}/api/v1/tenants/edge-test-tenant/environments
Content-Type: application/json
{
    "name": "Production",
    "external_id": "prod"
}
HTTP 201
[Captures]
prod_env_id: jsonpath "$.id"


# Test: Promote to non-existent environment
POST {{base_url}}/api/v1/tenants/edge-test-tenant/entities/{{entity1_id}}/promote
Content-Type: application/json
{
    "version": 1,
    "environment_id": "99999999-9999-9999-9999-999999999999"
}
HTTP 404


# Test: Promote with valid environment
POST {{base_url}}/api/v1/tenants/edge-test-tenant/entities/{{entity1_id}}/promote
Content-Type: application/json
{
    "version": 1,
    "environment_id": "{{prod_env_id}}"
}
HTTP 200


# ==================== CLEANUP ====================

DELETE {{base_url}}/api/v1/tenants/edge-test-tenant/entities/{{entity1_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/edge-test-tenant/entities/{{entity2_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/edge-test-tenant/entities/{{entity3_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/edge-test-tenant/entities/{{pattern_entity_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/edge-test-tenant/entities/{{integer_entity_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/edge-test-tenant/entities/{{invalid_tags_entity_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/edge-test-tenant/entities/{{mixed_tags_entity_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/edge-test-tenant/entities/{{invalid_cats_entity_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/edge-test-tenant/entities/{{valid_refs_entity_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/edge-test-tenant/tags/{{valid_tag_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/edge-test-tenant/categories/{{valid_category_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/edge-test-tenant/environments/{{prod_env_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/edge-test-tenant/entity-types/{{entity_type_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/edge-test-tenant
HTTP 204
