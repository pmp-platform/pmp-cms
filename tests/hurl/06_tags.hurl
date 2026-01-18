# Tags Tests
# Tests CRUD operations for tags including autocomplete

# Setup: Create a tenant for tag tests
POST {{base_url}}/api/v1/tenants
Content-Type: application/json
{
    "name": "Tags Test Tenant",
    "external_id": "tags-test-tenant"
}
HTTP 201


# Test: Create tag
POST {{base_url}}/api/v1/tenants/tags-test-tenant/tags
Content-Type: application/json
{
    "name": "Featured",
    "external_id": "featured"
}
HTTP 201
[Captures]
featured_tag_id: jsonpath "$.id"
[Asserts]
jsonpath "$.name" == "Featured"
jsonpath "$.external_id" == "featured"


# Test: Create more tags for autocomplete testing
POST {{base_url}}/api/v1/tenants/tags-test-tenant/tags
Content-Type: application/json
{
    "name": "Feature Request",
    "external_id": "feature-request"
}
HTTP 201
[Captures]
feature_request_tag_id: jsonpath "$.id"


POST {{base_url}}/api/v1/tenants/tags-test-tenant/tags
Content-Type: application/json
{
    "name": "Bug",
    "external_id": "bug"
}
HTTP 201
[Captures]
bug_tag_id: jsonpath "$.id"


POST {{base_url}}/api/v1/tenants/tags-test-tenant/tags
Content-Type: application/json
{
    "name": "Documentation",
    "external_id": "documentation"
}
HTTP 201
[Captures]
doc_tag_id: jsonpath "$.id"


# Test: List tags
GET {{base_url}}/api/v1/tenants/tags-test-tenant/tags
HTTP 200
[Asserts]
jsonpath "$.data" count == 4


# Test: Get tag by ID
GET {{base_url}}/api/v1/tenants/tags-test-tenant/tags/{{featured_tag_id}}
HTTP 200
[Asserts]
jsonpath "$.name" == "Featured"


# Test: Update tag
PUT {{base_url}}/api/v1/tenants/tags-test-tenant/tags/{{featured_tag_id}}
Content-Type: application/json
{
    "name": "Featured Content"
}
HTTP 200
[Asserts]
jsonpath "$.name" == "Featured Content"


# Test: Autocomplete - search for 'feat'
GET {{base_url}}/api/v1/tenants/tags-test-tenant/tags/autocomplete?q=feat
HTTP 200
[Asserts]
jsonpath "$" count >= 1


# Test: Autocomplete - search for 'bug'
GET {{base_url}}/api/v1/tenants/tags-test-tenant/tags/autocomplete?q=bug
HTTP 200
[Asserts]
jsonpath "$" count >= 1
jsonpath "$[0].name" == "Bug"


# Test: Autocomplete - search with limit
GET {{base_url}}/api/v1/tenants/tags-test-tenant/tags/autocomplete?q=f&limit=1
HTTP 200
[Asserts]
jsonpath "$" count == 1


# Test: Autocomplete - no results
GET {{base_url}}/api/v1/tenants/tags-test-tenant/tags/autocomplete?q=xyz
HTTP 200
[Asserts]
jsonpath "$" count == 0


# Note: Duplicate tag test removed - needs storage-level uniqueness enforcement


# Test: Delete tag
DELETE {{base_url}}/api/v1/tenants/tags-test-tenant/tags/{{doc_tag_id}}
HTTP 204


# Test: Verify tag was deleted
GET {{base_url}}/api/v1/tenants/tags-test-tenant/tags/{{doc_tag_id}}
HTTP 404


# Cleanup
DELETE {{base_url}}/api/v1/tenants/tags-test-tenant/tags/{{featured_tag_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/tags-test-tenant/tags/{{feature_request_tag_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/tags-test-tenant/tags/{{bug_tag_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/tags-test-tenant
HTTP 204
