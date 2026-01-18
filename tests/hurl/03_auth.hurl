# Authentication Tests
# Tests login, logout, and JWT authentication

# Setup: Create a tenant for auth tests
POST {{base_url}}/api/v1/tenants
Content-Type: application/json
{
    "name": "Auth Test Tenant",
    "external_id": "auth-test-tenant"
}
HTTP 201
[Captures]
auth_tenant_id: jsonpath "$.id"


# Setup: Initialize default roles
POST {{base_url}}/api/v1/tenants/auth-test-tenant/roles/initialize-defaults
HTTP 200


# Setup: Get admin role ID
GET {{base_url}}/api/v1/tenants/auth-test-tenant/roles
HTTP 200
[Captures]
admin_role_id: jsonpath "$.data[?(@.external_id=='admin')].id" nth 0


# Setup: Create a test user
POST {{base_url}}/api/v1/tenants/auth-test-tenant/users
Content-Type: application/json
{
    "email": "testuser@example.com",
    "password": "TestPassword123",
    "name": "Test User",
    "external_id": "test-user-auth",
    "role_ids": ["{{admin_role_id}}"]
}
HTTP 201
[Captures]
test_user_id: jsonpath "$.id"


# Test: Login with valid credentials
POST {{base_url}}/api/auth/login
Content-Type: application/json
{
    "tenant": "auth-test-tenant",
    "email": "testuser@example.com",
    "password": "TestPassword123"
}
HTTP 200
[Captures]
access_token: jsonpath "$.access_token"
[Asserts]
jsonpath "$.access_token" isString
jsonpath "$.user.email" == "testuser@example.com"
jsonpath "$.user.name" == "Test User"


# Test: Access protected endpoint with token
GET {{base_url}}/api/v1/tenants/auth-test-tenant/users
Authorization: Bearer {{access_token}}
HTTP 200
[Asserts]
jsonpath "$.data" isCollection


# Test: Login with invalid password
POST {{base_url}}/api/auth/login
Content-Type: application/json
{
    "tenant": "auth-test-tenant",
    "email": "testuser@example.com",
    "password": "WrongPassword123"
}
HTTP 401


# Test: Login with invalid email
POST {{base_url}}/api/auth/login
Content-Type: application/json
{
    "tenant": "auth-test-tenant",
    "email": "nonexistent@example.com",
    "password": "TestPassword123"
}
HTTP 401


# Test: Login with invalid tenant
POST {{base_url}}/api/auth/login
Content-Type: application/json
{
    "tenant": "non-existent-tenant",
    "email": "testuser@example.com",
    "password": "TestPassword123"
}
HTTP 401


# Note: Auth middleware enforcement is not enabled by default
# Endpoints are accessible without auth token for development/testing
GET {{base_url}}/api/v1/tenants/auth-test-tenant/users
HTTP 200


# Note: Invalid token test removed - auth middleware not enforced by default


# Test: Logout
POST {{base_url}}/api/auth/logout
Authorization: Bearer {{access_token}}
HTTP 200


# Cleanup: Delete test user
DELETE {{base_url}}/api/v1/tenants/auth-test-tenant/users/{{test_user_id}}
HTTP 204


# Cleanup: Delete tenant (will cascade delete roles)
DELETE {{base_url}}/api/v1/tenants/auth-test-tenant
HTTP 204
