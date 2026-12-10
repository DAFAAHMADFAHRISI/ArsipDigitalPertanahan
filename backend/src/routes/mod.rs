use axum::{
    extract::DefaultBodyLimit,
    routing::{get, patch, post, put},
    Router,
};

use crate::config::AppState;
use crate::handlers::{
    audit_handler, auth_handler, classification_handler, dashboard_handler, document_handler,
    user_handler,
};

pub fn api_router(max_upload_size_bytes: usize) -> Router<AppState> {
    let v1 = Router::new()
        // Auth
        .route("/auth/login", post(auth_handler::login))
        .route("/auth/register", post(auth_handler::register))
        .route("/auth/me", get(auth_handler::me))
        // Dashboard
        .route("/dashboard/statistics", get(dashboard_handler::get_statistics))
        // Documents
        .route("/documents/upload", post(document_handler::upload_documents))
        .route("/documents", get(document_handler::list_documents))
        .route("/documents/:id", get(document_handler::get_document))
        .route("/documents/:id/metadata", put(document_handler::update_metadata))
        .route("/documents/:id/preview", get(document_handler::preview_document))
        .route(
            "/documents/:id/versions",
            get(document_handler::list_versions).post(document_handler::create_version),
        )
        .route(
            "/documents/:id/restore/:version_id",
            post(document_handler::restore_version),
        )
        // Classifications & Verification
        .route("/classifications/pending", get(classification_handler::list_pending))
        .route("/classifications/:id/verify", post(classification_handler::verify))
        // Audit & Users
        .route("/audit-logs", get(audit_handler::list_audit_logs))
        .route(
            "/users",
            get(user_handler::list_users).post(auth_handler::admin_create_user),
        )
        .route("/users/:id/role", patch(user_handler::update_user_role))
        .route("/roles", get(user_handler::list_roles))
        .layer(DefaultBodyLimit::max(max_upload_size_bytes * 4));

    Router::new().nest("/api/v1", v1)
}
