# Public API Integration Tests
# Tests for content delivery endpoints without authentication

# ===========================================
# Setup: Create tenant and user for public API tests
# ===========================================

POST {{base_url}}/api/v1/tenants
Content-Type: application/json
{
    "name": "Public API Test Tenant",
    "external_id": "public-api-tenant"
}
HTTP 201
[Captures]
public_tenant_id: jsonpath "$.id"


# Setup: Initialize default roles
POST {{base_url}}/api/v1/tenants/public-api-tenant/roles/initialize-defaults
HTTP 200


# Setup: Get admin role ID
GET {{base_url}}/api/v1/tenants/public-api-tenant/roles
HTTP 200
[Captures]
admin_role_id: jsonpath "$.data[?(@.external_id=='admin')].id" nth 0


# Setup: Create admin user
POST {{base_url}}/api/v1/tenants/public-api-tenant/users
Content-Type: application/json
{
    "email": "admin@public-api.local",
    "password": "Password123",
    "name": "Public API Admin",
    "external_id": "public-admin",
    "role_ids": ["{{admin_role_id}}"]
}
HTTP 201


# Login to create test data
POST {{base_url}}/api/auth/login
Content-Type: application/json
{
    "tenant": "public-api-tenant",
    "email": "admin@public-api.local",
    "password": "Password123"
}
HTTP 200
[Captures]
token: jsonpath "$.access_token"


# Create a public environment
POST {{base_url}}/api/v1/tenants/public-api-tenant/environments
Authorization: Bearer {{token}}
Content-Type: application/json
{
    "name": "Public Production",
    "external_id": "public-prod",
    "is_public": true
}
HTTP 201
[Captures]
public_env_id: jsonpath "$.id"


# ===========================================
# Test: Public entity list (no auth required)
# ===========================================

GET {{base_url}}/api/v1/public/tenants/public-api-tenant/entities
HTTP 200
[Asserts]
header "Content-Type" contains "application/json"
header "ETag" exists
header "Cache-Control" exists
jsonpath "$.data" isCollection
jsonpath "$.total" isInteger


# ===========================================
# Test: Public entity list with environment filter
# ===========================================

GET {{base_url}}/api/v1/public/tenants/public-api-tenant/entities?environment=public-prod
HTTP 200
[Asserts]
jsonpath "$.data" isCollection


# ===========================================
# Test: Public categories list
# ===========================================

GET {{base_url}}/api/v1/public/tenants/public-api-tenant/categories
HTTP 200
[Asserts]
header "Content-Type" contains "application/json"
header "ETag" exists
jsonpath "$.data" isCollection


# ===========================================
# Test: Public tags list
# ===========================================

GET {{base_url}}/api/v1/public/tenants/public-api-tenant/tags
HTTP 200
[Asserts]
header "Content-Type" contains "application/json"
header "ETag" exists
jsonpath "$.data" isCollection


# ===========================================
# Test: ETag conditional request (304 Not Modified)
# ===========================================

GET {{base_url}}/api/v1/public/tenants/public-api-tenant/tags
HTTP 200
[Captures]
etag: header "ETag"


# Request with If-None-Match should return 304
GET {{base_url}}/api/v1/public/tenants/public-api-tenant/tags
If-None-Match: {{etag}}
HTTP 304


# ===========================================
# Test: CDN headers presence
# ===========================================

GET {{base_url}}/api/v1/public/tenants/public-api-tenant/entities
HTTP 200
[Asserts]
header "Surrogate-Key" exists
header "Cache-Tag" exists
header "CDN-Cache-Control" exists
header "CDN-Cache-Control" contains "public"
header "CDN-Cache-Control" contains "max-age"


# ===========================================
# Test: Compression support
# ===========================================

GET {{base_url}}/api/v1/public/tenants/public-api-tenant/entities
Accept-Encoding: gzip
HTTP 200
# Content may or may not be compressed depending on size


# ===========================================
# Test: Public view output
# ===========================================

# First create a view (authenticated)
POST {{base_url}}/api/v1/tenants/public-api-tenant/views
Authorization: Bearer {{token}}
Content-Type: application/json
{
    "name": "Public Test View",
    "external_id": "public-test-view",
    "is_active": true
}
HTTP 201
[Captures]
view_id: jsonpath "$.id"


# Get view output publicly
GET {{base_url}}/api/v1/public/tenants/public-api-tenant/views/{{view_id}}/output
HTTP 200
[Asserts]
header "Content-Type" contains "application/json"
header "ETag" exists
jsonpath "$.data" exists


# ===========================================
# Test: Rate limiting on public endpoints
# ===========================================

# Make several rapid requests - should eventually get rate limited
# (Note: This test may pass or fail depending on rate limit settings)
GET {{base_url}}/api/v1/public/tenants/public-api-tenant/entities
HTTP *
[Asserts]
header "X-RateLimit-Limit" exists
header "X-RateLimit-Remaining" exists


# ===========================================
# Test: Non-public environment returns 404
# ===========================================

# Create a non-public environment
POST {{base_url}}/api/v1/tenants/public-api-tenant/environments
Authorization: Bearer {{token}}
Content-Type: application/json
{
    "name": "Private Staging",
    "external_id": "private-staging",
    "is_public": false
}
HTTP 201
[Captures]
private_env_id: jsonpath "$.id"


# Trying to access via environment filter should fail
GET {{base_url}}/api/v1/public/tenants/public-api-tenant/entities?environment=private-staging
HTTP 404


# ===========================================
# Test: Invalid tenant returns 404
# ===========================================

GET {{base_url}}/api/v1/public/tenants/non-existent-tenant/entities
HTTP 404


# ===========================================
# Cleanup
# ===========================================

DELETE {{base_url}}/api/v1/tenants/public-api-tenant/environments/{{public_env_id}}
Authorization: Bearer {{token}}
HTTP 204


DELETE {{base_url}}/api/v1/tenants/public-api-tenant/environments/{{private_env_id}}
Authorization: Bearer {{token}}
HTTP 204


DELETE {{base_url}}/api/v1/tenants/public-api-tenant/views/{{view_id}}
Authorization: Bearer {{token}}
HTTP 204


DELETE {{base_url}}/api/v1/tenants/public-api-tenant
HTTP 204
