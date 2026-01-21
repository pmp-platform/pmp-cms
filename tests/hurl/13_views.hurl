# Views Tests
# Tests CRUD operations for views, fields, triggers, and output generation

# Setup: Create a tenant for view tests
POST {{base_url}}/api/v1/tenants
Content-Type: application/json
{
    "name": "Views Test Tenant",
    "external_id": "views-test-tenant"
}
HTTP 201


# Setup: Create entity type for testing entity queries
POST {{base_url}}/api/v1/tenants/views-test-tenant/entity-types
Content-Type: application/json
{
    "name": "Article",
    "external_id": "article",
    "schema": {
        "type": "object",
        "properties": {
            "title": { "type": "string" },
            "content": { "type": "string" }
        },
        "required": ["title", "content"]
    }
}
HTTP 201
[Captures]
article_type_id: jsonpath "$.id"


# Setup: Create a category
POST {{base_url}}/api/v1/tenants/views-test-tenant/categories
Content-Type: application/json
{
    "name": "Technology",
    "external_id": "tech"
}
HTTP 201
[Captures]
tech_cat_id: jsonpath "$.id"


# Setup: Create some test entities
POST {{base_url}}/api/v1/tenants/views-test-tenant/entities
Content-Type: application/json
{
    "entity_type_id": "{{article_type_id}}",
    "external_id": "article-1",
    "data": {
        "title": "First Article",
        "content": "Content of the first article"
    },
    "status": "published",
    "category_ids": ["{{tech_cat_id}}"]
}
HTTP 201
[Captures]
entity1_id: jsonpath "$.id"


POST {{base_url}}/api/v1/tenants/views-test-tenant/entities
Content-Type: application/json
{
    "entity_type_id": "{{article_type_id}}",
    "external_id": "article-2",
    "data": {
        "title": "Second Article",
        "content": "Content of the second article"
    },
    "status": "published"
}
HTTP 201
[Captures]
entity2_id: jsonpath "$.id"


POST {{base_url}}/api/v1/tenants/views-test-tenant/entities
Content-Type: application/json
{
    "entity_type_id": "{{article_type_id}}",
    "external_id": "article-3",
    "data": {
        "title": "Third Article",
        "content": "Content of the third article"
    },
    "status": "draft"
}
HTTP 201
[Captures]
entity3_id: jsonpath "$.id"


# ==================== VIEW CRUD ====================

# Test: Create a view
POST {{base_url}}/api/v1/tenants/views-test-tenant/views
Content-Type: application/json
{
    "name": "Homepage View",
    "external_id": "homepage",
    "description": "View for the homepage"
}
HTTP 201
[Captures]
view_id: jsonpath "$.id"
[Asserts]
jsonpath "$.name" == "Homepage View"
jsonpath "$.external_id" == "homepage"
jsonpath "$.description" == "View for the homepage"
jsonpath "$.is_active" == true


# Test: Create another view
POST {{base_url}}/api/v1/tenants/views-test-tenant/views
Content-Type: application/json
{
    "name": "Sidebar View",
    "external_id": "sidebar",
    "is_active": false
}
HTTP 201
[Captures]
view2_id: jsonpath "$.id"
[Asserts]
jsonpath "$.is_active" == false


# Test: List views
GET {{base_url}}/api/v1/tenants/views-test-tenant/views
HTTP 200
[Asserts]
jsonpath "$.data" count >= 2


# Test: List active views only
GET {{base_url}}/api/v1/tenants/views-test-tenant/views?is_active=true
HTTP 200
[Asserts]
jsonpath "$.data" count >= 1


# Test: Get view by ID
GET {{base_url}}/api/v1/tenants/views-test-tenant/views/{{view_id}}
HTTP 200
[Asserts]
jsonpath "$.name" == "Homepage View"
jsonpath "$.external_id" == "homepage"


# Test: Update view
PUT {{base_url}}/api/v1/tenants/views-test-tenant/views/{{view_id}}
Content-Type: application/json
{
    "name": "Updated Homepage View",
    "description": "Updated description"
}
HTTP 200
[Asserts]
jsonpath "$.name" == "Updated Homepage View"
jsonpath "$.description" == "Updated description"


# ==================== VIEW FIELDS CRUD ====================

# Test: Create a view field with entities query
POST {{base_url}}/api/v1/tenants/views-test-tenant/views/{{view_id}}/fields
Content-Type: application/json
{
    "key": "latest_articles",
    "name": "Latest Articles",
    "description": "List of latest published articles",
    "query": {
        "query_type": "entities",
        "entity_type_external_ids": ["article"],
        "status": "published",
        "limit": 10,
        "order_by": "created_at",
        "order_direction": "desc"
    },
    "order": 1
}
HTTP 201
[Captures]
field1_id: jsonpath "$.id"
[Asserts]
jsonpath "$.key" == "latest_articles"
jsonpath "$.name" == "Latest Articles"
jsonpath "$.query.query_type" == "entities"
jsonpath "$.query.limit" == 10


# Test: Create a view field with static query
POST {{base_url}}/api/v1/tenants/views-test-tenant/views/{{view_id}}/fields
Content-Type: application/json
{
    "key": "site_config",
    "name": "Site Configuration",
    "query": {
        "query_type": "static",
        "static_value": {
            "site_name": "My Site",
            "theme": "dark"
        }
    },
    "order": 2
}
HTTP 201
[Captures]
field2_id: jsonpath "$.id"
[Asserts]
jsonpath "$.key" == "site_config"
jsonpath "$.query.query_type" == "static"


# Test: Create a view field with categories query
POST {{base_url}}/api/v1/tenants/views-test-tenant/views/{{view_id}}/fields
Content-Type: application/json
{
    "key": "all_categories",
    "name": "All Categories",
    "query": {
        "query_type": "categories"
    },
    "order": 3
}
HTTP 201
[Captures]
field3_id: jsonpath "$.id"
[Asserts]
jsonpath "$.query.query_type" == "categories"


# Test: Create a view field with single entity query
POST {{base_url}}/api/v1/tenants/views-test-tenant/views/{{view_id}}/fields
Content-Type: application/json
{
    "key": "featured_article",
    "name": "Featured Article",
    "query": {
        "query_type": "single_entity",
        "id": "article-1",
        "include_data": true
    },
    "order": 0
}
HTTP 201
[Captures]
field4_id: jsonpath "$.id"
[Asserts]
jsonpath "$.query.query_type" == "single_entity"
jsonpath "$.query.id" == "article-1"


# Test: Duplicate key should fail
POST {{base_url}}/api/v1/tenants/views-test-tenant/views/{{view_id}}/fields
Content-Type: application/json
{
    "key": "latest_articles",
    "name": "Duplicate Key",
    "query": {
        "query_type": "entities"
    }
}
HTTP 422


# Test: List view fields
GET {{base_url}}/api/v1/tenants/views-test-tenant/views/{{view_id}}/fields
HTTP 200
[Asserts]
jsonpath "$" count == 4


# Test: Update view field
PUT {{base_url}}/api/v1/tenants/views-test-tenant/views/{{view_id}}/fields/{{field1_id}}
Content-Type: application/json
{
    "name": "Latest Published Articles",
    "query": {
        "query_type": "entities",
        "entity_type_external_ids": ["article"],
        "status": "published",
        "limit": 5
    }
}
HTTP 200
[Asserts]
jsonpath "$.name" == "Latest Published Articles"
jsonpath "$.query.limit" == 5


# ==================== VIEW TRIGGERS CRUD ====================

# Test: Create event trigger
POST {{base_url}}/api/v1/tenants/views-test-tenant/views/{{view_id}}/triggers
Content-Type: application/json
{
    "trigger_type": "event",
    "event_config": {
        "events": ["entity.created", "entity.updated", "entity.deleted"],
        "debounce_secs": 10
    }
}
HTTP 201
[Captures]
trigger1_id: jsonpath "$.id"
[Asserts]
jsonpath "$.trigger_type" == "event"
jsonpath "$.event_config.events" count == 3
jsonpath "$.event_config.debounce_secs" == 10
jsonpath "$.is_active" == true


# Test: Create schedule trigger
POST {{base_url}}/api/v1/tenants/views-test-tenant/views/{{view_id}}/triggers
Content-Type: application/json
{
    "trigger_type": "schedule",
    "schedule_config": {
        "cron_expression": "0 */5 * * * *"
    }
}
HTTP 201
[Captures]
trigger2_id: jsonpath "$.id"
[Asserts]
jsonpath "$.trigger_type" == "schedule"
jsonpath "$.schedule_config.cron_expression" == "0 */5 * * * *"
jsonpath "$.next_run_at" isString


# Test: Event trigger without event_config should fail
POST {{base_url}}/api/v1/tenants/views-test-tenant/views/{{view_id}}/triggers
Content-Type: application/json
{
    "trigger_type": "event"
}
HTTP 422


# Test: Schedule trigger without schedule_config should fail
POST {{base_url}}/api/v1/tenants/views-test-tenant/views/{{view_id}}/triggers
Content-Type: application/json
{
    "trigger_type": "schedule"
}
HTTP 422


# Test: List view triggers
GET {{base_url}}/api/v1/tenants/views-test-tenant/views/{{view_id}}/triggers
HTTP 200
[Asserts]
jsonpath "$" count == 2


# Test: Update trigger (deactivate)
PUT {{base_url}}/api/v1/tenants/views-test-tenant/views/{{view_id}}/triggers/{{trigger1_id}}
Content-Type: application/json
{
    "is_active": false
}
HTTP 200
[Asserts]
jsonpath "$.is_active" == false


# Test: Update schedule trigger cron expression
PUT {{base_url}}/api/v1/tenants/views-test-tenant/views/{{view_id}}/triggers/{{trigger2_id}}
Content-Type: application/json
{
    "schedule_config": {
        "cron_expression": "0 */10 * * * *"
    }
}
HTTP 200
[Asserts]
jsonpath "$.schedule_config.cron_expression" == "0 */10 * * * *"


# ==================== VIEW OUTPUT ====================

# Test: Get view output (generates if not cached)
GET {{base_url}}/api/v1/tenants/views-test-tenant/views/{{view_id}}/output
HTTP 200
[Asserts]
jsonpath "$.view_id" == "{{view_id}}"
jsonpath "$.data" isCollection
jsonpath "$.generated_at" isString
jsonpath "$.generation_ms" isInteger


# Test: Regenerate view
POST {{base_url}}/api/v1/tenants/views-test-tenant/views/{{view_id}}/regenerate
Content-Type: application/json
{
    "force": true
}
HTTP 200
[Asserts]
jsonpath "$.view_id" == "{{view_id}}"
jsonpath "$.data" isCollection


# ==================== CLEANUP ====================

# Delete triggers
DELETE {{base_url}}/api/v1/tenants/views-test-tenant/views/{{view_id}}/triggers/{{trigger1_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/views-test-tenant/views/{{view_id}}/triggers/{{trigger2_id}}
HTTP 204


# Verify trigger deleted
GET {{base_url}}/api/v1/tenants/views-test-tenant/views/{{view_id}}/triggers
HTTP 200
[Asserts]
jsonpath "$" count == 0


# Delete fields
DELETE {{base_url}}/api/v1/tenants/views-test-tenant/views/{{view_id}}/fields/{{field1_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/views-test-tenant/views/{{view_id}}/fields/{{field2_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/views-test-tenant/views/{{view_id}}/fields/{{field3_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/views-test-tenant/views/{{view_id}}/fields/{{field4_id}}
HTTP 204


# Verify fields deleted
GET {{base_url}}/api/v1/tenants/views-test-tenant/views/{{view_id}}/fields
HTTP 200
[Asserts]
jsonpath "$" count == 0


# Delete views
DELETE {{base_url}}/api/v1/tenants/views-test-tenant/views/{{view_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/views-test-tenant/views/{{view2_id}}
HTTP 204


# Verify view deleted
GET {{base_url}}/api/v1/tenants/views-test-tenant/views/{{view_id}}
HTTP 404


# Cleanup entities
DELETE {{base_url}}/api/v1/tenants/views-test-tenant/entities/{{entity1_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/views-test-tenant/entities/{{entity2_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/views-test-tenant/entities/{{entity3_id}}
HTTP 204


# Cleanup category
DELETE {{base_url}}/api/v1/tenants/views-test-tenant/categories/{{tech_cat_id}}
HTTP 204


# Cleanup entity type
DELETE {{base_url}}/api/v1/tenants/views-test-tenant/entity-types/{{article_type_id}}
HTTP 204


# Cleanup tenant
DELETE {{base_url}}/api/v1/tenants/views-test-tenant
HTTP 204
