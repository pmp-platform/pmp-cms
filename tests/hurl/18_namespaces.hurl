# Namespaces Tests
# Tests CRUD operations for namespaces and namespace filtering on entities

# Setup: Create tenant for namespace tests
POST {{base_url}}/api/v1/tenants
Content-Type: application/json
{
    "name": "Namespaces Test Tenant",
    "external_id": "ns-test-tenant"
}
HTTP 201


# Setup: Create environment
POST {{base_url}}/api/v1/tenants/ns-test-tenant/environments
Content-Type: application/json
{
    "name": "Development",
    "external_id": "dev"
}
HTTP 201
[Captures]
dev_env_id: jsonpath "$.id"


# Setup: Create entity type
POST {{base_url}}/api/v1/tenants/ns-test-tenant/entity-types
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
        "required": ["title"]
    }
}
HTTP 201
[Captures]
article_type_id: jsonpath "$.id"


# ==================== NAMESPACE CRUD ====================

# Test: Create namespace
POST {{base_url}}/api/v1/tenants/ns-test-tenant/namespaces
Content-Type: application/json
{
    "name": "Blog",
    "external_id": "blog",
    "description": "Blog content namespace"
}
HTTP 201
[Captures]
blog_ns_id: jsonpath "$.id"
[Asserts]
jsonpath "$.name" == "Blog"
jsonpath "$.external_id" == "blog"
jsonpath "$.description" == "Blog content namespace"


# Test: Create second namespace
POST {{base_url}}/api/v1/tenants/ns-test-tenant/namespaces
Content-Type: application/json
{
    "name": "Products",
    "external_id": "products",
    "description": "Product catalog namespace"
}
HTTP 201
[Captures]
products_ns_id: jsonpath "$.id"


# Test: Create third namespace
POST {{base_url}}/api/v1/tenants/ns-test-tenant/namespaces
Content-Type: application/json
{
    "name": "Documentation",
    "external_id": "docs"
}
HTTP 201
[Captures]
docs_ns_id: jsonpath "$.id"


# Test: List namespaces
GET {{base_url}}/api/v1/tenants/ns-test-tenant/namespaces
HTTP 200
[Asserts]
jsonpath "$.data" count == 3


# Test: Get namespace by ID
GET {{base_url}}/api/v1/tenants/ns-test-tenant/namespaces/{{blog_ns_id}}
HTTP 200
[Asserts]
jsonpath "$.name" == "Blog"
jsonpath "$.external_id" == "blog"


# Test: Update namespace
PUT {{base_url}}/api/v1/tenants/ns-test-tenant/namespaces/{{blog_ns_id}}
Content-Type: application/json
{
    "name": "Blog Content",
    "description": "Updated blog namespace"
}
HTTP 200
[Asserts]
jsonpath "$.name" == "Blog Content"
jsonpath "$.description" == "Updated blog namespace"


# ==================== ENTITIES WITH NAMESPACES ====================

# Test: Create entity with namespace_ids
POST {{base_url}}/api/v1/tenants/ns-test-tenant/entities
Content-Type: application/json
{
    "entity_type_id": "{{article_type_id}}",
    "external_id": "blog-post-1",
    "data": {
        "title": "Blog Post 1",
        "content": "This is a blog post"
    },
    "status": "published",
    "namespace_ids": ["{{blog_ns_id}}"]
}
HTTP 201
[Captures]
blog_entity_id: jsonpath "$.id"
[Asserts]
jsonpath "$.namespace_ids" count == 1


# Test: Create entity in multiple namespaces
POST {{base_url}}/api/v1/tenants/ns-test-tenant/entities
Content-Type: application/json
{
    "entity_type_id": "{{article_type_id}}",
    "external_id": "cross-ns-article",
    "data": {
        "title": "Cross-Namespace Article",
        "content": "Article in both blog and docs"
    },
    "status": "published",
    "namespace_ids": ["{{blog_ns_id}}", "{{docs_ns_id}}"]
}
HTTP 201
[Captures]
cross_ns_entity_id: jsonpath "$.id"
[Asserts]
jsonpath "$.namespace_ids" count == 2


# Test: Create entity in products namespace only
POST {{base_url}}/api/v1/tenants/ns-test-tenant/entities
Content-Type: application/json
{
    "entity_type_id": "{{article_type_id}}",
    "external_id": "product-article",
    "data": {
        "title": "Product Article",
        "content": "Product description"
    },
    "status": "published",
    "namespace_ids": ["{{products_ns_id}}"]
}
HTTP 201
[Captures]
product_entity_id: jsonpath "$.id"


# Test: Create entity without namespace
POST {{base_url}}/api/v1/tenants/ns-test-tenant/entities
Content-Type: application/json
{
    "entity_type_id": "{{article_type_id}}",
    "external_id": "no-ns-article",
    "data": {
        "title": "No Namespace Article",
        "content": "Article without namespace"
    },
    "status": "published"
}
HTTP 201
[Captures]
no_ns_entity_id: jsonpath "$.id"


# ==================== NAMESPACE FILTERING ====================

# Test: Filter entities by namespace ID
GET {{base_url}}/api/v1/tenants/ns-test-tenant/entities?namespace_id={{blog_ns_id}}
HTTP 200
[Asserts]
jsonpath "$.data" count == 2


# Test: Filter entities by namespace external_id
GET {{base_url}}/api/v1/tenants/ns-test-tenant/entities?namespace=products
HTTP 200
[Asserts]
jsonpath "$.data" count == 1
jsonpath "$.data[0].external_id" == "product-article"


# Test: Filter entities by docs namespace
GET {{base_url}}/api/v1/tenants/ns-test-tenant/entities?namespace=docs
HTTP 200
[Asserts]
jsonpath "$.data" count == 1
jsonpath "$.data[0].external_id" == "cross-ns-article"


# Test: List all entities (no namespace filter)
GET {{base_url}}/api/v1/tenants/ns-test-tenant/entities
HTTP 200
[Asserts]
jsonpath "$.data" count == 4


# ==================== UPDATE ENTITY NAMESPACES ====================

# Test: Update entity to add namespace
PUT {{base_url}}/api/v1/tenants/ns-test-tenant/entities/{{no_ns_entity_id}}
Content-Type: application/json
{
    "namespace_ids": ["{{docs_ns_id}}"]
}
HTTP 200
[Asserts]
jsonpath "$.namespace_ids" count == 1


# Test: Verify entity is now in docs namespace
GET {{base_url}}/api/v1/tenants/ns-test-tenant/entities?namespace=docs
HTTP 200
[Asserts]
jsonpath "$.data" count == 2


# ==================== DELETE NAMESPACE ====================

# Test: Delete namespace
DELETE {{base_url}}/api/v1/tenants/ns-test-tenant/namespaces/{{products_ns_id}}
HTTP 204


# Test: Verify namespace deleted
GET {{base_url}}/api/v1/tenants/ns-test-tenant/namespaces/{{products_ns_id}}
HTTP 404


# Test: List namespaces after delete
GET {{base_url}}/api/v1/tenants/ns-test-tenant/namespaces
HTTP 200
[Asserts]
jsonpath "$.data" count == 2


# ==================== CLEANUP ====================

DELETE {{base_url}}/api/v1/tenants/ns-test-tenant/entities/{{blog_entity_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/ns-test-tenant/entities/{{cross_ns_entity_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/ns-test-tenant/entities/{{product_entity_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/ns-test-tenant/entities/{{no_ns_entity_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/ns-test-tenant/namespaces/{{blog_ns_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/ns-test-tenant/namespaces/{{docs_ns_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/ns-test-tenant/entity-types/{{article_type_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/ns-test-tenant/environments/{{dev_env_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/ns-test-tenant
HTTP 204
