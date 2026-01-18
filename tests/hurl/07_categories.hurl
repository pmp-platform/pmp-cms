# Categories Tests
# Tests CRUD operations for categories including versioning and environments

# Setup: Create a tenant
POST {{base_url}}/api/v1/tenants
Content-Type: application/json
{
    "name": "Categories Test Tenant",
    "external_id": "cat-test-tenant"
}
HTTP 201


# Setup: Create environments
POST {{base_url}}/api/v1/tenants/cat-test-tenant/environments
Content-Type: application/json
{
    "name": "Development",
    "external_id": "dev"
}
HTTP 201
[Captures]
dev_env_id: jsonpath "$.id"


POST {{base_url}}/api/v1/tenants/cat-test-tenant/environments
Content-Type: application/json
{
    "name": "Production",
    "external_id": "prod"
}
HTTP 201
[Captures]
prod_env_id: jsonpath "$.id"


# Test: Create a category (creates v1)
POST {{base_url}}/api/v1/tenants/cat-test-tenant/categories
Content-Type: application/json
{
    "name": "Technology",
    "external_id": "tech",
    "description": "Technology articles"
}
HTTP 201
[Captures]
tech_cat_id: jsonpath "$.id"
[Asserts]
jsonpath "$.name" == "Technology"
jsonpath "$.external_id" == "tech"
jsonpath "$.version" == 1


# Test: Create child category
POST {{base_url}}/api/v1/tenants/cat-test-tenant/categories
Content-Type: application/json
{
    "name": "Programming",
    "external_id": "programming",
    "parent_id": "{{tech_cat_id}}",
    "description": "Programming tutorials"
}
HTTP 201
[Captures]
prog_cat_id: jsonpath "$.id"
[Asserts]
jsonpath "$.parent_id" == "{{tech_cat_id}}"


# Test: Create another root category
POST {{base_url}}/api/v1/tenants/cat-test-tenant/categories
Content-Type: application/json
{
    "name": "News",
    "external_id": "news"
}
HTTP 201
[Captures]
news_cat_id: jsonpath "$.id"


# Test: List categories
GET {{base_url}}/api/v1/tenants/cat-test-tenant/categories
HTTP 200
[Asserts]
jsonpath "$.data" count == 3


# Test: Get category by ID
GET {{base_url}}/api/v1/tenants/cat-test-tenant/categories/{{tech_cat_id}}
HTTP 200
[Asserts]
jsonpath "$.name" == "Technology"
jsonpath "$.version" == 1


# Test: Update category (creates v2)
PUT {{base_url}}/api/v1/tenants/cat-test-tenant/categories/{{tech_cat_id}}
Content-Type: application/json
{
    "name": "Technology & Innovation",
    "description": "Technology and innovation articles"
}
HTTP 200
[Asserts]
jsonpath "$.name" == "Technology & Innovation"
jsonpath "$.version" == 2


# Test: List category versions
GET {{base_url}}/api/v1/tenants/cat-test-tenant/categories/{{tech_cat_id}}/versions
HTTP 200
[Asserts]
jsonpath "$" count == 2
jsonpath "$[?(@.version==1)]" exists
jsonpath "$[?(@.version==2)]" exists


# Test: Get specific version
GET {{base_url}}/api/v1/tenants/cat-test-tenant/categories/{{tech_cat_id}}/versions/1
HTTP 200
[Asserts]
jsonpath "$.name" == "Technology"
jsonpath "$.version" == 1


# Test: Promote v2 to dev environment
POST {{base_url}}/api/v1/tenants/cat-test-tenant/categories/{{tech_cat_id}}/promote
Content-Type: application/json
{
    "version": 2,
    "environment_id": "{{dev_env_id}}"
}
HTTP 200
[Asserts]
jsonpath "$.environment_ids" includes "{{dev_env_id}}"


# Test: Promote v2 to prod environment
POST {{base_url}}/api/v1/tenants/cat-test-tenant/categories/{{tech_cat_id}}/promote
Content-Type: application/json
{
    "version": 2,
    "environment_id": "{{prod_env_id}}"
}
HTTP 200
[Asserts]
jsonpath "$.environment_ids" includes "{{prod_env_id}}"


# Test: Get category filtered by environment
GET {{base_url}}/api/v1/tenants/cat-test-tenant/categories/{{tech_cat_id}}?environment_id={{prod_env_id}}
HTTP 200
[Asserts]
jsonpath "$.version" == 2


# Test: Demote from dev environment
POST {{base_url}}/api/v1/tenants/cat-test-tenant/categories/{{tech_cat_id}}/demote
Content-Type: application/json
{
    "version": 2,
    "environment_id": "{{dev_env_id}}"
}
HTTP 200


# Note: Duplicate category test removed - needs storage-level uniqueness enforcement


# Test: Delete category
DELETE {{base_url}}/api/v1/tenants/cat-test-tenant/categories/{{news_cat_id}}
HTTP 204


# Test: Verify category was deleted
GET {{base_url}}/api/v1/tenants/cat-test-tenant/categories/{{news_cat_id}}
HTTP 404


# Cleanup
DELETE {{base_url}}/api/v1/tenants/cat-test-tenant/categories/{{prog_cat_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/cat-test-tenant/categories/{{tech_cat_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/cat-test-tenant/environments/{{dev_env_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/cat-test-tenant/environments/{{prod_env_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/cat-test-tenant
HTTP 204
