# File Upload Edge Cases Tests
# Tests various edge cases for file upload functionality

# Setup: Create tenant
POST {{base_url}}/api/v1/tenants
Content-Type: application/json
{
    "name": "File Upload Test Tenant",
    "external_id": "file-test-tenant"
}
HTTP 201


# Setup: Create attachment types with various restrictions
POST {{base_url}}/api/v1/tenants/file-test-tenant/attachment-types
Content-Type: application/json
{
    "name": "Small Text Files",
    "external_id": "small-text",
    "allowed_mime_types": ["text/plain"],
    "max_file_size": 100,
    "description": "Very small text files only"
}
HTTP 201
[Captures]
small_text_type_id: jsonpath "$.id"


POST {{base_url}}/api/v1/tenants/file-test-tenant/attachment-types
Content-Type: application/json
{
    "name": "Any Text",
    "external_id": "any-text",
    "allowed_mime_types": ["text/plain", "text/csv", "application/json"],
    "max_file_size": 10485760,
    "description": "Any text-based files"
}
HTTP 201
[Captures]
any_text_type_id: jsonpath "$.id"


POST {{base_url}}/api/v1/tenants/file-test-tenant/attachment-types
Content-Type: application/json
{
    "name": "Images Only",
    "external_id": "images-only",
    "allowed_mime_types": ["image/jpeg", "image/png", "image/gif"],
    "max_file_size": 5242880,
    "description": "Image files only"
}
HTTP 201
[Captures]
images_type_id: jsonpath "$.id"


# ==================== MIME TYPE VALIDATION ====================

# Test: Upload text file to image-only type should fail
POST {{base_url}}/api/v1/tenants/file-test-tenant/attachments/upload/{{images_type_id}}
[MultipartFormData]
file: file,fixtures/test.txt; text/plain
HTTP 422


# Test: Upload JSON to text type should succeed
POST {{base_url}}/api/v1/tenants/file-test-tenant/attachments/upload/{{any_text_type_id}}
[MultipartFormData]
file: file,fixtures/test.json; application/json
HTTP 200
[Captures]
json_attachment_id: jsonpath "$.id"
[Asserts]
jsonpath "$.mime_type" == "application/json"


# ==================== FILE SIZE VALIDATION ====================

# Test: Upload file larger than max size should fail
# Note: large-test.txt is larger than 100 bytes limit for small-text type
POST {{base_url}}/api/v1/tenants/file-test-tenant/attachments/upload/{{small_text_type_id}}
[MultipartFormData]
file: file,fixtures/large-test.txt; text/plain
HTTP 422


# ==================== EMPTY FILE HANDLING ====================

# Test: Upload empty file
POST {{base_url}}/api/v1/tenants/file-test-tenant/attachments/upload/{{any_text_type_id}}
[MultipartFormData]
file: file,fixtures/empty.txt; text/plain
HTTP 200
[Captures]
empty_attachment_id: jsonpath "$.id"
[Asserts]
jsonpath "$.size" == 0


# Test: Download empty file
GET {{base_url}}/api/v1/tenants/file-test-tenant/attachments/{{empty_attachment_id}}/download
HTTP 200
[Asserts]
header "Content-Length" == "0"


# ==================== LONG FILENAME ====================

# Test: Upload file with a long filename
POST {{base_url}}/api/v1/tenants/file-test-tenant/attachments/upload/{{any_text_type_id}}
[MultipartFormData]
file: file,fixtures/very-long-filename-for-testing-purposes.txt; text/plain
HTTP 200
[Captures]
special_attachment_id: jsonpath "$.id"
[Asserts]
jsonpath "$.filename" isString


# ==================== ATTACHMENT METADATA ====================

# Test: Update attachment with external_id
PUT {{base_url}}/api/v1/tenants/file-test-tenant/attachments/{{json_attachment_id}}
Content-Type: application/json
{
    "external_id": "my-json-file",
    "metadata": {
        "category": "data",
        "version": "1.0"
    }
}
HTTP 200
[Asserts]
jsonpath "$.external_id" == "my-json-file"
jsonpath "$.metadata.category" == "data"


# Test: Get attachment by external_id
GET {{base_url}}/api/v1/tenants/file-test-tenant/attachments?external_id=my-json-file
HTTP 200
[Asserts]
jsonpath "$.data" count >= 1


# ==================== UPLOAD TO NON-EXISTENT TYPE ====================

# Test: Upload to non-existent attachment type
POST {{base_url}}/api/v1/tenants/file-test-tenant/attachments/upload/99999999-9999-9999-9999-999999999999
[MultipartFormData]
file: file,fixtures/test.txt; text/plain
HTTP 404


# ==================== DUPLICATE UPLOADS ====================

# Test: Upload same file twice should create two attachments
POST {{base_url}}/api/v1/tenants/file-test-tenant/attachments/upload/{{any_text_type_id}}
[MultipartFormData]
file: file,fixtures/test.txt; text/plain
HTTP 200
[Captures]
dup1_attachment_id: jsonpath "$.id"


POST {{base_url}}/api/v1/tenants/file-test-tenant/attachments/upload/{{any_text_type_id}}
[MultipartFormData]
file: file,fixtures/test.txt; text/plain
HTTP 200
[Captures]
dup2_attachment_id: jsonpath "$.id"


# Verify they are different attachments
GET {{base_url}}/api/v1/tenants/file-test-tenant/attachments/{{dup1_attachment_id}}
HTTP 200

GET {{base_url}}/api/v1/tenants/file-test-tenant/attachments/{{dup2_attachment_id}}
HTTP 200


# ==================== MIME TYPE FILTERING ====================

# Test: Filter attachments by mime_type (text/plain)
GET {{base_url}}/api/v1/tenants/file-test-tenant/attachments?mime_type=text/plain
HTTP 200
[Asserts]
jsonpath "$.data" count >= 1

# Test: Filter attachments by mime_type (application/json)
GET {{base_url}}/api/v1/tenants/file-test-tenant/attachments?mime_type=application/json
HTTP 200
[Asserts]
jsonpath "$.data" count >= 1

# Test: Filter attachments by non-existent mime_type
GET {{base_url}}/api/v1/tenants/file-test-tenant/attachments?mime_type=video/mp4
HTTP 200
[Asserts]
jsonpath "$.data" count == 0

# Test: Filter by attachment_type_id
GET {{base_url}}/api/v1/tenants/file-test-tenant/attachments?attachment_type_id={{any_text_type_id}}
HTTP 200
[Asserts]
jsonpath "$.data" count >= 1


# ==================== CLEANUP ====================

DELETE {{base_url}}/api/v1/tenants/file-test-tenant/attachments/{{json_attachment_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/file-test-tenant/attachments/{{empty_attachment_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/file-test-tenant/attachments/{{special_attachment_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/file-test-tenant/attachments/{{dup1_attachment_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/file-test-tenant/attachments/{{dup2_attachment_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/file-test-tenant/attachment-types/{{small_text_type_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/file-test-tenant/attachment-types/{{any_text_type_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/file-test-tenant/attachment-types/{{images_type_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/file-test-tenant
HTTP 204
