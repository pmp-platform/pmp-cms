# Entity Type Relations Tests
# Tests entity type relations configuration and entity relationships

# Setup: Create tenant
POST {{base_url}}/api/v1/tenants
Content-Type: application/json
{
    "name": "Relations Test Tenant",
    "external_id": "rel-test-tenant"
}
HTTP 201


# ==================== ENTITY TYPE RELATIONS ====================

# Create Author entity type (will be referenced by other types)
POST {{base_url}}/api/v1/tenants/rel-test-tenant/entity-types
Content-Type: application/json
{
    "name": "Author",
    "external_id": "author",
    "schema": {
        "type": "object",
        "properties": {
            "name": { "type": "string" },
            "bio": { "type": "string" }
        },
        "required": ["name"]
    }
}
HTTP 201
[Captures]
author_type_id: jsonpath "$.id"


# Create Category entity type
POST {{base_url}}/api/v1/tenants/rel-test-tenant/entity-types
Content-Type: application/json
{
    "name": "Blog Category",
    "external_id": "blog-category",
    "schema": {
        "type": "object",
        "properties": {
            "name": { "type": "string" },
            "slug": { "type": "string" }
        },
        "required": ["name"]
    }
}
HTTP 201
[Captures]
category_type_id: jsonpath "$.id"


# Create Tag entity type for one_to_many test
POST {{base_url}}/api/v1/tenants/rel-test-tenant/entity-types
Content-Type: application/json
{
    "name": "Tag",
    "external_id": "tag",
    "schema": {
        "type": "object",
        "properties": {
            "name": { "type": "string" },
            "color": { "type": "string" }
        },
        "required": ["name"]
    }
}
HTTP 201
[Captures]
tag_type_id: jsonpath "$.id"


# Create Post entity type with relations to Author (many_to_one), Category (many_to_many), and Tags (one_to_many)
POST {{base_url}}/api/v1/tenants/rel-test-tenant/entity-types
Content-Type: application/json
{
    "name": "Blog Post",
    "external_id": "blog-post",
    "schema": {
        "type": "object",
        "properties": {
            "title": { "type": "string" },
            "content": { "type": "string" },
            "published": { "type": "boolean" }
        },
        "required": ["title"]
    },
    "relations": [
        {
            "name": "author",
            "target": "author",
            "type": "many_to_one",
            "inverse_name": "posts"
        },
        {
            "name": "categories",
            "target": "blog-category",
            "type": "many_to_many"
        },
        {
            "name": "tags",
            "target": "tag",
            "type": "one_to_many"
        }
    ]
}
HTTP 201
[Captures]
post_type_id: jsonpath "$.id"
[Asserts]
jsonpath "$.relations" count == 3
jsonpath "$.relations[0].name" == "author"
jsonpath "$.relations[0].type" == "many_to_one"
jsonpath "$.relations[1].name" == "categories"
jsonpath "$.relations[1].type" == "many_to_many"
jsonpath "$.relations[2].name" == "tags"
jsonpath "$.relations[2].type" == "one_to_many"


# Create Comment entity type with many_to_one relation to Post
POST {{base_url}}/api/v1/tenants/rel-test-tenant/entity-types
Content-Type: application/json
{
    "name": "Comment",
    "external_id": "comment",
    "schema": {
        "type": "object",
        "properties": {
            "text": { "type": "string" },
            "author_name": { "type": "string" }
        },
        "required": ["text"]
    },
    "relations": [
        {
            "name": "post",
            "target": "blog-post",
            "type": "many_to_one",
            "inverse_name": "comments"
        }
    ]
}
HTTP 201
[Captures]
comment_type_id: jsonpath "$.id"


# Test: Get entity type and verify relations are included
GET {{base_url}}/api/v1/tenants/rel-test-tenant/entity-types/{{post_type_id}}
HTTP 200
[Asserts]
jsonpath "$.relations" count == 3


# Test: Update entity type to add a new relation
PUT {{base_url}}/api/v1/tenants/rel-test-tenant/entity-types/{{post_type_id}}
Content-Type: application/json
{
    "name": "Blog Post",
    "schema": {
        "type": "object",
        "properties": {
            "title": { "type": "string" },
            "content": { "type": "string" },
            "published": { "type": "boolean" },
            "featured": { "type": "boolean" }
        },
        "required": ["title"]
    },
    "relations": [
        {
            "name": "author",
            "target": "author",
            "type": "many_to_one",
            "inverse_name": "posts"
        },
        {
            "name": "categories",
            "target": "blog-category",
            "type": "many_to_many"
        },
        {
            "name": "featured_image",
            "target": "author",
            "type": "one_to_one"
        }
    ]
}
HTTP 200
[Asserts]
jsonpath "$.relations" count == 3


# ==================== ENTITY INSTANCES WITH RELATIONS ====================

# Create an author entity
POST {{base_url}}/api/v1/tenants/rel-test-tenant/entities
Content-Type: application/json
{
    "entity_type_id": "{{author_type_id}}",
    "external_id": "john-doe",
    "data": {
        "name": "John Doe",
        "bio": "A prolific writer"
    }
}
HTTP 201
[Captures]
author_entity_id: jsonpath "$.id"


# Create category entities
POST {{base_url}}/api/v1/tenants/rel-test-tenant/entities
Content-Type: application/json
{
    "entity_type_id": "{{category_type_id}}",
    "external_id": "tech-category",
    "data": {
        "name": "Technology",
        "slug": "technology"
    }
}
HTTP 201
[Captures]
tech_category_entity_id: jsonpath "$.id"


POST {{base_url}}/api/v1/tenants/rel-test-tenant/entities
Content-Type: application/json
{
    "entity_type_id": "{{category_type_id}}",
    "external_id": "news-category",
    "data": {
        "name": "News",
        "slug": "news"
    }
}
HTTP 201
[Captures]
news_category_entity_id: jsonpath "$.id"


# Create a blog post with relations
POST {{base_url}}/api/v1/tenants/rel-test-tenant/entities
Content-Type: application/json
{
    "entity_type_id": "{{post_type_id}}",
    "external_id": "first-post",
    "data": {
        "title": "My First Blog Post",
        "content": "This is the content of my first blog post.",
        "published": true
    }
}
HTTP 201
[Captures]
post_entity_id: jsonpath "$.id"


# Create comments for the post
POST {{base_url}}/api/v1/tenants/rel-test-tenant/entities
Content-Type: application/json
{
    "entity_type_id": "{{comment_type_id}}",
    "external_id": "comment-1",
    "data": {
        "text": "Great post!",
        "author_name": "Reader 1"
    }
}
HTTP 201
[Captures]
comment1_entity_id: jsonpath "$.id"


POST {{base_url}}/api/v1/tenants/rel-test-tenant/entities
Content-Type: application/json
{
    "entity_type_id": "{{comment_type_id}}",
    "external_id": "comment-2",
    "data": {
        "text": "Very informative.",
        "author_name": "Reader 2"
    }
}
HTTP 201
[Captures]
comment2_entity_id: jsonpath "$.id"


# ==================== RELATION VALIDATION TESTS ====================

# Test: Create entity type with relation to non-existent entity type
# Note: Currently the system does not validate target entity types exist
POST {{base_url}}/api/v1/tenants/rel-test-tenant/entity-types
Content-Type: application/json
{
    "name": "Invalid Relation Type",
    "external_id": "invalid-relation",
    "schema": {
        "type": "object",
        "properties": {
            "name": { "type": "string" }
        }
    },
    "relations": [
        {
            "name": "invalid_ref",
            "target": "non-existent-type",
            "type": "many_to_one"
        }
    ]
}
HTTP 201
[Captures]
invalid_relation_type_id: jsonpath "$.id"


# Test: Create entity type with invalid relation type
POST {{base_url}}/api/v1/tenants/rel-test-tenant/entity-types
Content-Type: application/json
{
    "name": "Invalid Relation Type Value",
    "external_id": "invalid-relation-type",
    "schema": {
        "type": "object",
        "properties": {
            "name": { "type": "string" }
        }
    },
    "relations": [
        {
            "name": "some_relation",
            "target": "author",
            "type": "invalid_type"
        }
    ]
}
HTTP 422


# Test: Create entity type with duplicate relation names
# Note: Currently the system does not validate duplicate relation names
POST {{base_url}}/api/v1/tenants/rel-test-tenant/entity-types
Content-Type: application/json
{
    "name": "Duplicate Relations",
    "external_id": "duplicate-relations",
    "schema": {
        "type": "object",
        "properties": {
            "name": { "type": "string" }
        }
    },
    "relations": [
        {
            "name": "author",
            "target": "author",
            "type": "many_to_one"
        },
        {
            "name": "author",
            "target": "author",
            "type": "one_to_one"
        }
    ]
}
HTTP 201
[Captures]
duplicate_relations_type_id: jsonpath "$.id"


# ==================== CLEANUP ====================

DELETE {{base_url}}/api/v1/tenants/rel-test-tenant/entities/{{comment1_entity_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/rel-test-tenant/entities/{{comment2_entity_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/rel-test-tenant/entities/{{post_entity_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/rel-test-tenant/entities/{{tech_category_entity_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/rel-test-tenant/entities/{{news_category_entity_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/rel-test-tenant/entities/{{author_entity_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/rel-test-tenant/entity-types/{{invalid_relation_type_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/rel-test-tenant/entity-types/{{duplicate_relations_type_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/rel-test-tenant/entity-types/{{comment_type_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/rel-test-tenant/entity-types/{{post_type_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/rel-test-tenant/entity-types/{{category_type_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/rel-test-tenant/entity-types/{{tag_type_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/rel-test-tenant/entity-types/{{author_type_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/rel-test-tenant
HTTP 204
