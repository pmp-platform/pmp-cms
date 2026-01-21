# CDN Integration Tests
# Tests for CDN cache invalidation and management

# ===========================================
# Setup: Create tenant and user for CDN tests
# ===========================================

POST {{base_url}}/api/v1/tenants
Content-Type: application/json
{
    "name": "CDN Test Tenant",
    "external_id": "cdn-test-tenant"
}
HTTP 201
[Captures]
cdn_tenant_id: jsonpath "$.id"


# Setup: Initialize default roles
POST {{base_url}}/api/v1/tenants/cdn-test-tenant/roles/initialize-defaults
HTTP 200


# Setup: Get admin role ID
GET {{base_url}}/api/v1/tenants/cdn-test-tenant/roles
HTTP 200
[Captures]
admin_role_id: jsonpath "$.data[?(@.external_id=='admin')].id" nth 0


# Setup: Create admin user
POST {{base_url}}/api/v1/tenants/cdn-test-tenant/users
Content-Type: application/json
{
    "email": "admin@cdn-test.local",
    "password": "Password123",
    "name": "CDN Admin",
    "external_id": "cdn-admin",
    "role_ids": ["{{admin_role_id}}"]
}
HTTP 201


# Authenticate
POST {{base_url}}/api/auth/login
Content-Type: application/json
{
    "tenant": "cdn-test-tenant",
    "email": "admin@cdn-test.local",
    "password": "Password123"
}
HTTP 200
[Captures]
token: jsonpath "$.access_token"


# ===========================================
# Test: CDN cache invalidation
# ===========================================

POST {{base_url}}/api/v1/cdn/invalidate
Authorization: Bearer {{token}}
Content-Type: application/json
{
    "keys": ["tenant:cdn-test-tenant", "entities:all"],
    "clear_internal": true
}
HTTP 200
[Asserts]
jsonpath "$.invalidated_keys" isCollection
jsonpath "$.invalidated_keys[0]" == "tenant:cdn-test-tenant"
jsonpath "$.invalidated_keys[1]" == "entities:all"
jsonpath "$.surrogate_key" == "tenant:cdn-test-tenant entities:all"
jsonpath "$.cache_tag" == "tenant:cdn-test-tenant,entities:all"
jsonpath "$.internal_entries_cleared" isInteger


# ===========================================
# Test: CDN batch invalidation
# ===========================================

POST {{base_url}}/api/v1/cdn/batch-invalidate
Authorization: Bearer {{token}}
Content-Type: application/json
{
    "tenant": "cdn-test-tenant",
    "resources": ["entities", "categories"]
}
HTTP 200
[Asserts]
jsonpath "$.invalidated_keys" isCollection
jsonpath "$.invalidated_keys" contains "tenant:cdn-test-tenant"
jsonpath "$.invalidated_keys" contains "entities:all"
jsonpath "$.invalidated_keys" contains "categories:all"


# ===========================================
# Test: CDN batch invalidation with specific IDs
# ===========================================

POST {{base_url}}/api/v1/cdn/batch-invalidate
Authorization: Bearer {{token}}
Content-Type: application/json
{
    "tenant": "cdn-test-tenant",
    "resources": ["entities"],
    "resource_ids": ["550e8400-e29b-41d4-a716-446655440000", "550e8400-e29b-41d4-a716-446655440001"]
}
HTTP 200
[Asserts]
jsonpath "$.invalidated_keys" isCollection
jsonpath "$.invalidated_keys" contains "tenant:cdn-test-tenant"
jsonpath "$.invalidated_keys" contains "entities:550e8400-e29b-41d4-a716-446655440000"
jsonpath "$.invalidated_keys" contains "entities:550e8400-e29b-41d4-a716-446655440001"


# ===========================================
# Test: CDN invalidation without clearing internal cache
# ===========================================

POST {{base_url}}/api/v1/cdn/invalidate
Authorization: Bearer {{token}}
Content-Type: application/json
{
    "keys": ["tenant:cdn-test-tenant"],
    "clear_internal": false
}
HTTP 200
[Asserts]
jsonpath "$.internal_entries_cleared" == 0


# ===========================================
# Test: CDN invalidation requires authentication
# ===========================================

POST {{base_url}}/api/v1/cdn/invalidate
Content-Type: application/json
{
    "keys": ["tenant:cdn-test-tenant"]
}
HTTP 401


# ===========================================
# Test: CDN headers on public endpoints
# ===========================================

# Create public environment first
POST {{base_url}}/api/v1/tenants/cdn-test-tenant/environments
Authorization: Bearer {{token}}
Content-Type: application/json
{
    "name": "CDN Test Env",
    "external_id": "cdn-test-env",
    "is_public": true
}
HTTP 201
[Captures]
env_id: jsonpath "$.id"


# Check CDN headers on public list
GET {{base_url}}/api/v1/public/tenants/cdn-test-tenant/entities
HTTP 200
[Asserts]
header "Surrogate-Key" contains "tenant:cdn-test-tenant"
header "Surrogate-Key" contains "entities:all"
header "Cache-Tag" contains "tenant:cdn-test-tenant"
header "Cache-Tag" contains "entities:all"
header "CDN-Cache-Control" contains "public"
header "CDN-Cache-Control" contains "stale-while-revalidate"
header "CDN-Cache-Control" contains "stale-if-error"


# ===========================================
# Cleanup
# ===========================================

DELETE {{base_url}}/api/v1/tenants/cdn-test-tenant/environments/{{env_id}}
Authorization: Bearer {{token}}
HTTP 204


DELETE {{base_url}}/api/v1/tenants/cdn-test-tenant
HTTP 204
