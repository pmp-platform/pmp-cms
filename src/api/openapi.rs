use utoipa::OpenApi;

use super::dto::{
    CategoryResponse, CategoryVersionResponse, CreateCategoryRequest, CreateEntityRequest,
    CreateEntityTypeRequest, CreateEnvironmentRequest, CreateRoleRequest, CreateTagRequest,
    CreateTenantRequest, CreateUserGroupRequest, CreateUserRequest, CreateWorkflowRequest,
    EntityListParams, EntityResponse, EntityTypeResponse, EntityTypeVersionResponse,
    EntityVersionResponse, EnvironmentResponse, PaginationParams, ResourcePermissionsDto,
    RoleResponse, TagAutocompleteParams, TagResponse, TenantResponse, UpdateCategoryRequest,
    UpdateEntityRequest, UpdateEntityTypeRequest, UpdateEnvironmentRequest, UpdateRoleRequest,
    UpdateTagRequest, UpdateTenantRequest, UpdateUserGroupRequest, UpdateUserRequest,
    UpdateWorkflowRequest, UserGroupResponse, UserResponse, WorkflowHistoryResponse,
    WorkflowResponse, WorkflowStepDto, WorkflowTransitionDto,
};
use crate::domain::{EntityStatus, EntityTypeRelation, FormSchema, Permission};

/// PMP-CMS API Documentation
///
/// A flexible, multi-tenant Content Management System built with Rust.
///
/// ## Features
/// - Multi-tenancy with tenant isolation
/// - Content versioning with environment promotion
/// - Flexible entity types with JSON Schema validation
/// - Workflow management with state transitions
/// - Role-based access control
#[derive(OpenApi)]
#[openapi(
    info(
        title = "PMP-CMS API",
        version = "1.0.0",
        description = "A flexible, multi-tenant Content Management System built with Rust.\n\n## API Structure\n\nAll tenant-scoped resources are accessed via:\n`/api/v1/tenants/{tenant_external_id}/...`\n\n## Versioning\n\nCategories, EntityTypes, and Entities support versioning with environment promotion.",
        license(name = "MIT"),
        contact(name = "PMP-CMS Team")
    ),
    servers(
        (url = "/api/v1", description = "API v1")
    ),
    tags(
        (name = "health", description = "Health check endpoints"),
        (name = "tenants", description = "Tenant management - multi-tenancy root"),
        (name = "environments", description = "Environment management - dev, staging, production"),
        (name = "categories", description = "Category management with versioning and hierarchy"),
        (name = "tags", description = "Tag management with autocomplete"),
        (name = "entity-types", description = "Entity type schema management with JSON Schema validation"),
        (name = "entities", description = "Entity content management with versioning and workflow"),
        (name = "users", description = "User management"),
        (name = "roles", description = "Role management with permissions"),
        (name = "user-groups", description = "User group management"),
        (name = "workflows", description = "Workflow definition and state transitions"),
        (name = "storages", description = "Storage backend management")
    ),
    components(
        schemas(
            // Tenant
            TenantResponse,
            CreateTenantRequest,
            UpdateTenantRequest,
            // Environment
            EnvironmentResponse,
            CreateEnvironmentRequest,
            UpdateEnvironmentRequest,
            // Category
            CategoryResponse,
            CategoryVersionResponse,
            CreateCategoryRequest,
            UpdateCategoryRequest,
            // Tag
            TagResponse,
            CreateTagRequest,
            UpdateTagRequest,
            TagAutocompleteParams,
            // EntityType
            EntityTypeResponse,
            EntityTypeVersionResponse,
            CreateEntityTypeRequest,
            UpdateEntityTypeRequest,
            // Entity
            EntityResponse,
            EntityVersionResponse,
            CreateEntityRequest,
            UpdateEntityRequest,
            EntityListParams,
            // User
            UserResponse,
            CreateUserRequest,
            UpdateUserRequest,
            // Role
            RoleResponse,
            CreateRoleRequest,
            UpdateRoleRequest,
            ResourcePermissionsDto,
            // UserGroup
            UserGroupResponse,
            CreateUserGroupRequest,
            UpdateUserGroupRequest,
            // Workflow
            WorkflowResponse,
            CreateWorkflowRequest,
            UpdateWorkflowRequest,
            WorkflowStepDto,
            WorkflowTransitionDto,
            WorkflowHistoryResponse,
            // Common
            PaginationParams,
            // Domain types
            EntityStatus,
            FormSchema,
            EntityTypeRelation,
            Permission,
        )
    )
)]
pub struct ApiDoc;
