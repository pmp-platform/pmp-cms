# Translations Tests
# Tests translation CRUD for entities and categories, including bulk import/export

# Setup: Create tenant
POST {{base_url}}/api/v1/tenants
Content-Type: application/json
{
    "name": "Translations Test Tenant",
    "external_id": "trans-test-tenant"
}
HTTP 201


# Setup: Create entity type
POST {{base_url}}/api/v1/tenants/trans-test-tenant/entity-types
Content-Type: application/json
{
    "name": "Article",
    "external_id": "article",
    "schema": {
        "type": "object",
        "properties": {
            "title": { "type": "string" },
            "content": { "type": "string" }
        },
        "required": ["title"]
    }
}
HTTP 201
[Captures]
article_type_id: jsonpath "$.id"


# Setup: Create category
POST {{base_url}}/api/v1/tenants/trans-test-tenant/categories
Content-Type: application/json
{
    "name": "Technology",
    "external_id": "tech",
    "description": "Technology articles"
}
HTTP 201
[Captures]
category_id: jsonpath "$.id"


# Setup: Create another category for import testing
POST {{base_url}}/api/v1/tenants/trans-test-tenant/categories
Content-Type: application/json
{
    "name": "Science",
    "external_id": "science",
    "description": "Science articles"
}
HTTP 201
[Captures]
science_category_id: jsonpath "$.id"


# Setup: Create entity
POST {{base_url}}/api/v1/tenants/trans-test-tenant/entities
Content-Type: application/json
{
    "entity_type_id": "{{article_type_id}}",
    "external_id": "hello-world",
    "data": {
        "title": "Hello World",
        "content": "Welcome to our blog!"
    }
}
HTTP 201
[Captures]
entity_id: jsonpath "$.id"


# Setup: Create another entity for import testing
POST {{base_url}}/api/v1/tenants/trans-test-tenant/entities
Content-Type: application/json
{
    "entity_type_id": "{{article_type_id}}",
    "external_id": "second-article",
    "data": {
        "title": "Second Article",
        "content": "This is another article"
    }
}
HTTP 201
[Captures]
entity2_id: jsonpath "$.id"


# ==================== ENTITY TRANSLATIONS ====================

# Test: Create French translation for entity (201 for new translation)
PUT {{base_url}}/api/v1/tenants/trans-test-tenant/entities/{{entity_id}}/translations/fr
Content-Type: application/json
{
    "data": {
        "title": "Bonjour le Monde",
        "content": "Bienvenue sur notre blog!"
    }
}
HTTP 201
[Asserts]
jsonpath "$.locale" == "fr"
jsonpath "$.data.title" == "Bonjour le Monde"


# Test: Create German translation for entity (201 for new translation)
PUT {{base_url}}/api/v1/tenants/trans-test-tenant/entities/{{entity_id}}/translations/de
Content-Type: application/json
{
    "data": {
        "title": "Hallo Welt",
        "content": "Willkommen auf unserem Blog!"
    }
}
HTTP 201
[Asserts]
jsonpath "$.locale" == "de"


# Test: List entity translations
GET {{base_url}}/api/v1/tenants/trans-test-tenant/entities/{{entity_id}}/translations
HTTP 200
[Asserts]
jsonpath "$" count == 2
jsonpath "$[?(@.locale=='fr')]" exists
jsonpath "$[?(@.locale=='de')]" exists


# Test: Get specific entity translation
GET {{base_url}}/api/v1/tenants/trans-test-tenant/entities/{{entity_id}}/translations/fr
HTTP 200
[Asserts]
jsonpath "$.locale" == "fr"
jsonpath "$.data.title" == "Bonjour le Monde"


# Test: Update entity translation
PUT {{base_url}}/api/v1/tenants/trans-test-tenant/entities/{{entity_id}}/translations/fr
Content-Type: application/json
{
    "data": {
        "title": "Bonjour le Monde!",
        "content": "Bienvenue sur notre blog officiel!"
    }
}
HTTP 200
[Asserts]
jsonpath "$.data.title" == "Bonjour le Monde!"


# Test: Get entity with locale parameter
GET {{base_url}}/api/v1/tenants/trans-test-tenant/entities/{{entity_id}}?locale=fr
HTTP 200


# Test: Get non-existent translation returns 404
GET {{base_url}}/api/v1/tenants/trans-test-tenant/entities/{{entity_id}}/translations/es
HTTP 404


# Test: Invalid locale format returns 400
PUT {{base_url}}/api/v1/tenants/trans-test-tenant/entities/{{entity_id}}/translations/invalid-locale
Content-Type: application/json
{
    "data": {
        "title": "Invalid"
    }
}
HTTP 400


# ==================== CATEGORY TRANSLATIONS ====================

# Test: Create French translation for category (201 for new translation)
PUT {{base_url}}/api/v1/tenants/trans-test-tenant/categories/{{category_id}}/translations/fr
Content-Type: application/json
{
    "name": "Technologie",
    "description": "Articles sur la technologie"
}
HTTP 201
[Asserts]
jsonpath "$.locale" == "fr"
jsonpath "$.name" == "Technologie"


# Test: List category translations
GET {{base_url}}/api/v1/tenants/trans-test-tenant/categories/{{category_id}}/translations
HTTP 200
[Asserts]
jsonpath "$" count >= 1


# Test: Get specific category translation
GET {{base_url}}/api/v1/tenants/trans-test-tenant/categories/{{category_id}}/translations/fr
HTTP 200
[Asserts]
jsonpath "$.name" == "Technologie"


# ==================== BULK EXPORT ====================

# Test: Export all translations
GET {{base_url}}/api/v1/tenants/trans-test-tenant/translations/export
HTTP 200
[Asserts]
jsonpath "$.entities" isCollection
jsonpath "$.categories" isCollection


# Test: Export entity translations only
GET {{base_url}}/api/v1/tenants/trans-test-tenant/translations/export?resource_type=entities
HTTP 200
[Asserts]
jsonpath "$.entities" isCollection


# Test: Export category translations only
GET {{base_url}}/api/v1/tenants/trans-test-tenant/translations/export?resource_type=categories
HTTP 200
[Asserts]
jsonpath "$.categories" isCollection


# ==================== BULK IMPORT ====================

# Test: Import translations for entities and categories
POST {{base_url}}/api/v1/tenants/trans-test-tenant/translations/import
Content-Type: application/json
{
    "entities": [
        {
            "external_id": "second-article",
            "translations": [
                {
                    "locale": "fr",
                    "data": {
                        "title": "Deuxième Article",
                        "content": "C'est un autre article"
                    }
                },
                {
                    "locale": "es",
                    "data": {
                        "title": "Segundo Artículo",
                        "content": "Este es otro artículo"
                    }
                }
            ]
        }
    ],
    "categories": [
        {
            "external_id": "science",
            "translations": [
                {
                    "locale": "fr",
                    "name": "Science",
                    "description": "Articles scientifiques"
                },
                {
                    "locale": "de",
                    "name": "Wissenschaft",
                    "description": "Wissenschaftliche Artikel"
                }
            ]
        }
    ]
}
HTTP 200
[Asserts]
jsonpath "$.entities_imported" >= 2
jsonpath "$.categories_imported" >= 2
jsonpath "$.errors" isCollection


# Test: Verify imported entity translations
GET {{base_url}}/api/v1/tenants/trans-test-tenant/entities/{{entity2_id}}/translations
HTTP 200
[Asserts]
jsonpath "$" count >= 2


# Test: Verify imported French translation
GET {{base_url}}/api/v1/tenants/trans-test-tenant/entities/{{entity2_id}}/translations/fr
HTTP 200
[Asserts]
jsonpath "$.locale" == "fr"
jsonpath "$.data.title" == "Deuxième Article"


# Test: Verify imported Spanish translation
GET {{base_url}}/api/v1/tenants/trans-test-tenant/entities/{{entity2_id}}/translations/es
HTTP 200
[Asserts]
jsonpath "$.locale" == "es"
jsonpath "$.data.title" == "Segundo Artículo"


# Test: Verify imported category translations
GET {{base_url}}/api/v1/tenants/trans-test-tenant/categories/{{science_category_id}}/translations
HTTP 200
[Asserts]
jsonpath "$" count >= 2


# Test: Import with non-existent entity external_id (should report error)
POST {{base_url}}/api/v1/tenants/trans-test-tenant/translations/import
Content-Type: application/json
{
    "entities": [
        {
            "external_id": "non-existent-entity",
            "translations": [
                {
                    "locale": "fr",
                    "data": {
                        "title": "Test"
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
jsonpath "$.errors[0]" contains "not found"


# Test: Import with invalid locale (should report error)
POST {{base_url}}/api/v1/tenants/trans-test-tenant/translations/import
Content-Type: application/json
{
    "entities": [
        {
            "external_id": "hello-world",
            "translations": [
                {
                    "locale": "invalid",
                    "data": {
                        "title": "Test"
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
jsonpath "$.errors[0]" contains "Invalid locale"


# Test: Import updates existing translation
POST {{base_url}}/api/v1/tenants/trans-test-tenant/translations/import
Content-Type: application/json
{
    "entities": [
        {
            "external_id": "hello-world",
            "translations": [
                {
                    "locale": "fr",
                    "data": {
                        "title": "Bonjour Monde - Mis à jour",
                        "content": "Contenu mis à jour via import"
                    }
                }
            ]
        }
    ]
}
HTTP 200
[Asserts]
jsonpath "$.entities_imported" == 1


# Verify the update
GET {{base_url}}/api/v1/tenants/trans-test-tenant/entities/{{entity_id}}/translations/fr
HTTP 200
[Asserts]
jsonpath "$.data.title" == "Bonjour Monde - Mis à jour"


# ==================== DELETE TRANSLATIONS ====================

# Test: Delete entity translation
DELETE {{base_url}}/api/v1/tenants/trans-test-tenant/entities/{{entity_id}}/translations/de
HTTP 204


# Test: Verify translation was deleted
GET {{base_url}}/api/v1/tenants/trans-test-tenant/entities/{{entity_id}}/translations/de
HTTP 404


# Test: Delete category translation
DELETE {{base_url}}/api/v1/tenants/trans-test-tenant/categories/{{category_id}}/translations/fr
HTTP 204


# ==================== CLEANUP ====================

# Delete remaining translations
DELETE {{base_url}}/api/v1/tenants/trans-test-tenant/entities/{{entity_id}}/translations/fr
HTTP 204

DELETE {{base_url}}/api/v1/tenants/trans-test-tenant/entities/{{entity2_id}}/translations/fr
HTTP 204

DELETE {{base_url}}/api/v1/tenants/trans-test-tenant/entities/{{entity2_id}}/translations/es
HTTP 204

DELETE {{base_url}}/api/v1/tenants/trans-test-tenant/categories/{{science_category_id}}/translations/fr
HTTP 204

DELETE {{base_url}}/api/v1/tenants/trans-test-tenant/categories/{{science_category_id}}/translations/de
HTTP 204

# Delete entities
DELETE {{base_url}}/api/v1/tenants/trans-test-tenant/entities/{{entity_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/trans-test-tenant/entities/{{entity2_id}}
HTTP 204

# Delete categories
DELETE {{base_url}}/api/v1/tenants/trans-test-tenant/categories/{{category_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/trans-test-tenant/categories/{{science_category_id}}
HTTP 204

# Delete entity type
DELETE {{base_url}}/api/v1/tenants/trans-test-tenant/entity-types/{{article_type_id}}
HTTP 204

# Delete tenant
DELETE {{base_url}}/api/v1/tenants/trans-test-tenant
HTTP 204
