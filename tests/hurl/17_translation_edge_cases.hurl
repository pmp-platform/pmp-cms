# Translation Edge Cases Tests
# Tests various edge cases for translation functionality

# Setup: Create tenant
POST {{base_url}}/api/v1/tenants
Content-Type: application/json
{
    "name": "Translation Test Tenant",
    "external_id": "trans-edge-tenant"
}
HTTP 201


# Setup: Create entity type
POST {{base_url}}/api/v1/tenants/trans-edge-tenant/entity-types
Content-Type: application/json
{
    "name": "Article",
    "external_id": "article",
    "schema": {
        "type": "object",
        "properties": {
            "title": { "type": "string" },
            "content": { "type": "string" },
            "summary": { "type": "string" }
        },
        "required": ["title"]
    }
}
HTTP 201
[Captures]
entity_type_id: jsonpath "$.id"


# Setup: Create entity
POST {{base_url}}/api/v1/tenants/trans-edge-tenant/entities
Content-Type: application/json
{
    "entity_type_id": "{{entity_type_id}}",
    "external_id": "test-article",
    "data": {
        "title": "Original Title",
        "content": "Original content in English",
        "summary": "Original summary"
    }
}
HTTP 201
[Captures]
entity_id: jsonpath "$.id"


# ==================== LOCALE VALIDATION ====================

# Test: Create translation with valid ISO 639-1 locale
# Note: Returns 201 for new translation
PUT {{base_url}}/api/v1/tenants/trans-edge-tenant/entities/{{entity_id}}/translations/es
Content-Type: application/json
{
    "data": {
        "title": "Titulo en Espanol",
        "content": "Contenido en espanol",
        "summary": "Resumen en espanol"
    }
}
HTTP 201


# Test: Get Spanish translation
GET {{base_url}}/api/v1/tenants/trans-edge-tenant/entities/{{entity_id}}/translations/es
HTTP 200
[Asserts]
jsonpath "$.data.title" == "Titulo en Espanol"


# Test: Create translation with Portuguese locale
# Note: Only ISO 639-1 codes are supported (e.g., "pt" not "pt-BR")
PUT {{base_url}}/api/v1/tenants/trans-edge-tenant/entities/{{entity_id}}/translations/pt
Content-Type: application/json
{
    "data": {
        "title": "Titulo em Portugues",
        "content": "Conteudo em portugues"
    }
}
HTTP 201


# Test: Get Portuguese translation
GET {{base_url}}/api/v1/tenants/trans-edge-tenant/entities/{{entity_id}}/translations/pt
HTTP 200
[Asserts]
jsonpath "$.data.title" == "Titulo em Portugues"


# Test: Get invalid locale returns validation error
GET {{base_url}}/api/v1/tenants/trans-edge-tenant/entities/{{entity_id}}/translations/zz
HTTP 422


# Test: List all translations for entity
GET {{base_url}}/api/v1/tenants/trans-edge-tenant/entities/{{entity_id}}/translations
HTTP 200
[Asserts]
jsonpath "$" count >= 2


# ==================== PARTIAL TRANSLATIONS ====================

# Test: Create partial translation (only some fields)
PUT {{base_url}}/api/v1/tenants/trans-edge-tenant/entities/{{entity_id}}/translations/fr
Content-Type: application/json
{
    "data": {
        "title": "Titre en Francais"
    }
}
HTTP 201


# Test: Verify partial translation
GET {{base_url}}/api/v1/tenants/trans-edge-tenant/entities/{{entity_id}}/translations/fr
HTTP 200
[Asserts]
jsonpath "$.data.title" == "Titre en Francais"


# ==================== TRANSLATION UPDATE ====================

# Test: Update existing translation
PUT {{base_url}}/api/v1/tenants/trans-edge-tenant/entities/{{entity_id}}/translations/es
Content-Type: application/json
{
    "data": {
        "title": "Titulo Actualizado",
        "content": "Contenido actualizado",
        "summary": "Resumen actualizado"
    }
}
HTTP 200


# Test: Verify update
GET {{base_url}}/api/v1/tenants/trans-edge-tenant/entities/{{entity_id}}/translations/es
HTTP 200
[Asserts]
jsonpath "$.data.title" == "Titulo Actualizado"


# ==================== TRANSLATION DELETION ====================

# Test: Delete translation
DELETE {{base_url}}/api/v1/tenants/trans-edge-tenant/entities/{{entity_id}}/translations/fr
HTTP 204


# Test: Verify deletion
GET {{base_url}}/api/v1/tenants/trans-edge-tenant/entities/{{entity_id}}/translations/fr
HTTP 404


# Test: Delete with invalid locale (validation error)
DELETE {{base_url}}/api/v1/tenants/trans-edge-tenant/entities/{{entity_id}}/translations/zz
HTTP 422


# ==================== ENTITY WITH LOCALE PARAMETER ====================

# Test: Get entity with locale parameter (should return translated data)
GET {{base_url}}/api/v1/tenants/trans-edge-tenant/entities/{{entity_id}}?locale=es
HTTP 200


# Test: Get entity with invalid locale (validation error)
GET {{base_url}}/api/v1/tenants/trans-edge-tenant/entities/{{entity_id}}?locale=zz
HTTP 422


# ==================== CATEGORY TRANSLATIONS ====================

# Setup: Create category
POST {{base_url}}/api/v1/tenants/trans-edge-tenant/categories
Content-Type: application/json
{
    "name": "Technology",
    "external_id": "technology"
}
HTTP 201
[Captures]
category_id: jsonpath "$.id"


# Test: Create category translation
PUT {{base_url}}/api/v1/tenants/trans-edge-tenant/categories/{{category_id}}/translations/de
Content-Type: application/json
{
    "name": "Technologie"
}
HTTP 201


# Test: Get category translation
GET {{base_url}}/api/v1/tenants/trans-edge-tenant/categories/{{category_id}}/translations/de
HTTP 200
[Asserts]
jsonpath "$.name" == "Technologie"


# Test: List category translations
GET {{base_url}}/api/v1/tenants/trans-edge-tenant/categories/{{category_id}}/translations
HTTP 200
[Asserts]
jsonpath "$" count >= 1


# ==================== BULK EXPORT ====================

# Test: Export all entity translations
GET {{base_url}}/api/v1/tenants/trans-edge-tenant/translations/export?type=entities
HTTP 200


# Test: Export all category translations
GET {{base_url}}/api/v1/tenants/trans-edge-tenant/translations/export?type=categories
HTTP 200


# Test: Export all translations
GET {{base_url}}/api/v1/tenants/trans-edge-tenant/translations/export?type=all
HTTP 200


# ==================== BULK IMPORT VALIDATION ====================

# Test: Import translations with empty/unknown fields (returns 200 with no imports)
POST {{base_url}}/api/v1/tenants/trans-edge-tenant/translations/import
Content-Type: application/json
{
    "invalid": "structure"
}
HTTP 200
[Asserts]
jsonpath "$.entities_imported" == 0
jsonpath "$.categories_imported" == 0


# Test: Import translations for non-existent entity (should report error but succeed)
POST {{base_url}}/api/v1/tenants/trans-edge-tenant/translations/import
Content-Type: application/json
{
    "entities": [
        {
            "external_id": "non-existent-entity",
            "translations": [
                {
                    "locale": "es",
                    "data": {
                        "title": "Titulo"
                    }
                }
            ]
        }
    ]
}
HTTP 200
[Asserts]
jsonpath "$.entities_imported" == 0
jsonpath "$.errors" count >= 1


# ==================== UNICODE AND SPECIAL CHARACTERS ====================

# Test: Translation with unicode characters
PUT {{base_url}}/api/v1/tenants/trans-edge-tenant/entities/{{entity_id}}/translations/ja
Content-Type: application/json
{
    "data": {
        "title": "日本語タイトル",
        "content": "日本語の内容です"
    }
}
HTTP 201


# Test: Get Japanese translation
GET {{base_url}}/api/v1/tenants/trans-edge-tenant/entities/{{entity_id}}/translations/ja
HTTP 200
[Asserts]
jsonpath "$.data.title" == "日本語タイトル"


# Test: Translation with RTL text (Arabic)
PUT {{base_url}}/api/v1/tenants/trans-edge-tenant/entities/{{entity_id}}/translations/ar
Content-Type: application/json
{
    "data": {
        "title": "عنوان باللغة العربية",
        "content": "محتوى باللغة العربية"
    }
}
HTTP 201


# Test: Translation with emojis
PUT {{base_url}}/api/v1/tenants/trans-edge-tenant/entities/{{entity_id}}/translations/zh
Content-Type: application/json
{
    "data": {
        "title": "中文标题 🎉",
        "content": "中文内容 📝"
    }
}
HTTP 201


# ==================== CLEANUP ====================

DELETE {{base_url}}/api/v1/tenants/trans-edge-tenant/entities/{{entity_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/trans-edge-tenant/categories/{{category_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/trans-edge-tenant/entity-types/{{entity_type_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/trans-edge-tenant
HTTP 204
