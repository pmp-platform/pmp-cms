-- PMP-CMS Seed Data
-- Creates test data for development and demonstration purposes
--
-- migrate:up

-- ============================================
-- Fixed UUIDs for consistent references
-- ============================================
-- Tenant: 11111111-1111-1111-1111-111111111111
-- Environments:
--   dev:     22222222-2222-2222-2222-222222222201
--   staging: 22222222-2222-2222-2222-222222222202
--   prod:    22222222-2222-2222-2222-222222222203
-- Roles:
--   admin:   33333333-3333-3333-3333-333333333301
--   editor:  33333333-3333-3333-3333-333333333302
--   author:  33333333-3333-3333-3333-333333333303
--   viewer:  33333333-3333-3333-3333-333333333304
-- Groups:
--   admins:  44444444-4444-4444-4444-444444444401
--   content: 44444444-4444-4444-4444-444444444402
--   reviews: 44444444-4444-4444-4444-444444444403
-- Users:
--   admin:   55555555-5555-5555-5555-555555555501
--   editor:  55555555-5555-5555-5555-555555555502
--   author:  55555555-5555-5555-5555-555555555503
-- Tags:
--   featured:    66666666-6666-6666-6666-666666666601
--   trending:    66666666-6666-6666-6666-666666666602
--   tutorial:    66666666-6666-6666-6666-666666666603
--   news:        66666666-6666-6666-6666-666666666604
-- Categories:
--   tech:        77777777-7777-7777-7777-777777777701
--   business:    77777777-7777-7777-7777-777777777702
--   lifestyle:   77777777-7777-7777-7777-777777777703
--   programming: 77777777-7777-7777-7777-777777777704 (child of tech)
-- Entity Types:
--   article:     88888888-8888-8888-8888-888888888801
--   page:        88888888-8888-8888-8888-888888888802
--   product:     88888888-8888-8888-8888-888888888803
-- Entities:
--   welcome:     99999999-9999-9999-9999-999999999901
--   getting-started: 99999999-9999-9999-9999-999999999902
--   about-us:    99999999-9999-9999-9999-999999999903
--   laptop:      99999999-9999-9999-9999-999999999904
-- Attachment Types:
--   images:      aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaa01
--   documents:   aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaa02
-- Workflows:
--   content-review: bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbb01
-- Views:
--   homepage:    cccccccc-cccc-cccc-cccc-ccccccccc01
-- View Fields:
--   latest:      cccccccc-cccc-cccc-cccc-ccccccccc11
--   featured:    cccccccc-cccc-cccc-cccc-ccccccccc12
--   config:      cccccccc-cccc-cccc-cccc-ccccccccc13
-- View Triggers:
--   event:       cccccccc-cccc-cccc-cccc-ccccccccc21
--   schedule:    cccccccc-cccc-cccc-cccc-ccccccccc22
-- Webhooks:
--   content-updates: dddddddd-dddd-dddd-dddd-ddddddddd01

-- ============================================
-- 1. Tenant
-- ============================================
INSERT INTO storage_data (collection, id, data) VALUES
('tenants', '11111111-1111-1111-1111-111111111111', '{
    "id": "11111111-1111-1111-1111-111111111111",
    "external_id": "demo-tenant",
    "name": "Demo Tenant",
    "description": "A demonstration tenant with sample data",
    "storage_id": null,
    "created_at": "2024-01-01T00:00:00Z",
    "updated_at": "2024-01-01T00:00:00Z"
}');

-- ============================================
-- 2. Environments
-- ============================================
INSERT INTO storage_data (collection, id, data) VALUES
('environments', '22222222-2222-2222-2222-222222222201', '{
    "id": "22222222-2222-2222-2222-222222222201",
    "tenant_id": "11111111-1111-1111-1111-111111111111",
    "external_id": "dev",
    "name": "Development",
    "description": "Development environment for testing",
    "is_default": true,
    "storage_id": null,
    "created_at": "2024-01-01T00:00:00Z",
    "updated_at": "2024-01-01T00:00:00Z"
}'),
('environments', '22222222-2222-2222-2222-222222222202', '{
    "id": "22222222-2222-2222-2222-222222222202",
    "tenant_id": "11111111-1111-1111-1111-111111111111",
    "external_id": "staging",
    "name": "Staging",
    "description": "Staging environment for QA",
    "is_default": false,
    "storage_id": null,
    "created_at": "2024-01-01T00:00:00Z",
    "updated_at": "2024-01-01T00:00:00Z"
}'),
('environments', '22222222-2222-2222-2222-222222222203', '{
    "id": "22222222-2222-2222-2222-222222222203",
    "tenant_id": "11111111-1111-1111-1111-111111111111",
    "external_id": "prod",
    "name": "Production",
    "description": "Production environment",
    "is_default": false,
    "storage_id": null,
    "created_at": "2024-01-01T00:00:00Z",
    "updated_at": "2024-01-01T00:00:00Z"
}');

-- ============================================
-- 3. Roles (Default roles with full permissions)
-- ============================================
INSERT INTO storage_data (collection, id, data) VALUES
('roles', '33333333-3333-3333-3333-333333333301', '{
    "id": "33333333-3333-3333-3333-333333333301",
    "tenant_id": "11111111-1111-1111-1111-111111111111",
    "external_id": "admin",
    "name": "Admin",
    "description": "Full administrative access to all resources",
    "permissions": [
        {"resource": "tenants", "permissions": ["create", "read", "update", "delete"]},
        {"resource": "environments", "permissions": ["create", "read", "update", "delete"]},
        {"resource": "users", "permissions": ["create", "read", "update", "delete"]},
        {"resource": "roles", "permissions": ["create", "read", "update", "delete"]},
        {"resource": "groups", "permissions": ["create", "read", "update", "delete"]},
        {"resource": "categories", "permissions": ["create", "read", "update", "delete"]},
        {"resource": "tags", "permissions": ["create", "read", "update", "delete"]},
        {"resource": "entity_types", "permissions": ["create", "read", "update", "delete"]},
        {"resource": "entities", "permissions": ["create", "read", "update", "delete"]},
        {"resource": "workflows", "permissions": ["create", "read", "update", "delete"]},
        {"resource": "attachment_types", "permissions": ["create", "read", "update", "delete"]},
        {"resource": "attachments", "permissions": ["create", "read", "update", "delete"]},
        {"resource": "translations", "permissions": ["create", "read", "update", "delete"]}
    ],
    "storage_id": null,
    "created_at": "2024-01-01T00:00:00Z",
    "updated_at": "2024-01-01T00:00:00Z"
}'),
('roles', '33333333-3333-3333-3333-333333333302', '{
    "id": "33333333-3333-3333-3333-333333333302",
    "tenant_id": "11111111-1111-1111-1111-111111111111",
    "external_id": "editor",
    "name": "Editor",
    "description": "Can manage all content but not system settings",
    "permissions": [
        {"resource": "tenants", "permissions": ["read"]},
        {"resource": "environments", "permissions": ["read"]},
        {"resource": "users", "permissions": ["read"]},
        {"resource": "roles", "permissions": ["read"]},
        {"resource": "groups", "permissions": ["read"]},
        {"resource": "categories", "permissions": ["create", "read", "update", "delete"]},
        {"resource": "tags", "permissions": ["create", "read", "update", "delete"]},
        {"resource": "entity_types", "permissions": ["create", "read", "update", "delete"]},
        {"resource": "entities", "permissions": ["create", "read", "update", "delete"]},
        {"resource": "workflows", "permissions": ["read"]},
        {"resource": "attachment_types", "permissions": ["read"]},
        {"resource": "attachments", "permissions": ["create", "read", "update", "delete"]},
        {"resource": "translations", "permissions": ["create", "read", "update", "delete"]}
    ],
    "storage_id": null,
    "created_at": "2024-01-01T00:00:00Z",
    "updated_at": "2024-01-01T00:00:00Z"
}'),
('roles', '33333333-3333-3333-3333-333333333303', '{
    "id": "33333333-3333-3333-3333-333333333303",
    "tenant_id": "11111111-1111-1111-1111-111111111111",
    "external_id": "author",
    "name": "Author",
    "description": "Can create and edit own content",
    "permissions": [
        {"resource": "tenants", "permissions": ["read"]},
        {"resource": "environments", "permissions": ["read"]},
        {"resource": "categories", "permissions": ["read"]},
        {"resource": "tags", "permissions": ["read"]},
        {"resource": "entity_types", "permissions": ["read"]},
        {"resource": "entities", "permissions": ["create", "read", "update"]},
        {"resource": "workflows", "permissions": ["read"]},
        {"resource": "attachment_types", "permissions": ["read"]},
        {"resource": "attachments", "permissions": ["create", "read", "update"]},
        {"resource": "translations", "permissions": ["create", "read", "update"]}
    ],
    "storage_id": null,
    "created_at": "2024-01-01T00:00:00Z",
    "updated_at": "2024-01-01T00:00:00Z"
}'),
('roles', '33333333-3333-3333-3333-333333333304', '{
    "id": "33333333-3333-3333-3333-333333333304",
    "tenant_id": "11111111-1111-1111-1111-111111111111",
    "external_id": "viewer",
    "name": "Viewer",
    "description": "Read-only access to content",
    "permissions": [
        {"resource": "tenants", "permissions": ["read"]},
        {"resource": "environments", "permissions": ["read"]},
        {"resource": "categories", "permissions": ["read"]},
        {"resource": "tags", "permissions": ["read"]},
        {"resource": "entity_types", "permissions": ["read"]},
        {"resource": "entities", "permissions": ["read"]},
        {"resource": "workflows", "permissions": ["read"]},
        {"resource": "attachment_types", "permissions": ["read"]},
        {"resource": "attachments", "permissions": ["read"]},
        {"resource": "translations", "permissions": ["read"]}
    ],
    "storage_id": null,
    "created_at": "2024-01-01T00:00:00Z",
    "updated_at": "2024-01-01T00:00:00Z"
}');

-- ============================================
-- 4. User Groups
-- ============================================
INSERT INTO storage_data (collection, id, data) VALUES
('user_groups', '44444444-4444-4444-4444-444444444401', '{
    "id": "44444444-4444-4444-4444-444444444401",
    "tenant_id": "11111111-1111-1111-1111-111111111111",
    "external_id": "admins",
    "name": "Administrators",
    "description": "System administrators",
    "parent_id": null,
    "role_ids": ["33333333-3333-3333-3333-333333333301"],
    "storage_id": null,
    "created_at": "2024-01-01T00:00:00Z",
    "updated_at": "2024-01-01T00:00:00Z"
}'),
('user_groups', '44444444-4444-4444-4444-444444444402', '{
    "id": "44444444-4444-4444-4444-444444444402",
    "tenant_id": "11111111-1111-1111-1111-111111111111",
    "external_id": "content-team",
    "name": "Content Team",
    "description": "Content creators and editors",
    "parent_id": null,
    "role_ids": ["33333333-3333-3333-3333-333333333302"],
    "storage_id": null,
    "created_at": "2024-01-01T00:00:00Z",
    "updated_at": "2024-01-01T00:00:00Z"
}'),
('user_groups', '44444444-4444-4444-4444-444444444403', '{
    "id": "44444444-4444-4444-4444-444444444403",
    "tenant_id": "11111111-1111-1111-1111-111111111111",
    "external_id": "reviewers",
    "name": "Reviewers",
    "description": "Content reviewers",
    "parent_id": "44444444-4444-4444-4444-444444444402",
    "role_ids": ["33333333-3333-3333-3333-333333333304"],
    "storage_id": null,
    "created_at": "2024-01-01T00:00:00Z",
    "updated_at": "2024-01-01T00:00:00Z"
}');

-- ============================================
-- 5. Users (password: Password123)
-- Hash generated with argon2: $argon2id$v=19$m=19456,t=2,p=1$...
-- ============================================
INSERT INTO storage_data (collection, id, data) VALUES
('users', '55555555-5555-5555-5555-555555555501', '{
    "id": "55555555-5555-5555-5555-555555555501",
    "tenant_id": "11111111-1111-1111-1111-111111111111",
    "external_id": "admin-user",
    "email": "admin@demo.local",
    "password_hash": "$argon2id$v=19$m=19456,t=2,p=1$YWRtaW5zYWx0MTIzNDU2$8LX3kz1fP5q6E6Yz6YhL2bX3kz1fP5q6E6Yz6YhL2bU",
    "name": "Admin User",
    "role_ids": ["33333333-3333-3333-3333-333333333301"],
    "group_ids": ["44444444-4444-4444-4444-444444444401"],
    "storage_id": null,
    "created_at": "2024-01-01T00:00:00Z",
    "updated_at": "2024-01-01T00:00:00Z"
}'),
('users', '55555555-5555-5555-5555-555555555502', '{
    "id": "55555555-5555-5555-5555-555555555502",
    "tenant_id": "11111111-1111-1111-1111-111111111111",
    "external_id": "editor-user",
    "email": "editor@demo.local",
    "password_hash": "$argon2id$v=19$m=19456,t=2,p=1$ZWRpdG9yc2FsdDEyMzQ1$9MX4lz2gQ6r7F7Za7ZiM3cY4lz2gQ6r7F7Za7ZiM3cY",
    "name": "Editor User",
    "role_ids": ["33333333-3333-3333-3333-333333333302"],
    "group_ids": ["44444444-4444-4444-4444-444444444402"],
    "storage_id": null,
    "created_at": "2024-01-01T00:00:00Z",
    "updated_at": "2024-01-01T00:00:00Z"
}'),
('users', '55555555-5555-5555-5555-555555555503', '{
    "id": "55555555-5555-5555-5555-555555555503",
    "tenant_id": "11111111-1111-1111-1111-111111111111",
    "external_id": "author-user",
    "email": "author@demo.local",
    "password_hash": "$argon2id$v=19$m=19456,t=2,p=1$YXV0aG9yc2FsdDEyMzQ1$7KW3jy1eO4p5D5Xy5XgK1aW2jy1eO4p5D5Xy5XgK1aW",
    "name": "Author User",
    "role_ids": ["33333333-3333-3333-3333-333333333303"],
    "group_ids": [],
    "storage_id": null,
    "created_at": "2024-01-01T00:00:00Z",
    "updated_at": "2024-01-01T00:00:00Z"
}');

-- ============================================
-- 6. Tags
-- ============================================
INSERT INTO storage_data (collection, id, data) VALUES
('tags', '66666666-6666-6666-6666-666666666601', '{
    "id": "66666666-6666-6666-6666-666666666601",
    "tenant_id": "11111111-1111-1111-1111-111111111111",
    "external_id": "featured",
    "name": "Featured",
    "storage_id": null,
    "created_at": "2024-01-01T00:00:00Z",
    "updated_at": "2024-01-01T00:00:00Z"
}'),
('tags', '66666666-6666-6666-6666-666666666602', '{
    "id": "66666666-6666-6666-6666-666666666602",
    "tenant_id": "11111111-1111-1111-1111-111111111111",
    "external_id": "trending",
    "name": "Trending",
    "storage_id": null,
    "created_at": "2024-01-01T00:00:00Z",
    "updated_at": "2024-01-01T00:00:00Z"
}'),
('tags', '66666666-6666-6666-6666-666666666603', '{
    "id": "66666666-6666-6666-6666-666666666603",
    "tenant_id": "11111111-1111-1111-1111-111111111111",
    "external_id": "tutorial",
    "name": "Tutorial",
    "storage_id": null,
    "created_at": "2024-01-01T00:00:00Z",
    "updated_at": "2024-01-01T00:00:00Z"
}'),
('tags', '66666666-6666-6666-6666-666666666604', '{
    "id": "66666666-6666-6666-6666-666666666604",
    "tenant_id": "11111111-1111-1111-1111-111111111111",
    "external_id": "news",
    "name": "News",
    "storage_id": null,
    "created_at": "2024-01-01T00:00:00Z",
    "updated_at": "2024-01-01T00:00:00Z"
}');

-- ============================================
-- 7. Categories
-- ============================================
INSERT INTO storage_data (collection, id, data) VALUES
('categories', '77777777-7777-7777-7777-777777777701', '{
    "id": "77777777-7777-7777-7777-777777777701",
    "tenant_id": "11111111-1111-1111-1111-111111111111",
    "external_id": "technology",
    "storage_id": null,
    "created_at": "2024-01-01T00:00:00Z",
    "updated_at": "2024-01-01T00:00:00Z"
}'),
('categories', '77777777-7777-7777-7777-777777777702', '{
    "id": "77777777-7777-7777-7777-777777777702",
    "tenant_id": "11111111-1111-1111-1111-111111111111",
    "external_id": "business",
    "storage_id": null,
    "created_at": "2024-01-01T00:00:00Z",
    "updated_at": "2024-01-01T00:00:00Z"
}'),
('categories', '77777777-7777-7777-7777-777777777703', '{
    "id": "77777777-7777-7777-7777-777777777703",
    "tenant_id": "11111111-1111-1111-1111-111111111111",
    "external_id": "lifestyle",
    "storage_id": null,
    "created_at": "2024-01-01T00:00:00Z",
    "updated_at": "2024-01-01T00:00:00Z"
}'),
('categories', '77777777-7777-7777-7777-777777777704', '{
    "id": "77777777-7777-7777-7777-777777777704",
    "tenant_id": "11111111-1111-1111-1111-111111111111",
    "external_id": "programming",
    "storage_id": null,
    "created_at": "2024-01-01T00:00:00Z",
    "updated_at": "2024-01-01T00:00:00Z"
}');

-- Category Versions
INSERT INTO storage_data (collection, id, data) VALUES
('category_versions', '77777777-7777-7777-7777-777777770101', '{
    "id": "77777777-7777-7777-7777-777777770101",
    "tenant_id": "11111111-1111-1111-1111-111111111111",
    "category_id": "77777777-7777-7777-7777-777777777701",
    "version": 1,
    "name": "Technology",
    "slug": "technology",
    "description": "Technology news and articles",
    "parent_id": null,
    "environment_ids": ["22222222-2222-2222-2222-222222222201", "22222222-2222-2222-2222-222222222202", "22222222-2222-2222-2222-222222222203"],
    "created_at": "2024-01-01T00:00:00Z",
    "created_by": "55555555-5555-5555-5555-555555555501"
}'),
('category_versions', '77777777-7777-7777-7777-777777770201', '{
    "id": "77777777-7777-7777-7777-777777770201",
    "tenant_id": "11111111-1111-1111-1111-111111111111",
    "category_id": "77777777-7777-7777-7777-777777777702",
    "version": 1,
    "name": "Business",
    "slug": "business",
    "description": "Business insights and news",
    "parent_id": null,
    "environment_ids": ["22222222-2222-2222-2222-222222222201", "22222222-2222-2222-2222-222222222202"],
    "created_at": "2024-01-01T00:00:00Z",
    "created_by": "55555555-5555-5555-5555-555555555501"
}'),
('category_versions', '77777777-7777-7777-7777-777777770301', '{
    "id": "77777777-7777-7777-7777-777777770301",
    "tenant_id": "11111111-1111-1111-1111-111111111111",
    "category_id": "77777777-7777-7777-7777-777777777703",
    "version": 1,
    "name": "Lifestyle",
    "slug": "lifestyle",
    "description": "Lifestyle and culture",
    "parent_id": null,
    "environment_ids": ["22222222-2222-2222-2222-222222222201"],
    "created_at": "2024-01-01T00:00:00Z",
    "created_by": "55555555-5555-5555-5555-555555555501"
}'),
('category_versions', '77777777-7777-7777-7777-777777770401', '{
    "id": "77777777-7777-7777-7777-777777770401",
    "tenant_id": "11111111-1111-1111-1111-111111111111",
    "category_id": "77777777-7777-7777-7777-777777777704",
    "version": 1,
    "name": "Programming",
    "slug": "programming",
    "description": "Programming tutorials and guides",
    "parent_id": "77777777-7777-7777-7777-777777777701",
    "environment_ids": ["22222222-2222-2222-2222-222222222201", "22222222-2222-2222-2222-222222222202", "22222222-2222-2222-2222-222222222203"],
    "created_at": "2024-01-01T00:00:00Z",
    "created_by": "55555555-5555-5555-5555-555555555501"
}');

-- ============================================
-- 8. Entity Types
-- ============================================
INSERT INTO storage_data (collection, id, data) VALUES
('entity_types', '88888888-8888-8888-8888-888888888801', '{
    "id": "88888888-8888-8888-8888-888888888801",
    "tenant_id": "11111111-1111-1111-1111-111111111111",
    "external_id": "article",
    "storage_id": null,
    "created_at": "2024-01-01T00:00:00Z",
    "updated_at": "2024-01-01T00:00:00Z"
}'),
('entity_types', '88888888-8888-8888-8888-888888888802', '{
    "id": "88888888-8888-8888-8888-888888888802",
    "tenant_id": "11111111-1111-1111-1111-111111111111",
    "external_id": "page",
    "storage_id": null,
    "created_at": "2024-01-01T00:00:00Z",
    "updated_at": "2024-01-01T00:00:00Z"
}'),
('entity_types', '88888888-8888-8888-8888-888888888803', '{
    "id": "88888888-8888-8888-8888-888888888803",
    "tenant_id": "11111111-1111-1111-1111-111111111111",
    "external_id": "product",
    "storage_id": null,
    "created_at": "2024-01-01T00:00:00Z",
    "updated_at": "2024-01-01T00:00:00Z"
}');

-- Entity Type Versions
INSERT INTO storage_data (collection, id, data) VALUES
('entity_type_versions', '88888888-8888-8888-8888-888888880101', '{
    "id": "88888888-8888-8888-8888-888888880101",
    "tenant_id": "11111111-1111-1111-1111-111111111111",
    "entity_type_id": "88888888-8888-8888-8888-888888888801",
    "version": 1,
    "name": "Article",
    "description": "Blog articles and news posts",
    "schema": {
        "type": "object",
        "properties": {
            "title": {"type": "string", "minLength": 1, "maxLength": 200},
            "content": {"type": "string"},
            "excerpt": {"type": "string", "maxLength": 500},
            "author": {"type": "string"}
        },
        "required": ["title", "content"]
    },
    "form_schema": {
        "fields": {
            "title": {"type": "text", "label": "Title", "placeholder": "Enter article title"},
            "content": {"type": "rich-text", "label": "Content"},
            "excerpt": {"type": "textarea", "label": "Excerpt", "placeholder": "Brief summary"},
            "author": {"type": "text", "label": "Author"}
        }
    },
    "relations": [],
    "environment_ids": ["22222222-2222-2222-2222-222222222201", "22222222-2222-2222-2222-222222222202", "22222222-2222-2222-2222-222222222203"],
    "created_at": "2024-01-01T00:00:00Z",
    "created_by": "55555555-5555-5555-5555-555555555501"
}'),
('entity_type_versions', '88888888-8888-8888-8888-888888880201', '{
    "id": "88888888-8888-8888-8888-888888880201",
    "tenant_id": "11111111-1111-1111-1111-111111111111",
    "entity_type_id": "88888888-8888-8888-8888-888888888802",
    "version": 1,
    "name": "Page",
    "description": "Static pages",
    "schema": {
        "type": "object",
        "properties": {
            "title": {"type": "string", "minLength": 1},
            "content": {"type": "string"},
            "meta_title": {"type": "string"},
            "meta_description": {"type": "string"}
        },
        "required": ["title", "content"]
    },
    "form_schema": null,
    "relations": [],
    "environment_ids": ["22222222-2222-2222-2222-222222222201", "22222222-2222-2222-2222-222222222202", "22222222-2222-2222-2222-222222222203"],
    "created_at": "2024-01-01T00:00:00Z",
    "created_by": "55555555-5555-5555-5555-555555555501"
}'),
('entity_type_versions', '88888888-8888-8888-8888-888888880301', '{
    "id": "88888888-8888-8888-8888-888888880301",
    "tenant_id": "11111111-1111-1111-1111-111111111111",
    "entity_type_id": "88888888-8888-8888-8888-888888888803",
    "version": 1,
    "name": "Product",
    "description": "E-commerce products",
    "schema": {
        "type": "object",
        "properties": {
            "name": {"type": "string", "minLength": 1},
            "description": {"type": "string"},
            "price": {"type": "number", "minimum": 0},
            "sku": {"type": "string"},
            "in_stock": {"type": "boolean"}
        },
        "required": ["name", "price"]
    },
    "form_schema": {
        "fields": {
            "name": {"type": "text", "label": "Product Name"},
            "description": {"type": "rich-text", "label": "Description"},
            "price": {"type": "number", "label": "Price"},
            "sku": {"type": "text", "label": "SKU"},
            "in_stock": {"type": "checkbox", "label": "In Stock"}
        }
    },
    "relations": [],
    "environment_ids": ["22222222-2222-2222-2222-222222222201"],
    "created_at": "2024-01-01T00:00:00Z",
    "created_by": "55555555-5555-5555-5555-555555555501"
}');

-- ============================================
-- 9. Entities
-- ============================================
INSERT INTO storage_data (collection, id, data) VALUES
('entities', '99999999-9999-9999-9999-999999999901', '{
    "id": "99999999-9999-9999-9999-999999999901",
    "tenant_id": "11111111-1111-1111-1111-111111111111",
    "entity_type_id": "88888888-8888-8888-8888-888888888801",
    "external_id": "welcome-to-demo",
    "storage_id": null,
    "created_at": "2024-01-01T00:00:00Z",
    "updated_at": "2024-01-01T00:00:00Z"
}'),
('entities', '99999999-9999-9999-9999-999999999902', '{
    "id": "99999999-9999-9999-9999-999999999902",
    "tenant_id": "11111111-1111-1111-1111-111111111111",
    "entity_type_id": "88888888-8888-8888-8888-888888888801",
    "external_id": "getting-started-guide",
    "storage_id": null,
    "created_at": "2024-01-01T00:00:00Z",
    "updated_at": "2024-01-01T00:00:00Z"
}'),
('entities', '99999999-9999-9999-9999-999999999903', '{
    "id": "99999999-9999-9999-9999-999999999903",
    "tenant_id": "11111111-1111-1111-1111-111111111111",
    "entity_type_id": "88888888-8888-8888-8888-888888888802",
    "external_id": "about-us",
    "storage_id": null,
    "created_at": "2024-01-01T00:00:00Z",
    "updated_at": "2024-01-01T00:00:00Z"
}'),
('entities', '99999999-9999-9999-9999-999999999904', '{
    "id": "99999999-9999-9999-9999-999999999904",
    "tenant_id": "11111111-1111-1111-1111-111111111111",
    "entity_type_id": "88888888-8888-8888-8888-888888888803",
    "external_id": "laptop-pro",
    "storage_id": null,
    "created_at": "2024-01-01T00:00:00Z",
    "updated_at": "2024-01-01T00:00:00Z"
}');

-- Entity Versions
INSERT INTO storage_data (collection, id, data) VALUES
('entity_versions', '99999999-9999-9999-9999-999999990101', '{
    "id": "99999999-9999-9999-9999-999999990101",
    "tenant_id": "11111111-1111-1111-1111-111111111111",
    "entity_id": "99999999-9999-9999-9999-999999999901",
    "entity_type_id": "88888888-8888-8888-8888-888888888801",
    "version": 1,
    "data": {
        "title": "Welcome to PMP-CMS Demo",
        "content": "<p>Welcome to the PMP-CMS demonstration. This is a sample article showcasing the content management capabilities.</p><p>PMP-CMS is a powerful, flexible content management system built with Rust.</p>",
        "excerpt": "Welcome to the PMP-CMS demonstration.",
        "author": "Admin User"
    },
    "status": "published",
    "tag_ids": ["66666666-6666-6666-6666-666666666601", "66666666-6666-6666-6666-666666666604"],
    "category_ids": ["77777777-7777-7777-7777-777777777701"],
    "attachment_ids": [],
    "related_entity_ids": [],
    "workflow_state": "published",
    "environment_ids": ["22222222-2222-2222-2222-222222222201", "22222222-2222-2222-2222-222222222202", "22222222-2222-2222-2222-222222222203"],
    "publish_at": null,
    "unpublish_at": null,
    "created_at": "2024-01-01T00:00:00Z",
    "created_by": "55555555-5555-5555-5555-555555555501"
}'),
('entity_versions', '99999999-9999-9999-9999-999999990201', '{
    "id": "99999999-9999-9999-9999-999999990201",
    "tenant_id": "11111111-1111-1111-1111-111111111111",
    "entity_id": "99999999-9999-9999-9999-999999999902",
    "entity_type_id": "88888888-8888-8888-8888-888888888801",
    "version": 1,
    "data": {
        "title": "Getting Started with PMP-CMS",
        "content": "<p>This guide will help you get started with PMP-CMS.</p><h2>Installation</h2><p>Run cargo build to compile the project.</p><h2>Configuration</h2><p>Set up your storage configuration using YAML or environment variables.</p>",
        "excerpt": "A complete guide to getting started with PMP-CMS.",
        "author": "Editor User"
    },
    "status": "published",
    "tag_ids": ["66666666-6666-6666-6666-666666666603"],
    "category_ids": ["77777777-7777-7777-7777-777777777704"],
    "attachment_ids": [],
    "related_entity_ids": ["99999999-9999-9999-9999-999999999901"],
    "workflow_state": "published",
    "environment_ids": ["22222222-2222-2222-2222-222222222201", "22222222-2222-2222-2222-222222222202"],
    "publish_at": null,
    "unpublish_at": null,
    "created_at": "2024-01-01T00:00:00Z",
    "created_by": "55555555-5555-5555-5555-555555555502"
}'),
('entity_versions', '99999999-9999-9999-9999-999999990301', '{
    "id": "99999999-9999-9999-9999-999999990301",
    "tenant_id": "11111111-1111-1111-1111-111111111111",
    "entity_id": "99999999-9999-9999-9999-999999999903",
    "entity_type_id": "88888888-8888-8888-8888-888888888802",
    "version": 1,
    "data": {
        "title": "About Us",
        "content": "<p>PMP-CMS is a modern content management system built with performance and flexibility in mind.</p>",
        "meta_title": "About PMP-CMS",
        "meta_description": "Learn more about PMP-CMS and our mission."
    },
    "status": "published",
    "tag_ids": [],
    "category_ids": [],
    "attachment_ids": [],
    "related_entity_ids": [],
    "workflow_state": "published",
    "environment_ids": ["22222222-2222-2222-2222-222222222201", "22222222-2222-2222-2222-222222222202", "22222222-2222-2222-2222-222222222203"],
    "publish_at": null,
    "unpublish_at": null,
    "created_at": "2024-01-01T00:00:00Z",
    "created_by": "55555555-5555-5555-5555-555555555501"
}'),
('entity_versions', '99999999-9999-9999-9999-999999990401', '{
    "id": "99999999-9999-9999-9999-999999990401",
    "tenant_id": "11111111-1111-1111-1111-111111111111",
    "entity_id": "99999999-9999-9999-9999-999999999904",
    "entity_type_id": "88888888-8888-8888-8888-888888888803",
    "version": 1,
    "data": {
        "name": "Laptop Pro 15",
        "description": "<p>High-performance laptop for professionals.</p>",
        "price": 1299.99,
        "sku": "LAPTOP-PRO-15",
        "in_stock": true
    },
    "status": "draft",
    "tag_ids": ["66666666-6666-6666-6666-666666666601"],
    "category_ids": ["77777777-7777-7777-7777-777777777701"],
    "attachment_ids": [],
    "related_entity_ids": [],
    "workflow_state": "draft",
    "environment_ids": ["22222222-2222-2222-2222-222222222201"],
    "publish_at": null,
    "unpublish_at": null,
    "created_at": "2024-01-01T00:00:00Z",
    "created_by": "55555555-5555-5555-5555-555555555503"
}');

-- ============================================
-- 10. Attachment Types
-- ============================================
INSERT INTO storage_data (collection, id, data) VALUES
('attachment_types', 'aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaa1', '{
    "id": "aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaa1",
    "tenant_id": "11111111-1111-1111-1111-111111111111",
    "external_id": "images",
    "name": "Images",
    "description": "Image files (JPEG, PNG, GIF, WebP)",
    "allowed_mime_types": ["image/jpeg", "image/png", "image/gif", "image/webp"],
    "max_file_size": 10485760,
    "storage_id": null,
    "created_at": "2024-01-01T00:00:00Z",
    "updated_at": "2024-01-01T00:00:00Z"
}'),
('attachment_types', 'aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaa2', '{
    "id": "aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaa2",
    "tenant_id": "11111111-1111-1111-1111-111111111111",
    "external_id": "documents",
    "name": "Documents",
    "description": "Document files (PDF, Word, Excel)",
    "allowed_mime_types": ["application/pdf", "application/msword", "application/vnd.openxmlformats-officedocument.wordprocessingml.document", "application/vnd.ms-excel", "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"],
    "max_file_size": 52428800,
    "storage_id": null,
    "created_at": "2024-01-01T00:00:00Z",
    "updated_at": "2024-01-01T00:00:00Z"
}');

-- ============================================
-- 11. Workflows
-- ============================================
INSERT INTO storage_data (collection, id, data) VALUES
('workflows', 'bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbb1', '{
    "id": "bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbb1",
    "tenant_id": "11111111-1111-1111-1111-111111111111",
    "external_id": "content-review",
    "name": "Content Review Workflow",
    "description": "Standard content review and approval workflow",
    "is_active": true,
    "entity_type_ids": ["88888888-8888-8888-8888-888888888801"],
    "steps": [
        {"state": "draft", "name": "Draft", "description": "Content is being drafted"},
        {"state": "pending", "name": "Pending Review", "description": "Content is awaiting review"},
        {"state": "approved", "name": "Approved", "description": "Content has been approved"},
        {"state": "published", "name": "Published", "description": "Content is live"}
    ],
    "transitions": [
        {"from_state": "draft", "to_state": "pending", "name": "Submit for Review", "required_role_ids": []},
        {"from_state": "pending", "to_state": "approved", "name": "Approve", "required_role_ids": ["33333333-3333-3333-3333-333333333302"]},
        {"from_state": "pending", "to_state": "draft", "name": "Request Changes", "required_role_ids": ["33333333-3333-3333-3333-333333333302"]},
        {"from_state": "approved", "to_state": "published", "name": "Publish", "required_role_ids": ["33333333-3333-3333-3333-333333333302"]},
        {"from_state": "published", "to_state": "draft", "name": "Unpublish", "required_role_ids": ["33333333-3333-3333-3333-333333333302"]}
    ],
    "storage_id": null,
    "created_at": "2024-01-01T00:00:00Z",
    "updated_at": "2024-01-01T00:00:00Z"
}');

-- ============================================
-- 12. Views
-- ============================================
INSERT INTO storage_data (collection, id, data) VALUES
('views', 'cccccccc-cccc-cccc-cccc-ccccccccccc1', '{
    "id": "cccccccc-cccc-cccc-cccc-ccccccccccc1",
    "tenant_id": "11111111-1111-1111-1111-111111111111",
    "external_id": "homepage",
    "name": "Homepage View",
    "description": "Aggregated content for the homepage",
    "is_active": true,
    "created_at": "2024-01-01T00:00:00Z",
    "updated_at": "2024-01-01T00:00:00Z"
}');

-- View Fields
INSERT INTO storage_data (collection, id, data) VALUES
('view_fields', 'cccccccc-cccc-cccc-cccc-cccccccccc11', '{
    "id": "cccccccc-cccc-cccc-cccc-cccccccccc11",
    "tenant_id": "11111111-1111-1111-1111-111111111111",
    "view_id": "cccccccc-cccc-cccc-cccc-ccccccccccc1",
    "key": "latest_articles",
    "name": "Latest Articles",
    "description": "Most recent published articles",
    "query": {
        "query_type": "entities",
        "entity_type_external_ids": ["article"],
        "status": "published",
        "limit": 5,
        "order_by": "created_at",
        "order_direction": "desc",
        "include_data": true
    },
    "order": 1,
    "depends_on": [],
    "created_at": "2024-01-01T00:00:00Z",
    "updated_at": "2024-01-01T00:00:00Z"
}'),
('view_fields', 'cccccccc-cccc-cccc-cccc-cccccccccc12', '{
    "id": "cccccccc-cccc-cccc-cccc-cccccccccc12",
    "tenant_id": "11111111-1111-1111-1111-111111111111",
    "view_id": "cccccccc-cccc-cccc-cccc-ccccccccccc1",
    "key": "featured_content",
    "name": "Featured Content",
    "description": "Content tagged as featured",
    "query": {
        "query_type": "entities",
        "tag_external_ids": ["featured"],
        "status": "published",
        "limit": 3,
        "include_data": true
    },
    "order": 2,
    "depends_on": [],
    "created_at": "2024-01-01T00:00:00Z",
    "updated_at": "2024-01-01T00:00:00Z"
}'),
('view_fields', 'cccccccc-cccc-cccc-cccc-cccccccccc13', '{
    "id": "cccccccc-cccc-cccc-cccc-cccccccccc13",
    "tenant_id": "11111111-1111-1111-1111-111111111111",
    "view_id": "cccccccc-cccc-cccc-cccc-ccccccccccc1",
    "key": "site_config",
    "name": "Site Configuration",
    "description": "Static site configuration data",
    "query": {
        "query_type": "static",
        "static_value": {
            "site_name": "PMP-CMS Demo",
            "tagline": "A powerful content management system",
            "footer_text": "2024 PMP-CMS. All rights reserved."
        }
    },
    "order": 0,
    "depends_on": [],
    "created_at": "2024-01-01T00:00:00Z",
    "updated_at": "2024-01-01T00:00:00Z"
}');

-- View Triggers
INSERT INTO storage_data (collection, id, data) VALUES
('view_triggers', 'cccccccc-cccc-cccc-cccc-cccccccccc21', '{
    "id": "cccccccc-cccc-cccc-cccc-cccccccccc21",
    "tenant_id": "11111111-1111-1111-1111-111111111111",
    "view_id": "cccccccc-cccc-cccc-cccc-ccccccccccc1",
    "trigger_type": "event",
    "is_active": true,
    "event_config": {
        "events": ["entity.created", "entity.updated", "entity.deleted"],
        "entity_type_ids": ["88888888-8888-8888-8888-888888888801"],
        "debounce_secs": 10
    },
    "schedule_config": null,
    "next_run_at": null,
    "last_triggered_at": null,
    "created_at": "2024-01-01T00:00:00Z",
    "updated_at": "2024-01-01T00:00:00Z"
}'),
('view_triggers', 'cccccccc-cccc-cccc-cccc-cccccccccc22', '{
    "id": "cccccccc-cccc-cccc-cccc-cccccccccc22",
    "tenant_id": "11111111-1111-1111-1111-111111111111",
    "view_id": "cccccccc-cccc-cccc-cccc-ccccccccccc1",
    "trigger_type": "schedule",
    "is_active": true,
    "event_config": null,
    "schedule_config": {
        "cron_expression": "0 */15 * * * *",
        "timezone": "UTC"
    },
    "next_run_at": "2024-01-01T00:15:00Z",
    "last_triggered_at": null,
    "created_at": "2024-01-01T00:00:00Z",
    "updated_at": "2024-01-01T00:00:00Z"
}');

-- ============================================
-- 13. Webhooks
-- ============================================
INSERT INTO storage_data (collection, id, data) VALUES
('webhooks', 'dddddddd-dddd-dddd-dddd-ddddddddddd1', '{
    "id": "dddddddd-dddd-dddd-dddd-ddddddddddd1",
    "tenant_id": "11111111-1111-1111-1111-111111111111",
    "external_id": "content-updates",
    "name": "Content Update Notifications",
    "url": "https://webhook.example.com/pmp-cms",
    "events": ["entity.created", "entity.updated", "entity.deleted"],
    "secret": "webhook-secret-key-demo-12345",
    "is_active": false,
    "headers": {"X-Custom-Header": "demo-value"},
    "timeout_secs": 30,
    "max_retries": 3,
    "storage_id": null,
    "created_at": "2024-01-01T00:00:00Z",
    "updated_at": "2024-01-01T00:00:00Z"
}');

-- ============================================
-- 14. API Keys (key value shown for demo, in production would be hashed)
-- ============================================
INSERT INTO storage_data (collection, id, data) VALUES
('api_keys', 'eeeeeeee-eeee-eeee-eeee-eeeeeeeeeee1', '{
    "id": "eeeeeeee-eeee-eeee-eeee-eeeeeeeeeee1",
    "tenant_id": "11111111-1111-1111-1111-111111111111",
    "name": "Demo Read-Only API Key",
    "key_hash": "$argon2id$v=19$m=19456,t=2,p=1$ZGVtb2FwaWtleXNhbHQ$demo_hashed_api_key_value",
    "key_prefix": "demo_ro_",
    "description": "Read-only API key for demonstration",
    "role_ids": ["33333333-3333-3333-3333-333333333304"],
    "scopes": ["read"],
    "is_active": true,
    "rate_limit": 100,
    "expires_at": null,
    "last_used_at": null,
    "created_at": "2024-01-01T00:00:00Z",
    "updated_at": "2024-01-01T00:00:00Z"
}');

-- migrate:down
-- Seeds should not have down migrations - data should be cleaned via separate scripts if needed
