use std::sync::Arc;

use axum::{middleware, routing::{get, post}, Router};
use tower_http::services::{ServeDir, ServeFile};
use tracing::info;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

use super::handlers;
use super::middleware::{cache_headers_middleware, RateLimitLayer};
use super::openapi::ApiDoc;
use crate::AppState;

pub fn create_router(state: Arc<AppState>) -> Router {
    info!("Registering API routes:");
    info!("  GET     /api/v1/health");
    info!("  GET     /api/v1/stats");
    info!("  GET     /api/v1/storages");
    info!("  GET     /api/v1/caches");
    info!("  NEST    /api/v1/tenants/:tenant_external_id/categories");
    info!("  NEST    /api/v1/tenants/:tenant_external_id/entities");
    info!("  NEST    /api/v1/tenants/:tenant_external_id/...");
    info!("  ROUTE   /api/v1/tenants");
    info!("  ROUTE   /api/v1/tenants/:tenant_external_id");

    let rate_limit_layer = RateLimitLayer::from_env();
    info!("  Rate limiting enabled (env: RATE_LIMIT_RPS, RATE_LIMIT_BURST)");

    let storage_routes = Router::new()
        .route("/", get(handlers::list_storages))
        .route("/health", get(handlers::storage_health))
        .route("/:storage_id", get(handlers::get_storage));

    let cache_routes = Router::new()
        .route("/", get(handlers::list_caches))
        .route("/health", get(handlers::cache_health))
        .route("/stats", get(handlers::cache_stats))
        .route("/clear", post(handlers::clear_cache))
        .route("/:cache_id", get(handlers::get_cache))
        .route("/:cache_id/stats", get(handlers::get_cache_stats));

    // Auth routes (not under /api/v1 but at /api/auth)
    let auth_routes = Router::new()
        .route("/login", axum::routing::post(handlers::login))
        .route("/logout", axum::routing::post(handlers::logout));

    let api_v1_routes = Router::new()
        .route("/health", get(handlers::health_check))
        .route("/stats", get(handlers::app_stats))
        .nest("/storages", storage_routes)
        .nest("/caches", cache_routes)
        // Tenant-scoped resources (must come before tenant route)
        .nest("/tenants/:tenant_external_id/users", user_routes())
        .nest("/tenants/:tenant_external_id/roles", role_routes())
        .nest("/tenants/:tenant_external_id/groups", user_group_routes())
        .nest("/tenants/:tenant_external_id/categories", category_routes())
        .nest("/tenants/:tenant_external_id/tags", tag_routes())
        .nest(
            "/tenants/:tenant_external_id/entity-types",
            entity_type_routes(),
        )
        .nest("/tenants/:tenant_external_id/entities", entity_routes())
        .nest(
            "/tenants/:tenant_external_id/environments",
            environment_routes(),
        )
        .nest(
            "/tenants/:tenant_external_id/workflows",
            workflow_routes(),
        )
        .nest(
            "/tenants/:tenant_external_id/attachment-types",
            attachment_type_routes(),
        )
        .nest(
            "/tenants/:tenant_external_id/attachments",
            attachment_routes(),
        )
        // Translation bulk export/import
        .route(
            "/tenants/:tenant_external_id/translations/export",
            get(handlers::export_translations),
        )
        .route(
            "/tenants/:tenant_external_id/translations/import",
            axum::routing::post(handlers::import_translations),
        )
        // Tenant list/create
        .route(
            "/tenants",
            get(handlers::list_tenants).post(handlers::create_tenant),
        )
        // Tenant get/update/delete
        .route(
            "/tenants/:tenant_external_id",
            get(handlers::get_tenant)
                .put(handlers::update_tenant)
                .delete(handlers::delete_tenant),
        );

    let static_service = ServeDir::new("static")
        .not_found_service(ServeFile::new("static/index.html"));

    info!("  OpenAPI documentation at /swagger-ui/");
    info!("  POST    /api/auth/login");
    info!("  POST    /api/auth/logout");

    Router::new()
        .merge(SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", ApiDoc::openapi()))
        .nest("/api/v1", api_v1_routes)
        .nest("/api/auth", auth_routes)
        .layer(middleware::from_fn(cache_headers_middleware))
        .layer(rate_limit_layer)
        .nest_service("/static", ServeDir::new("static"))
        .fallback_service(static_service)
        .with_state(state)
}

fn user_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/", get(handlers::list_users).post(handlers::create_user))
        .route(
            "/:id",
            get(handlers::get_user)
                .put(handlers::update_user)
                .delete(handlers::delete_user),
        )
}

fn role_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/", get(handlers::list_roles).post(handlers::create_role))
        .route("/initialize-defaults", post(handlers::initialize_default_roles))
        .route(
            "/:id",
            get(handlers::get_role)
                .put(handlers::update_role)
                .delete(handlers::delete_role),
        )
}

fn user_group_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route(
            "/",
            get(handlers::list_user_groups).post(handlers::create_user_group),
        )
        .route(
            "/:id",
            get(handlers::get_user_group)
                .put(handlers::update_user_group)
                .delete(handlers::delete_user_group),
        )
}

fn category_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route(
            "/",
            get(handlers::list_categories).post(handlers::create_category),
        )
        .route(
            "/:id",
            get(handlers::get_category)
                .put(handlers::update_category)
                .delete(handlers::delete_category),
        )
        .route("/:id/versions", get(handlers::list_category_versions))
        .route("/:id/versions/:version", get(handlers::get_category_version))
        .route("/:id/promote", axum::routing::post(handlers::promote_category))
        .route("/:id/demote", axum::routing::post(handlers::demote_category))
        // Translation routes
        .route(
            "/:id/translations",
            get(handlers::list_category_translations),
        )
        .route(
            "/:id/translations/:locale",
            get(handlers::get_category_translation)
                .put(handlers::upsert_category_translation)
                .delete(handlers::delete_category_translation),
        )
}

fn tag_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/", get(handlers::list_tags).post(handlers::create_tag))
        .route("/autocomplete", get(handlers::autocomplete_tags))
        .route(
            "/:id",
            get(handlers::get_tag)
                .put(handlers::update_tag)
                .delete(handlers::delete_tag),
        )
}

fn entity_type_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route(
            "/",
            get(handlers::list_entity_types).post(handlers::create_entity_type),
        )
        .route(
            "/:id",
            get(handlers::get_entity_type)
                .put(handlers::update_entity_type)
                .delete(handlers::delete_entity_type),
        )
        .route("/:id/versions", get(handlers::list_entity_type_versions))
        .route(
            "/:id/versions/:version",
            get(handlers::get_entity_type_version),
        )
        .route(
            "/:id/promote",
            axum::routing::post(handlers::promote_entity_type),
        )
        .route(
            "/:id/demote",
            axum::routing::post(handlers::demote_entity_type),
        )
}

fn entity_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route(
            "/",
            get(handlers::list_entities).post(handlers::create_entity),
        )
        // Schedule list endpoints (before /:id to avoid path conflicts)
        .route("/scheduled", get(handlers::list_scheduled_entities))
        .route("/expiring", get(handlers::list_expiring_entities))
        .route(
            "/bulk-schedule",
            axum::routing::post(handlers::bulk_schedule_entities),
        )
        .route(
            "/:id",
            get(handlers::get_entity)
                .put(handlers::update_entity)
                .delete(handlers::delete_entity),
        )
        .route("/:id/versions", get(handlers::list_entity_versions))
        .route("/:id/versions/:version", get(handlers::get_entity_version))
        .route("/:id/promote", axum::routing::post(handlers::promote_entity))
        .route("/:id/demote", axum::routing::post(handlers::demote_entity))
        // Schedule management
        .route(
            "/:id/schedule",
            axum::routing::put(handlers::set_entity_schedule)
                .delete(handlers::clear_entity_schedule),
        )
        .route("/:id/transitions", get(handlers::get_entity_transitions))
        .route(
            "/:id/transition",
            axum::routing::post(handlers::transition_entity),
        )
        .route(
            "/:id/workflow-history",
            get(handlers::get_entity_workflow_history),
        )
        // Translation routes
        .route("/:id/translations", get(handlers::list_entity_translations))
        .route(
            "/:id/translations/:locale",
            get(handlers::get_entity_translation)
                .put(handlers::upsert_entity_translation)
                .delete(handlers::delete_entity_translation),
        )
}

fn environment_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route(
            "/",
            get(handlers::list_environments).post(handlers::create_environment),
        )
        .route(
            "/:id",
            get(handlers::get_environment)
                .put(handlers::update_environment)
                .delete(handlers::delete_environment),
        )
}

fn workflow_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route(
            "/",
            get(handlers::list_workflows).post(handlers::create_workflow),
        )
        .route(
            "/:id",
            get(handlers::get_workflow)
                .put(handlers::update_workflow)
                .delete(handlers::delete_workflow),
        )
}

fn attachment_type_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route(
            "/",
            get(handlers::list_attachment_types).post(handlers::create_attachment_type),
        )
        .route(
            "/:id",
            get(handlers::get_attachment_type)
                .put(handlers::update_attachment_type)
                .delete(handlers::delete_attachment_type),
        )
}

fn attachment_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/", get(handlers::list_attachments))
        .route(
            "/upload/:attachment_type_id",
            axum::routing::post(handlers::upload_attachment),
        )
        .route(
            "/:id",
            get(handlers::get_attachment)
                .put(handlers::update_attachment)
                .delete(handlers::delete_attachment),
        )
        .route("/:id/download", get(handlers::download_attachment))
}
