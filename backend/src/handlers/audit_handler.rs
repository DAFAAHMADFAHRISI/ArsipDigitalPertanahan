use axum::{
    extract::{Query, State},
    Json,
};
use serde::Deserialize;

use crate::config::AppState;
use crate::middleware::auth::AuthUser;
use crate::models::audit::AuditLogItem;
use crate::models::document::PaginatedResponse;
use crate::repositories::audit_repo;
use crate::utils::error::{ApiResponse, AppResult};

#[derive(Deserialize)]
pub struct AuditQuery {
    pub page: Option<u64>,
    pub per_page: Option<u64>,
}

pub async fn list_audit_logs(
    auth: AuthUser,
    State(state): State<AppState>,
    Query(query): Query<AuditQuery>,
) -> AppResult<Json<ApiResponse<PaginatedResponse<AuditLogItem>>>> {
    auth.require_roles(&["admin", "verifikator"])?;

    let page = query.page.unwrap_or(1).max(1);
    let per_page = query.per_page.unwrap_or(20).clamp(1, 100);
    let offset = (page - 1) * per_page;

    let (items, total) = audit_repo::list_audit_logs(&state.db, per_page, offset).await?;
    let total_pages = ((total as f64) / (per_page as f64)).ceil().max(1.0) as u64;

    Ok(ApiResponse::ok(
        "Audit log berhasil dimuat",
        PaginatedResponse {
            items,
            total,
            page,
            per_page,
            total_pages,
        },
    ))
}
