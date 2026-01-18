# Attachments Tests
# Tests attachment types and attachment CRUD operations including file upload/download

# Setup: Create tenant
POST {{base_url}}/api/v1/tenants
Content-Type: application/json
{
    "name": "Attachments Test Tenant",
    "external_id": "att-test-tenant"
}
HTTP 201


# ==================== ATTACHMENT TYPES ====================

# Test: Create attachment type for images
POST {{base_url}}/api/v1/tenants/att-test-tenant/attachment-types
Content-Type: application/json
{
    "name": "Images",
    "external_id": "images",
    "allowed_mime_types": ["image/jpeg", "image/png", "image/gif", "image/webp"],
    "max_file_size": 10485760,
    "description": "Image attachments"
}
HTTP 201
[Captures]
image_type_id: jsonpath "$.id"
[Asserts]
jsonpath "$.name" == "Images"
jsonpath "$.allowed_mime_types" count == 4
jsonpath "$.max_file_size" == 10485760


# Test: Create attachment type for documents
POST {{base_url}}/api/v1/tenants/att-test-tenant/attachment-types
Content-Type: application/json
{
    "name": "Documents",
    "external_id": "documents",
    "allowed_mime_types": ["application/pdf", "application/msword", "text/plain"],
    "max_file_size": 52428800,
    "description": "Document attachments"
}
HTTP 201
[Captures]
doc_type_id: jsonpath "$.id"


# Test: Create attachment type for text files (for easier upload testing)
POST {{base_url}}/api/v1/tenants/att-test-tenant/attachment-types
Content-Type: application/json
{
    "name": "Text Files",
    "external_id": "text-files",
    "allowed_mime_types": ["text/plain", "text/csv", "application/json"],
    "max_file_size": 1048576,
    "description": "Text file attachments"
}
HTTP 201
[Captures]
text_type_id: jsonpath "$.id"


# Test: List attachment types (at least the 3 we created)
GET {{base_url}}/api/v1/tenants/att-test-tenant/attachment-types
HTTP 200
[Asserts]
jsonpath "$.data" count >= 3


# Test: Get attachment type by ID
GET {{base_url}}/api/v1/tenants/att-test-tenant/attachment-types/{{image_type_id}}
HTTP 200
[Asserts]
jsonpath "$.name" == "Images"


# Test: Update attachment type
PUT {{base_url}}/api/v1/tenants/att-test-tenant/attachment-types/{{image_type_id}}
Content-Type: application/json
{
    "name": "Image Files",
    "allowed_mime_types": ["image/jpeg", "image/png", "image/gif", "image/webp", "image/svg+xml"],
    "max_file_size": 20971520
}
HTTP 200
[Asserts]
jsonpath "$.name" == "Image Files"
jsonpath "$.allowed_mime_types" count == 5


# ==================== FILE UPLOAD/DOWNLOAD ====================

# Test: Upload a text file
POST {{base_url}}/api/v1/tenants/att-test-tenant/attachments/upload/{{text_type_id}}
[MultipartFormData]
file: file,fixtures/test.txt; text/plain
HTTP 200
[Captures]
attachment_id: jsonpath "$.id"
[Asserts]
jsonpath "$.filename" contains "test.txt"
jsonpath "$.mime_type" == "text/plain"
jsonpath "$.size" > 0


# Test: Get attachment metadata
GET {{base_url}}/api/v1/tenants/att-test-tenant/attachments/{{attachment_id}}
HTTP 200
[Asserts]
jsonpath "$.id" == "{{attachment_id}}"
jsonpath "$.filename" contains "test.txt"
jsonpath "$.mime_type" == "text/plain"
jsonpath "$.download_url" isString


# Test: Download the uploaded file
GET {{base_url}}/api/v1/tenants/att-test-tenant/attachments/{{attachment_id}}/download
HTTP 200
[Asserts]
header "Content-Type" == "text/plain"
header "Content-Disposition" contains "attachment"
header "Content-Disposition" contains "test.txt"
body contains "test file"


# Test: List attachments
GET {{base_url}}/api/v1/tenants/att-test-tenant/attachments
HTTP 200
[Asserts]
jsonpath "$.data" count >= 1
jsonpath "$.data[0].filename" contains "test.txt"


# Test: Filter attachments by type
GET {{base_url}}/api/v1/tenants/att-test-tenant/attachments?attachment_type_id={{text_type_id}}
HTTP 200
[Asserts]
jsonpath "$.data" count == 1


# Test: Filter by different type returns empty
GET {{base_url}}/api/v1/tenants/att-test-tenant/attachments?attachment_type_id={{image_type_id}}
HTTP 200
[Asserts]
jsonpath "$.data" count == 0


# Test: Update attachment metadata
PUT {{base_url}}/api/v1/tenants/att-test-tenant/attachments/{{attachment_id}}
Content-Type: application/json
{
    "external_id": "my-test-file",
    "metadata": {
        "description": "A test file for integration testing",
        "author": "Test Suite"
    }
}
HTTP 200
[Asserts]
jsonpath "$.external_id" == "my-test-file"
jsonpath "$.metadata.description" == "A test file for integration testing"
jsonpath "$.metadata.author" == "Test Suite"


# ==================== UPLOAD VALIDATION ====================

# Test: Upload with invalid MIME type should fail
POST {{base_url}}/api/v1/tenants/att-test-tenant/attachments/upload/{{image_type_id}}
[MultipartFormData]
file: file,fixtures/test.txt; text/plain
HTTP 400


# Test: Upload a JSON file to text type
POST {{base_url}}/api/v1/tenants/att-test-tenant/attachments/upload/{{text_type_id}}
[MultipartFormData]
file: file,fixtures/test.json; application/json
HTTP 200
[Captures]
json_attachment_id: jsonpath "$.id"
[Asserts]
jsonpath "$.filename" contains "test.json"
jsonpath "$.mime_type" == "application/json"


# Test: Download the JSON file
GET {{base_url}}/api/v1/tenants/att-test-tenant/attachments/{{json_attachment_id}}/download
HTTP 200
[Asserts]
header "Content-Type" == "application/json"
jsonpath "$.test" == "data"


# ==================== DELETION ====================

# Test: Delete attachment
DELETE {{base_url}}/api/v1/tenants/att-test-tenant/attachments/{{attachment_id}}
HTTP 204


# Verify attachment was deleted
GET {{base_url}}/api/v1/tenants/att-test-tenant/attachments/{{attachment_id}}
HTTP 404


# Verify file download also returns 404
GET {{base_url}}/api/v1/tenants/att-test-tenant/attachments/{{attachment_id}}/download
HTTP 404


# Delete the JSON attachment
DELETE {{base_url}}/api/v1/tenants/att-test-tenant/attachments/{{json_attachment_id}}
HTTP 204


# ==================== CLEANUP ====================

# Delete attachment types
DELETE {{base_url}}/api/v1/tenants/att-test-tenant/attachment-types/{{image_type_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/att-test-tenant/attachment-types/{{doc_type_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/att-test-tenant/attachment-types/{{text_type_id}}
HTTP 204

# Delete tenant
DELETE {{base_url}}/api/v1/tenants/att-test-tenant
HTTP 204
