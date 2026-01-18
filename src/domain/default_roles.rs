use uuid::Uuid;

use super::{Permission, ResourcePermissions, Role};

/// Resources that can have permissions assigned
pub const RESOURCES: &[&str] = &[
    "tenants",
    "environments",
    "users",
    "roles",
    "groups",
    "categories",
    "tags",
    "entity_types",
    "entities",
    "workflows",
    "attachment_types",
    "attachments",
    "translations",
];

/// Default role external IDs
pub const ADMIN_ROLE_ID: &str = "admin";
pub const EDITOR_ROLE_ID: &str = "editor";
pub const AUTHOR_ROLE_ID: &str = "author";
pub const VIEWER_ROLE_ID: &str = "viewer";

/// Creates the admin role with full permissions on all resources
pub fn create_admin_role(tenant_id: Uuid) -> Role {
    let permissions = RESOURCES
        .iter()
        .map(|resource| ResourcePermissions {
            resource: (*resource).to_string(),
            permissions: vec![
                Permission::Create,
                Permission::Read,
                Permission::Update,
                Permission::Delete,
            ],
        })
        .collect();

    let mut role = Role::new(tenant_id, "Admin".to_string());
    role.external_id = ADMIN_ROLE_ID.to_string();
    role.description = Some("Full administrative access to all resources".to_string());
    role.permissions = permissions;
    role
}

/// Creates the editor role with create/read/update on content resources
pub fn create_editor_role(tenant_id: Uuid) -> Role {
    let content_resources = [
        "categories",
        "tags",
        "entity_types",
        "entities",
        "attachments",
        "translations",
    ];

    let readonly_resources = [
        "tenants",
        "environments",
        "users",
        "roles",
        "groups",
        "workflows",
        "attachment_types",
    ];

    let mut permissions: Vec<ResourcePermissions> = content_resources
        .iter()
        .map(|resource| ResourcePermissions {
            resource: (*resource).to_string(),
            permissions: vec![
                Permission::Create,
                Permission::Read,
                Permission::Update,
                Permission::Delete,
            ],
        })
        .collect();

    permissions.extend(readonly_resources.iter().map(|resource| ResourcePermissions {
        resource: (*resource).to_string(),
        permissions: vec![Permission::Read],
    }));

    let mut role = Role::new(tenant_id, "Editor".to_string());
    role.external_id = EDITOR_ROLE_ID.to_string();
    role.description = Some("Can manage all content but not system settings".to_string());
    role.permissions = permissions;
    role
}

/// Creates the author role with limited content permissions
pub fn create_author_role(tenant_id: Uuid) -> Role {
    let author_resources = ["entities", "attachments", "translations"];
    let readonly_resources = [
        "tenants",
        "environments",
        "categories",
        "tags",
        "entity_types",
        "workflows",
        "attachment_types",
    ];

    let mut permissions: Vec<ResourcePermissions> = author_resources
        .iter()
        .map(|resource| ResourcePermissions {
            resource: (*resource).to_string(),
            permissions: vec![
                Permission::Create,
                Permission::Read,
                Permission::Update,
            ],
        })
        .collect();

    permissions.extend(readonly_resources.iter().map(|resource| ResourcePermissions {
        resource: (*resource).to_string(),
        permissions: vec![Permission::Read],
    }));

    let mut role = Role::new(tenant_id, "Author".to_string());
    role.external_id = AUTHOR_ROLE_ID.to_string();
    role.description = Some("Can create and edit own content".to_string());
    role.permissions = permissions;
    role
}

/// Creates the viewer role with read-only access
pub fn create_viewer_role(tenant_id: Uuid) -> Role {
    let viewable_resources = [
        "tenants",
        "environments",
        "categories",
        "tags",
        "entity_types",
        "entities",
        "workflows",
        "attachment_types",
        "attachments",
        "translations",
    ];

    let permissions: Vec<ResourcePermissions> = viewable_resources
        .iter()
        .map(|resource| ResourcePermissions {
            resource: (*resource).to_string(),
            permissions: vec![Permission::Read],
        })
        .collect();

    let mut role = Role::new(tenant_id, "Viewer".to_string());
    role.external_id = VIEWER_ROLE_ID.to_string();
    role.description = Some("Read-only access to content".to_string());
    role.permissions = permissions;
    role
}

/// Creates all default roles for a tenant
pub fn create_default_roles(tenant_id: Uuid) -> Vec<Role> {
    vec![
        create_admin_role(tenant_id),
        create_editor_role(tenant_id),
        create_author_role(tenant_id),
        create_viewer_role(tenant_id),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_admin_has_all_permissions() {
        let tenant_id = Uuid::new_v4();
        let admin = create_admin_role(tenant_id);

        assert_eq!(admin.external_id, ADMIN_ROLE_ID);
        assert_eq!(admin.name, "Admin");

        for resource in RESOURCES {
            assert!(admin.has_permission(resource, &Permission::Create));
            assert!(admin.has_permission(resource, &Permission::Read));
            assert!(admin.has_permission(resource, &Permission::Update));
            assert!(admin.has_permission(resource, &Permission::Delete));
        }
    }

    #[test]
    fn test_editor_permissions() {
        let tenant_id = Uuid::new_v4();
        let editor = create_editor_role(tenant_id);

        assert_eq!(editor.external_id, EDITOR_ROLE_ID);

        assert!(editor.has_permission("entities", &Permission::Create));
        assert!(editor.has_permission("entities", &Permission::Delete));

        assert!(editor.has_permission("users", &Permission::Read));
        assert!(!editor.has_permission("users", &Permission::Create));
    }

    #[test]
    fn test_author_permissions() {
        let tenant_id = Uuid::new_v4();
        let author = create_author_role(tenant_id);

        assert_eq!(author.external_id, AUTHOR_ROLE_ID);

        assert!(author.has_permission("entities", &Permission::Create));
        assert!(author.has_permission("entities", &Permission::Update));
        assert!(!author.has_permission("entities", &Permission::Delete));

        assert!(author.has_permission("categories", &Permission::Read));
        assert!(!author.has_permission("categories", &Permission::Create));
    }

    #[test]
    fn test_viewer_permissions() {
        let tenant_id = Uuid::new_v4();
        let viewer = create_viewer_role(tenant_id);

        assert_eq!(viewer.external_id, VIEWER_ROLE_ID);

        assert!(viewer.has_permission("entities", &Permission::Read));
        assert!(!viewer.has_permission("entities", &Permission::Create));
        assert!(!viewer.has_permission("entities", &Permission::Update));
        assert!(!viewer.has_permission("entities", &Permission::Delete));

        assert!(!viewer.has_permission("users", &Permission::Read));
    }

    #[test]
    fn test_create_default_roles() {
        let tenant_id = Uuid::new_v4();
        let roles = create_default_roles(tenant_id);

        assert_eq!(roles.len(), 4);

        let external_ids: Vec<&str> = roles.iter().map(|r| r.external_id.as_str()).collect();
        assert!(external_ids.contains(&ADMIN_ROLE_ID));
        assert!(external_ids.contains(&EDITOR_ROLE_ID));
        assert!(external_ids.contains(&AUTHOR_ROLE_ID));
        assert!(external_ids.contains(&VIEWER_ROLE_ID));
    }
}
