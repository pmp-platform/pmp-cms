use std::sync::Arc;

use axum::{
    extract::{Request, State},
    http::StatusCode,
    middleware::Next,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;
use uuid::Uuid;

use crate::api::dto::CurrentUser;
use crate::domain::{Permission, Role, UserGroup};
use crate::storage::QueryParams;
use crate::AppState;

/// Resource types for permission checking
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Resource {
    Tenants,
    Environments,
    Users,
    Roles,
    UserGroups,
    Categories,
    Tags,
    EntityTypes,
    Entities,
    Workflows,
    Attachments,
    AttachmentTypes,
    Translations,
    Storages,
    Caches,
}

impl Resource {
    pub fn as_str(&self) -> &'static str {
        match self {
            Resource::Tenants => "tenants",
            Resource::Environments => "environments",
            Resource::Users => "users",
            Resource::Roles => "roles",
            Resource::UserGroups => "user_groups",
            Resource::Categories => "categories",
            Resource::Tags => "tags",
            Resource::EntityTypes => "entity_types",
            Resource::Entities => "entities",
            Resource::Workflows => "workflows",
            Resource::Attachments => "attachments",
            Resource::AttachmentTypes => "attachment_types",
            Resource::Translations => "translations",
            Resource::Storages => "storages",
            Resource::Caches => "caches",
        }
    }
}

/// Check if user has permission for a resource
pub async fn check_permission(
    state: &AppState,
    user: &CurrentUser,
    resource: Resource,
    permission: Permission,
) -> bool {
    // Get all role IDs (direct + from groups)
    let mut all_role_ids = user.role_ids.clone();

    // Add roles from user groups
    if let Ok(group_role_ids) = get_group_role_ids(state, &user.group_ids).await {
        for role_id in group_role_ids {
            if !all_role_ids.contains(&role_id) {
                all_role_ids.push(role_id);
            }
        }
    }

    // Load roles and check permissions
    if let Ok(roles) = load_roles(state, &all_role_ids).await {
        for role in roles {
            if role.has_permission(resource.as_str(), &permission) {
                return true;
            }
        }
    }

    false
}

/// Get role IDs from user groups (including inherited from parent groups)
async fn get_group_role_ids(state: &AppState, group_ids: &[Uuid]) -> Result<Vec<Uuid>, ()> {
    if group_ids.is_empty() {
        return Ok(Vec::new());
    }

    let storage = state.storage.default_storage().map_err(|_| ())?;

    let group_values = storage
        .list(UserGroup::collection_name(), &QueryParams::default())
        .await
        .map_err(|_| ())?;

    let all_groups: Vec<UserGroup> = group_values
        .into_iter()
        .filter_map(|v| serde_json::from_value(v).ok())
        .collect();

    let groups_map: std::collections::HashMap<Uuid, &UserGroup> =
        all_groups.iter().map(|g| (g.id, g)).collect();

    let mut role_ids = Vec::new();
    let mut visited = std::collections::HashSet::new();

    for group_id in group_ids {
        collect_roles_from_hierarchy(&groups_map, *group_id, &mut role_ids, &mut visited);
    }

    Ok(role_ids)
}

/// Recursively collect roles from a group and its ancestors
fn collect_roles_from_hierarchy(
    groups_map: &std::collections::HashMap<Uuid, &UserGroup>,
    group_id: Uuid,
    role_ids: &mut Vec<Uuid>,
    visited: &mut std::collections::HashSet<Uuid>,
) {
    if visited.contains(&group_id) {
        return;
    }
    visited.insert(group_id);

    if let Some(group) = groups_map.get(&group_id) {
        for role_id in &group.role_ids {
            if !role_ids.contains(role_id) {
                role_ids.push(*role_id);
            }
        }

        if let Some(parent_id) = group.parent_id {
            collect_roles_from_hierarchy(groups_map, parent_id, role_ids, visited);
        }
    }
}

/// Load roles by IDs
async fn load_roles(state: &AppState, role_ids: &[Uuid]) -> Result<Vec<Role>, ()> {
    if role_ids.is_empty() {
        return Ok(Vec::new());
    }

    let storage = state.storage.default_storage().map_err(|_| ())?;

    let role_values = storage
        .list(Role::collection_name(), &QueryParams::default())
        .await
        .map_err(|_| ())?;

    let roles: Vec<Role> = role_values
        .into_iter()
        .filter_map(|v| serde_json::from_value(v).ok())
        .filter(|r: &Role| role_ids.contains(&r.id))
        .collect();

    Ok(roles)
}

/// Create a middleware that requires a specific permission
pub fn require_permission(
    resource: Resource,
    permission: Permission,
) -> impl Fn(
    State<Arc<AppState>>,
    Request,
    Next,
) -> std::pin::Pin<Box<dyn std::future::Future<Output = Response> + Send>>
       + Clone
       + Send {
    move |State(state): State<Arc<AppState>>, request: Request, next: Next| {
        let resource = resource;
        let permission = permission.clone();

        Box::pin(async move {
            // Get current user from request extensions
            let current_user = request.extensions().get::<CurrentUser>().cloned();

            match current_user {
                Some(user) => {
                    if check_permission(&state, &user, resource, permission).await {
                        next.run(request).await
                    } else {
                        forbidden_response("Insufficient permissions")
                    }
                }
                None => unauthorized_response("Authentication required"),
            }
        })
    }
}

/// Create an unauthorized response
fn unauthorized_response(message: &str) -> Response {
    (
        StatusCode::UNAUTHORIZED,
        Json(json!({
            "error": "unauthorized",
            "message": message
        })),
    )
        .into_response()
}

/// Create a forbidden response
fn forbidden_response(message: &str) -> Response {
    (
        StatusCode::FORBIDDEN,
        Json(json!({
            "error": "forbidden",
            "message": message
        })),
    )
        .into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_resource_as_str() {
        assert_eq!(Resource::Tenants.as_str(), "tenants");
        assert_eq!(Resource::Entities.as_str(), "entities");
        assert_eq!(Resource::Workflows.as_str(), "workflows");
    }
}
