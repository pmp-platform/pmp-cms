use std::sync::Arc;

use axum::{middleware, routing::{get, post}, Router};
use tower_http::compression::CompressionLayer;
use tower_http::services::{ServeDir, ServeFile};
use tracing::info;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

use super::handlers;
use super::middleware::{
    auth_middleware, cache_headers_middleware, cdn_headers_middleware, optional_auth_middleware,
    security_headers_middleware, RateLimitLayer,
};
use super::openapi::ApiDoc;
use crate::AppState;

/// Public API routes (no authentication required)
fn public_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/entities", get(handlers::public_list_entities))
        .route("/entities/:id", get(handlers::public_get_entity))
        .route("/categories", get(handlers::public_list_categories))
        .route("/categories/:id", get(handlers::public_get_category))
        .route("/tags", get(handlers::public_list_tags))
        .route("/tags/:id", get(handlers::public_get_tag))
        .route("/attachments/:id/download", get(handlers::public_download_attachment))
        .route("/views/:view_id/output", get(handlers::public_get_view_output))
}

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
    info!("  NEST    /api/v1/public/tenants/:tenant_external_id (no auth)");

    let rate_limit_layer = RateLimitLayer::from_env();
    let public_rate_limit_layer = RateLimitLayer::public_from_env();
    info!("  Rate limiting enabled (env: RATE_LIMIT_RPS, RATE_LIMIT_BURST)");
    info!("  Public rate limiting enabled (env: PUBLIC_RATE_LIMIT_RPS, PUBLIC_RATE_LIMIT_BURST)");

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

    // CDN management routes (requires authentication)
    let cdn_routes = Router::new()
        .route("/invalidate", post(handlers::invalidate_cdn_cache))
        .route("/batch-invalidate", post(handlers::batch_invalidate_cdn_cache))
        .route_layer(middleware::from_fn_with_state(state.clone(), auth_middleware));

    // Auth routes (not under /api/v1 but at /api/auth)
    let auth_routes = Router::new()
        .route("/login", axum::routing::post(handlers::login))
        .route("/logout", axum::routing::post(handlers::logout));

    // Tenant-scoped routes with optional auth (for permission checking in handlers)
    let tenant_scoped_routes = Router::new()
        .nest("/users", user_routes())
        .nest("/roles", role_routes())
        .nest("/groups", user_group_routes())
        .nest("/namespaces", namespace_routes())
        .nest("/categories", category_routes())
        .nest("/tags", tag_routes())
        .nest("/entity-types", entity_type_routes())
        .nest("/entities", entity_routes())
        .nest("/environments", environment_routes())
        .nest("/workflows", workflow_routes())
        .nest("/attachment-types", attachment_type_routes())
        .nest("/attachments", attachment_routes())
        .nest("/audit-logs", audit_routes())
        .nest("/api-keys", api_key_routes())
        .nest("/webhooks", webhook_routes())
        .nest("/views", view_routes())
        .nest("/backup", backup_routes())
        .nest("/jobs", job_routes())
        .route("/translations/export", get(handlers::export_translations))
        .route(
            "/translations/import",
            axum::routing::post(handlers::import_translations),
        )
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            optional_auth_middleware,
        ));

    // Public routes with separate rate limiting (no auth)
    let public_tenant_routes = public_routes()
        .layer(public_rate_limit_layer);

    let api_v1_routes = Router::new()
        .route("/health", get(handlers::health_check))
        .route("/stats", get(handlers::app_stats))
        .nest("/storages", storage_routes)
        .nest("/caches", cache_routes)
        .nest("/cdn", cdn_routes)
        // Public routes (no auth, separate rate limiting)
        .nest("/public/tenants/:tenant_external_id", public_tenant_routes)
        // Tenant-scoped resources with auth
        .nest("/tenants/:tenant_external_id", tenant_scoped_routes)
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

    info!("  Compression enabled (gzip, br)");

    Router::new()
        .merge(SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", ApiDoc::openapi()))
        .nest("/api/v1", api_v1_routes)
        .nest("/api/auth", auth_routes)
        .layer(CompressionLayer::new())
        .layer(middleware::from_fn(cdn_headers_middleware))
        .layer(middleware::from_fn(security_headers_middleware))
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

fn namespace_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route(
            "/",
            get(handlers::list_namespaces).post(handlers::create_namespace),
        )
        .route(
            "/:id",
            get(handlers::get_namespace)
                .put(handlers::update_namespace)
                .delete(handlers::delete_namespace),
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

fn audit_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/", get(handlers::list_audit_logs))
        .route("/:id", get(handlers::get_audit_log))
}

fn api_key_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route(
            "/",
            get(handlers::list_api_keys).post(handlers::create_api_key),
        )
        .route(
            "/:id",
            get(handlers::get_api_key)
                .put(handlers::update_api_key)
                .delete(handlers::delete_api_key),
        )
        .route("/:id/revoke", post(handlers::revoke_api_key))
}

fn webhook_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route(
            "/",
            get(handlers::list_webhooks).post(handlers::create_webhook),
        )
        .route(
            "/:id",
            get(handlers::get_webhook)
                .put(handlers::update_webhook)
                .delete(handlers::delete_webhook),
        )
        .route("/:id/test", post(handlers::test_webhook))
        .route("/:id/regenerate-secret", post(handlers::regenerate_secret))
        .route("/deliveries", get(handlers::list_deliveries))
        .route("/deliveries/:id", get(handlers::get_delivery))
        .route("/deliveries/:id/retry", post(handlers::retry_delivery))
}

fn view_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/", get(handlers::list_views).post(handlers::create_view))
        .route(
            "/:view_id",
            get(handlers::get_view)
                .put(handlers::update_view)
                .delete(handlers::delete_view),
        )
        // Fields
        .route(
            "/:view_id/fields",
            get(handlers::list_view_fields).post(handlers::create_view_field),
        )
        .route(
            "/:view_id/fields/:field_id",
            axum::routing::put(handlers::update_view_field)
                .delete(handlers::delete_view_field),
        )
        // Triggers
        .route(
            "/:view_id/triggers",
            get(handlers::list_view_triggers).post(handlers::create_view_trigger),
        )
        .route(
            "/:view_id/triggers/:trigger_id",
            axum::routing::put(handlers::update_view_trigger)
                .delete(handlers::delete_view_trigger),
        )
        // Output
        .route("/:view_id/output", get(handlers::get_view_output))
        .route("/:view_id/regenerate", post(handlers::regenerate_view))
}

fn backup_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/export", post(handlers::export_backup))
        .route("/import", post(handlers::import_backup))
        .route("/validate", post(handlers::validate_backup))
}

fn job_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/", get(handlers::list_jobs).post(handlers::create_job))
        .route("/stats", get(handlers::get_job_stats))
        .route("/:id", get(handlers::get_job))
        .route("/:id/cancel", post(handlers::cancel_job))
        .route("/:id/retry", post(handlers::retry_job))
        .route("/:id/execute", post(handlers::execute_job))
}
