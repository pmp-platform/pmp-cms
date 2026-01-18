# Entities Tests
# Tests CRUD operations for entities including versioning, filtering, and scheduling

# Setup: Create tenant
POST {{base_url}}/api/v1/tenants
Content-Type: application/json
{
    "name": "Entities Test Tenant",
    "external_id": "ent-test-tenant"
}
HTTP 201


# Setup: Create environment
POST {{base_url}}/api/v1/tenants/ent-test-tenant/environments
Content-Type: application/json
{
    "name": "Development",
    "external_id": "dev"
}
HTTP 201
[Captures]
dev_env_id: jsonpath "$.id"


# Setup: Create entity type
POST {{base_url}}/api/v1/tenants/ent-test-tenant/entity-types
Content-Type: application/json
{
    "name": "Article",
    "external_id": "article",
    "schema": {
        "type": "object",
        "properties": {
            "title": { "type": "string" },
            "content": { "type": "string" },
            "author": { "type": "string" }
        },
        "required": ["title", "content"]
    }
}
HTTP 201
[Captures]
article_type_id: jsonpath "$.id"


# Setup: Create tags
POST {{base_url}}/api/v1/tenants/ent-test-tenant/tags
Content-Type: application/json
{
    "name": "Featured",
    "external_id": "featured"
}
HTTP 201
[Captures]
featured_tag_id: jsonpath "$.id"


POST {{base_url}}/api/v1/tenants/ent-test-tenant/tags
Content-Type: application/json
{
    "name": "News",
    "external_id": "news"
}
HTTP 201
[Captures]
news_tag_id: jsonpath "$.id"


# Setup: Create category
POST {{base_url}}/api/v1/tenants/ent-test-tenant/categories
Content-Type: application/json
{
    "name": "Technology",
    "external_id": "tech"
}
HTTP 201
[Captures]
tech_cat_id: jsonpath "$.id"


# ==================== BASIC CRUD ====================

# Test: Create an entity
POST {{base_url}}/api/v1/tenants/ent-test-tenant/entities
Content-Type: application/json
{
    "entity_type_id": "{{article_type_id}}",
    "external_id": "hello-world",
    "data": {
        "title": "Hello World",
        "content": "Welcome to our blog!",
        "author": "John Doe"
    },
    "status": "draft"
}
HTTP 201
[Captures]
entity1_id: jsonpath "$.id"
[Asserts]
jsonpath "$.external_id" == "hello-world"
jsonpath "$.version" == 1
jsonpath "$.status" == "draft"
jsonpath "$.data.title" == "Hello World"


# Test: Create entity with tags and categories
POST {{base_url}}/api/v1/tenants/ent-test-tenant/entities
Content-Type: application/json
{
    "entity_type_id": "{{article_type_id}}",
    "external_id": "second-post",
    "data": {
        "title": "Second Post",
        "content": "This is the second post.",
        "author": "Jane Doe"
    },
    "status": "published",
    "tag_ids": ["{{featured_tag_id}}", "{{news_tag_id}}"],
    "category_ids": ["{{tech_cat_id}}"]
}
HTTP 201
[Captures]
entity2_id: jsonpath "$.id"
[Asserts]
jsonpath "$.status" == "published"
jsonpath "$.tag_ids" count == 2
jsonpath "$.category_ids" count == 1


# Test: Create third entity for filtering tests
POST {{base_url}}/api/v1/tenants/ent-test-tenant/entities
Content-Type: application/json
{
    "entity_type_id": "{{article_type_id}}",
    "external_id": "third-post",
    "data": {
        "title": "Third Post",
        "content": "This is the third post.",
        "author": "Bob Smith"
    },
    "status": "archived"
}
HTTP 201
[Captures]
entity3_id: jsonpath "$.id"


# ==================== LIST AND FILTERING ====================

# Test: List all entities (at least the 3 we just created)
GET {{base_url}}/api/v1/tenants/ent-test-tenant/entities
HTTP 200
[Asserts]
jsonpath "$.data" count >= 3


# Test: Filter by status (at least our published entity)
GET {{base_url}}/api/v1/tenants/ent-test-tenant/entities?status=published
HTTP 200
[Asserts]
jsonpath "$.data" count >= 1
jsonpath "$.data[?(@.external_id=='second-post')].status" nth 0 == "published"


# Test: Filter by external_ids
GET {{base_url}}/api/v1/tenants/ent-test-tenant/entities?external_ids=hello-world,second-post
HTTP 200
[Asserts]
jsonpath "$.data" count >= 2


# Test: Search entities by title
GET {{base_url}}/api/v1/tenants/ent-test-tenant/entities?q=Second
HTTP 200
[Asserts]
jsonpath "$.data" count >= 1


# Test: Search entities by content
GET {{base_url}}/api/v1/tenants/ent-test-tenant/entities?q=third%20post
HTTP 200
[Asserts]
jsonpath "$.data" count >= 1


# Test: Search entities by author
GET {{base_url}}/api/v1/tenants/ent-test-tenant/entities?q=Jane
HTTP 200
[Asserts]
jsonpath "$.data" count >= 1


# Test: Filter by category_external_ids (single category)
GET {{base_url}}/api/v1/tenants/ent-test-tenant/entities?category_external_ids=tech
HTTP 200
[Asserts]
jsonpath "$.data" count >= 1


# Test: Filter by non-existent category_external_ids (returns empty)
GET {{base_url}}/api/v1/tenants/ent-test-tenant/entities?category_external_ids=non-existent-category
HTTP 200
[Asserts]
jsonpath "$.data" count == 0


# Test: Combined filter - category_external_ids and status
GET {{base_url}}/api/v1/tenants/ent-test-tenant/entities?category_external_ids=tech&status=published
HTTP 200
[Asserts]
jsonpath "$.data" count >= 1


# ==================== GET AND UPDATE ====================

# Test: Get entity by ID
GET {{base_url}}/api/v1/tenants/ent-test-tenant/entities/{{entity1_id}}
HTTP 200
[Asserts]
jsonpath "$.external_id" == "hello-world"
jsonpath "$.data.title" == "Hello World"


# Test: Update entity (creates v2)
PUT {{base_url}}/api/v1/tenants/ent-test-tenant/entities/{{entity1_id}}
Content-Type: application/json
{
    "data": {
        "title": "Hello World - Updated",
        "content": "Welcome to our updated blog!",
        "author": "John Doe"
    },
    "status": "published"
}
HTTP 200
[Asserts]
jsonpath "$.version" == 2
jsonpath "$.data.title" == "Hello World - Updated"
jsonpath "$.status" == "published"


# ==================== VERSIONING ====================

# Test: List entity versions
GET {{base_url}}/api/v1/tenants/ent-test-tenant/entities/{{entity1_id}}/versions
HTTP 200
[Asserts]
jsonpath "$" count == 2


# Test: Get specific version
GET {{base_url}}/api/v1/tenants/ent-test-tenant/entities/{{entity1_id}}/versions/1
HTTP 200
[Asserts]
jsonpath "$.version" == 1
jsonpath "$.data.title" == "Hello World"


# ==================== ENVIRONMENT PROMOTION ====================

# Test: Promote to environment
POST {{base_url}}/api/v1/tenants/ent-test-tenant/entities/{{entity1_id}}/promote
Content-Type: application/json
{
    "version": 2,
    "environment_id": "{{dev_env_id}}"
}
HTTP 200


# Test: Get entity filtered by environment
GET {{base_url}}/api/v1/tenants/ent-test-tenant/entities/{{entity1_id}}?environment_id={{dev_env_id}}
HTTP 200
[Asserts]
jsonpath "$.version" == 2


# Test: Demote from environment
POST {{base_url}}/api/v1/tenants/ent-test-tenant/entities/{{entity1_id}}/demote
Content-Type: application/json
{
    "version": 2,
    "environment_id": "{{dev_env_id}}"
}
HTTP 200


# ==================== SCHEDULING ====================

# Test: Set schedule
PUT {{base_url}}/api/v1/tenants/ent-test-tenant/entities/{{entity1_id}}/schedule
Content-Type: application/json
{
    "publish_at": "2030-01-01T00:00:00Z",
    "unpublish_at": "2030-12-31T23:59:59Z"
}
HTTP 200
[Asserts]
jsonpath "$.publish_at" isString
jsonpath "$.unpublish_at" isString


# Test: List scheduled entities
GET {{base_url}}/api/v1/tenants/ent-test-tenant/entities/scheduled
HTTP 200
[Asserts]
jsonpath "$.data" count >= 1


# Test: Filter entities by scheduled_status
GET {{base_url}}/api/v1/tenants/ent-test-tenant/entities?scheduled_status=scheduled
HTTP 200
[Asserts]
jsonpath "$.data" count >= 1


# Test: List expiring entities
GET {{base_url}}/api/v1/tenants/ent-test-tenant/entities/expiring?days=365
HTTP 200


# Test: List expiring entities with shorter window
GET {{base_url}}/api/v1/tenants/ent-test-tenant/entities/expiring?days=30
HTTP 200


# Test: Clear schedule
DELETE {{base_url}}/api/v1/tenants/ent-test-tenant/entities/{{entity1_id}}/schedule
HTTP 200


# Test: Set schedule with only publish_at
PUT {{base_url}}/api/v1/tenants/ent-test-tenant/entities/{{entity1_id}}/schedule
Content-Type: application/json
{
    "publish_at": "2030-06-01T00:00:00Z"
}
HTTP 200
[Asserts]
jsonpath "$.publish_at" isString


# Clear schedule for next test
DELETE {{base_url}}/api/v1/tenants/ent-test-tenant/entities/{{entity1_id}}/schedule
HTTP 200


# Test: Set schedule with only unpublish_at
PUT {{base_url}}/api/v1/tenants/ent-test-tenant/entities/{{entity1_id}}/schedule
Content-Type: application/json
{
    "unpublish_at": "2030-12-31T23:59:59Z"
}
HTTP 200
[Asserts]
jsonpath "$.unpublish_at" isString


# Clear schedule
DELETE {{base_url}}/api/v1/tenants/ent-test-tenant/entities/{{entity1_id}}/schedule
HTTP 200


# Test: Invalid schedule (unpublish_at before publish_at) - should fail
PUT {{base_url}}/api/v1/tenants/ent-test-tenant/entities/{{entity1_id}}/schedule
Content-Type: application/json
{
    "publish_at": "2030-12-31T00:00:00Z",
    "unpublish_at": "2030-01-01T00:00:00Z"
}
HTTP 400


# Test: Bulk schedule
POST {{base_url}}/api/v1/tenants/ent-test-tenant/entities/bulk-schedule
Content-Type: application/json
{
    "entity_ids": ["{{entity1_id}}", "{{entity2_id}}"],
    "publish_at": "2030-06-01T00:00:00Z"
}
HTTP 200


# Test: Bulk clear schedule
POST {{base_url}}/api/v1/tenants/ent-test-tenant/entities/bulk-schedule
Content-Type: application/json
{
    "entity_ids": ["{{entity1_id}}", "{{entity2_id}}"],
    "clear": true
}
HTTP 200


# ==================== INCLUDE SCHEDULED/EXPIRED FILTERS ====================

# Create an entity scheduled in the past (would be "published" if scheduler ran)
POST {{base_url}}/api/v1/tenants/ent-test-tenant/entities
Content-Type: application/json
{
    "entity_type_id": "{{article_type_id}}",
    "external_id": "past-scheduled",
    "data": {
        "title": "Past Scheduled Post",
        "content": "This was scheduled in the past."
    },
    "status": "draft"
}
HTTP 201
[Captures]
past_entity_id: jsonpath "$.id"

PUT {{base_url}}/api/v1/tenants/ent-test-tenant/entities/{{past_entity_id}}/schedule
Content-Type: application/json
{
    "publish_at": "2020-01-01T00:00:00Z",
    "unpublish_at": "2020-12-31T23:59:59Z"
}
HTTP 200


# Create an entity scheduled in the future
POST {{base_url}}/api/v1/tenants/ent-test-tenant/entities
Content-Type: application/json
{
    "entity_type_id": "{{article_type_id}}",
    "external_id": "future-scheduled",
    "data": {
        "title": "Future Scheduled Post",
        "content": "This is scheduled for the future."
    },
    "status": "draft"
}
HTTP 201
[Captures]
future_entity_id: jsonpath "$.id"

PUT {{base_url}}/api/v1/tenants/ent-test-tenant/entities/{{future_entity_id}}/schedule
Content-Type: application/json
{
    "publish_at": "2030-01-01T00:00:00Z"
}
HTTP 200


# Test: List all entities (includes scheduled and expired by default)
GET {{base_url}}/api/v1/tenants/ent-test-tenant/entities
HTTP 200
[Asserts]
jsonpath "$.data" count >= 5


# Test: List excluding scheduled
GET {{base_url}}/api/v1/tenants/ent-test-tenant/entities?include_scheduled=false
HTTP 200


# Test: List excluding expired
GET {{base_url}}/api/v1/tenants/ent-test-tenant/entities?include_expired=false
HTTP 200


# Test: List with scheduled_status=expired (shows expired content)
GET {{base_url}}/api/v1/tenants/ent-test-tenant/entities?scheduled_status=expired
HTTP 200
[Asserts]
jsonpath "$.data" count >= 1


# ==================== VALIDATION ====================

# Test: Create entity with invalid data fails
POST {{base_url}}/api/v1/tenants/ent-test-tenant/entities
Content-Type: application/json
{
    "entity_type_id": "{{article_type_id}}",
    "external_id": "invalid-entity",
    "data": {
        "author": "Missing required fields"
    }
}
HTTP 400


# Test: Create entity with non-existent entity type fails (400 validation error)
POST {{base_url}}/api/v1/tenants/ent-test-tenant/entities
Content-Type: application/json
{
    "entity_type_id": "99999999-9999-9999-9999-999999999999",
    "external_id": "no-type",
    "data": {
        "title": "Test",
        "content": "Test"
    }
}
HTTP 400


# ==================== CLEANUP ====================

# Delete scheduled test entities
DELETE {{base_url}}/api/v1/tenants/ent-test-tenant/entities/{{past_entity_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/ent-test-tenant/entities/{{future_entity_id}}
HTTP 204

# Delete main test entities
DELETE {{base_url}}/api/v1/tenants/ent-test-tenant/entities/{{entity3_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/ent-test-tenant/entities/{{entity1_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/ent-test-tenant/entities/{{entity2_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/ent-test-tenant/categories/{{tech_cat_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/ent-test-tenant/tags/{{featured_tag_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/ent-test-tenant/tags/{{news_tag_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/ent-test-tenant/entity-types/{{article_type_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/ent-test-tenant/environments/{{dev_env_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/ent-test-tenant
HTTP 204
