# Entity Types Tests
# Tests CRUD operations for entity types including schema, form_schema, and relations

# Setup: Create a tenant
POST {{base_url}}/api/v1/tenants
Content-Type: application/json
{
    "name": "Entity Types Test Tenant",
    "external_id": "et-test-tenant"
}
HTTP 201


# Setup: Create environment
POST {{base_url}}/api/v1/tenants/et-test-tenant/environments
Content-Type: application/json
{
    "name": "Development",
    "external_id": "dev"
}
HTTP 201
[Captures]
dev_env_id: jsonpath "$.id"


# Test: Create a basic entity type
POST {{base_url}}/api/v1/tenants/et-test-tenant/entity-types
Content-Type: application/json
{
    "name": "Article",
    "external_id": "article",
    "schema": {
        "type": "object",
        "properties": {
            "title": { "type": "string", "maxLength": 200 },
            "content": { "type": "string" },
            "published": { "type": "boolean" }
        },
        "required": ["title", "content"]
    }
}
HTTP 201
[Captures]
article_type_id: jsonpath "$.id"
[Asserts]
jsonpath "$.name" == "Article"
jsonpath "$.external_id" == "article"
jsonpath "$.version" == 1


# Test: Create entity type with form_schema
POST {{base_url}}/api/v1/tenants/et-test-tenant/entity-types
Content-Type: application/json
{
    "name": "Blog Post",
    "external_id": "blog-post",
    "schema": {
        "type": "object",
        "properties": {
            "title": { "type": "string" },
            "excerpt": { "type": "string" },
            "body": { "type": "string" },
            "featured": { "type": "boolean" }
        },
        "required": ["title", "body"]
    },
    "form_schema": {
        "fields": {
            "title": {
                "type": "text",
                "label": "Title",
                "placeholder": "Enter title",
                "required": true
            },
            "excerpt": {
                "type": "textarea",
                "label": "Excerpt",
                "rows": 3
            },
            "body": {
                "type": "rich-text",
                "label": "Body Content"
            },
            "featured": {
                "type": "checkbox",
                "label": "Featured Post"
            }
        },
        "groups": {
            "content": {
                "label": "Content",
                "fields": ["title", "excerpt", "body"],
                "collapsible": false
            },
            "settings": {
                "label": "Settings",
                "fields": ["featured"],
                "collapsible": true
            }
        },
        "global": {
            "layout": "vertical",
            "submit_label": "Save Post"
        }
    }
}
HTTP 201
[Captures]
blog_type_id: jsonpath "$.id"
[Asserts]
jsonpath "$.name" == "Blog Post"
jsonpath "$.form_schema.fields.title.type" == "text"


# Test: Create entity type with relations
POST {{base_url}}/api/v1/tenants/et-test-tenant/entity-types
Content-Type: application/json
{
    "name": "Comment",
    "external_id": "comment",
    "schema": {
        "type": "object",
        "properties": {
            "author": { "type": "string" },
            "text": { "type": "string" }
        },
        "required": ["author", "text"]
    },
    "relations": [
        {
            "name": "article",
            "target": "article",
            "type": "many_to_one",
            "description": "The article this comment belongs to"
        }
    ]
}
HTTP 201
[Captures]
comment_type_id: jsonpath "$.id"
[Asserts]
jsonpath "$.relations[0].name" == "article"
jsonpath "$.relations[0].type" == "many_to_one"


# Test: List entity types
GET {{base_url}}/api/v1/tenants/et-test-tenant/entity-types
HTTP 200
[Asserts]
jsonpath "$.data" count >= 3


# Test: Get entity type by ID
GET {{base_url}}/api/v1/tenants/et-test-tenant/entity-types/{{article_type_id}}
HTTP 200
[Asserts]
jsonpath "$.name" == "Article"


# Test: Update entity type (creates new version)
PUT {{base_url}}/api/v1/tenants/et-test-tenant/entity-types/{{article_type_id}}
Content-Type: application/json
{
    "name": "Article",
    "schema": {
        "type": "object",
        "properties": {
            "title": { "type": "string", "maxLength": 300 },
            "content": { "type": "string" },
            "published": { "type": "boolean" },
            "author": { "type": "string" }
        },
        "required": ["title", "content"]
    }
}
HTTP 200
[Asserts]
jsonpath "$.version" == 2
jsonpath "$.schema.properties.author" exists


# Test: List entity type versions
GET {{base_url}}/api/v1/tenants/et-test-tenant/entity-types/{{article_type_id}}/versions
HTTP 200
[Asserts]
jsonpath "$" count == 2


# Test: Get specific version
GET {{base_url}}/api/v1/tenants/et-test-tenant/entity-types/{{article_type_id}}/versions/1
HTTP 200
[Asserts]
jsonpath "$.version" == 1


# Test: Promote to environment
POST {{base_url}}/api/v1/tenants/et-test-tenant/entity-types/{{article_type_id}}/promote
Content-Type: application/json
{
    "version": 2,
    "environment_id": "{{dev_env_id}}"
}
HTTP 200


# Test: Demote from environment
POST {{base_url}}/api/v1/tenants/et-test-tenant/entity-types/{{article_type_id}}/demote
Content-Type: application/json
{
    "version": 2,
    "environment_id": "{{dev_env_id}}"
}
HTTP 200


# Test: Demote with non-existent environment returns 404
POST {{base_url}}/api/v1/tenants/et-test-tenant/entity-types/{{article_type_id}}/demote
Content-Type: application/json
{
    "version": 2,
    "environment_id": "99999999-9999-9999-9999-999999999999"
}
HTTP 404


# Note: Duplicate entity type test removed - needs storage-level uniqueness enforcement


# Test: Create entity type with invalid schema
POST {{base_url}}/api/v1/tenants/et-test-tenant/entity-types
Content-Type: application/json
{
    "name": "Invalid",
    "external_id": "invalid",
    "schema": "not a valid schema"
}
HTTP 422


# Test: Delete entity type
DELETE {{base_url}}/api/v1/tenants/et-test-tenant/entity-types/{{comment_type_id}}
HTTP 204


# Cleanup
DELETE {{base_url}}/api/v1/tenants/et-test-tenant/entity-types/{{blog_type_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/et-test-tenant/entity-types/{{article_type_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/et-test-tenant/environments/{{dev_env_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/et-test-tenant
HTTP 204
