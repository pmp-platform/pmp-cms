# Health Check Tests
# Tests the basic health, storage, and cache system endpoints

# ==================== HEALTH ====================

# Test: Health endpoint returns OK
GET {{base_url}}/api/v1/health
HTTP 200
[Asserts]
jsonpath "$.status" == "ok"


# ==================== STORAGE ENDPOINTS ====================

# Test: Storage list endpoint
GET {{base_url}}/api/v1/storages
HTTP 200
[Captures]
default_storage_id: jsonpath "$.default_storage"
[Asserts]
jsonpath "$.storages" isCollection
jsonpath "$.default_storage" isString


# Test: Storage health endpoint
GET {{base_url}}/api/v1/storages/health
HTTP 200
[Asserts]
jsonpath "$.all_healthy" isBoolean
jsonpath "$.storages" isCollection


# Test: Get individual storage by ID
GET {{base_url}}/api/v1/storages/{{default_storage_id}}
HTTP 200
[Asserts]
jsonpath "$.id" == "{{default_storage_id}}"
jsonpath "$.storage_type" isString
jsonpath "$.healthy" isBoolean


# Test: Get non-existent storage returns 404
GET {{base_url}}/api/v1/storages/non-existent-storage-id
HTTP 404


# ==================== CACHE ENDPOINTS ====================

# Test: Cache list endpoint
GET {{base_url}}/api/v1/caches
HTTP 200
[Captures]
default_cache_id: jsonpath "$.default_cache"
[Asserts]
jsonpath "$.caches" isCollection


# Test: Cache health endpoint
GET {{base_url}}/api/v1/caches/health
HTTP 200
[Asserts]
jsonpath "$.all_healthy" isBoolean
jsonpath "$.caches" isCollection


# Test: Get all cache statistics
GET {{base_url}}/api/v1/caches/stats
HTTP 200
[Asserts]
jsonpath "$.caches" isCollection


# Test: Get individual cache by ID
GET {{base_url}}/api/v1/caches/{{default_cache_id}}
HTTP 200
[Asserts]
jsonpath "$.id" == "{{default_cache_id}}"
jsonpath "$.cache_type" isString
jsonpath "$.healthy" isBoolean
jsonpath "$.is_default" == true


# Test: Get individual cache statistics
GET {{base_url}}/api/v1/caches/{{default_cache_id}}/stats
HTTP 200
[Asserts]
jsonpath "$.id" == "{{default_cache_id}}"
jsonpath "$.hits" isInteger
jsonpath "$.misses" isInteger
jsonpath "$.hit_rate" isFloat
jsonpath "$.entries" isInteger


# Test: Get non-existent cache returns 404
GET {{base_url}}/api/v1/caches/non-existent-cache-id
HTTP 404


# Test: Clear all caches
POST {{base_url}}/api/v1/caches/clear
Content-Type: application/json
{}
HTTP 200
[Asserts]
jsonpath "$.success" == true
jsonpath "$.message" contains "Cleared"


# Test: Clear specific cache by ID
POST {{base_url}}/api/v1/caches/clear
Content-Type: application/json
{
    "cache_id": "{{default_cache_id}}"
}
HTTP 200
[Asserts]
jsonpath "$.success" == true
jsonpath "$.message" contains "{{default_cache_id}}"


# Test: Clear cache with pattern
POST {{base_url}}/api/v1/caches/clear
Content-Type: application/json
{
    "cache_id": "{{default_cache_id}}",
    "pattern": "test:*"
}
HTTP 200
[Asserts]
jsonpath "$.success" == true


# Test: Clear non-existent cache returns 404
POST {{base_url}}/api/v1/caches/clear
Content-Type: application/json
{
    "cache_id": "non-existent-cache"
}
HTTP 404


# ==================== OPENAPI DOCUMENTATION ====================

# Test: OpenAPI JSON spec is accessible
GET {{base_url}}/api-docs/openapi.json
HTTP 200
[Asserts]
jsonpath "$.openapi" startsWith "3."
jsonpath "$.info.title" isString
jsonpath "$.paths" isCollection


# Test: Swagger UI is accessible
GET {{base_url}}/swagger-ui/
HTTP 200
