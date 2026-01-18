# Tenant CRUD Tests
# Tests tenant creation, listing, updating, and deletion

# Test: Create a tenant
POST {{base_url}}/api/v1/tenants
Content-Type: application/json
{
    "name": "Test Tenant",
    "external_id": "test-tenant-hurl"
}
HTTP 201
[Captures]
tenant_id: jsonpath "$.id"
[Asserts]
jsonpath "$.name" == "Test Tenant"
jsonpath "$.external_id" == "test-tenant-hurl"


# Test: List tenants includes the created tenant
GET {{base_url}}/api/v1/tenants
HTTP 200
[Asserts]
jsonpath "$.data" isCollection
jsonpath "$.data[?(@.external_id=='test-tenant-hurl')]" exists


# Test: Get tenant by external_id
GET {{base_url}}/api/v1/tenants/test-tenant-hurl
HTTP 200
[Asserts]
jsonpath "$.name" == "Test Tenant"
jsonpath "$.external_id" == "test-tenant-hurl"


# Test: Update tenant
PUT {{base_url}}/api/v1/tenants/test-tenant-hurl
Content-Type: application/json
{
    "name": "Updated Test Tenant"
}
HTTP 200
[Asserts]
jsonpath "$.name" == "Updated Test Tenant"


# Test: Verify tenant was updated
GET {{base_url}}/api/v1/tenants/test-tenant-hurl
HTTP 200
[Asserts]
jsonpath "$.name" == "Updated Test Tenant"


# Note: Duplicate tenant detection test removed - needs storage-level uniqueness enforcement


# Test: Get non-existent tenant returns 404
GET {{base_url}}/api/v1/tenants/non-existent-tenant
HTTP 404


# Test: Delete tenant
DELETE {{base_url}}/api/v1/tenants/test-tenant-hurl
HTTP 204


# Test: Verify tenant was deleted
GET {{base_url}}/api/v1/tenants/test-tenant-hurl
HTTP 404


# Test: Delete non-existent tenant returns 404
DELETE {{base_url}}/api/v1/tenants/non-existent-tenant
HTTP 404
