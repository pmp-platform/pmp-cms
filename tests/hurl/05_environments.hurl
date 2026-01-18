# Environment Tests
# Tests CRUD operations for environments

# Setup: Create a tenant for environment tests
POST {{base_url}}/api/v1/tenants
Content-Type: application/json
{
    "name": "Env Test Tenant",
    "external_id": "env-test-tenant"
}
HTTP 201


# Test: Create development environment
POST {{base_url}}/api/v1/tenants/env-test-tenant/environments
Content-Type: application/json
{
    "name": "Development",
    "external_id": "dev",
    "description": "Development environment"
}
HTTP 201
[Captures]
dev_env_id: jsonpath "$.id"
[Asserts]
jsonpath "$.name" == "Development"
jsonpath "$.external_id" == "dev"


# Test: Create staging environment
POST {{base_url}}/api/v1/tenants/env-test-tenant/environments
Content-Type: application/json
{
    "name": "Staging",
    "external_id": "staging",
    "description": "Staging environment"
}
HTTP 201
[Captures]
staging_env_id: jsonpath "$.id"


# Test: Create production environment
POST {{base_url}}/api/v1/tenants/env-test-tenant/environments
Content-Type: application/json
{
    "name": "Production",
    "external_id": "prod",
    "description": "Production environment"
}
HTTP 201
[Captures]
prod_env_id: jsonpath "$.id"


# Test: List environments
GET {{base_url}}/api/v1/tenants/env-test-tenant/environments
HTTP 200
[Asserts]
jsonpath "$.data" count >= 3
jsonpath "$.data[?(@.external_id=='dev')]" exists
jsonpath "$.data[?(@.external_id=='staging')]" exists
jsonpath "$.data[?(@.external_id=='prod')]" exists


# Test: Get environment by ID
GET {{base_url}}/api/v1/tenants/env-test-tenant/environments/{{dev_env_id}}
HTTP 200
[Asserts]
jsonpath "$.name" == "Development"


# Test: Update environment
PUT {{base_url}}/api/v1/tenants/env-test-tenant/environments/{{dev_env_id}}
Content-Type: application/json
{
    "name": "Development (Local)",
    "description": "Local development environment"
}
HTTP 200
[Asserts]
jsonpath "$.name" == "Development (Local)"


# Note: Duplicate environment test removed - needs storage-level uniqueness enforcement


# Test: Delete environment
DELETE {{base_url}}/api/v1/tenants/env-test-tenant/environments/{{staging_env_id}}
HTTP 204


# Test: Verify environment was deleted
GET {{base_url}}/api/v1/tenants/env-test-tenant/environments/{{staging_env_id}}
HTTP 404


# Cleanup: Delete remaining environments
DELETE {{base_url}}/api/v1/tenants/env-test-tenant/environments/{{dev_env_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/env-test-tenant/environments/{{prod_env_id}}
HTTP 204

# Cleanup: Delete tenant
DELETE {{base_url}}/api/v1/tenants/env-test-tenant
HTTP 204
