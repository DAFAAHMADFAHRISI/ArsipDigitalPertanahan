use axum::{
    extract::{Path, State},
    Json,
};

use crate::config::AppState;
use crate::middleware::auth::AuthUser;
use crate::models::user::{RoleItem, UpdateUserRoleRequest, UserWithRole};
use crate::repositories::{audit_repo, user_repo};
use crate::utils::error::{ApiResponse, AppError, AppResult};

pub async fn list_users(
    auth: AuthUser,
    State(state): State<AppState>,
) -> AppResult<Json<ApiResponse<Vec<UserWithRole>>>> {
    auth.require_roles(&["admin"])?;
    let users = user_repo::list_users(&state.db).await?;
    Ok(ApiResponse::ok("Daftar pengguna berhasil dimuat", users))
}

pub async fn list_roles(
    auth: AuthUser,
    State(state): State<AppState>,
) -> AppResult<Json<ApiResponse<Vec<RoleItem>>>> {
    auth.require_roles(&["admin"])?;
    let roles = user_repo::list_roles(&state.db).await?;
    Ok(ApiResponse::ok("Daftar role berhasil dimuat", roles))
}

pub async fn update_user_role(
    auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<u64>,
    Json(payload): Json<UpdateUserRoleRequest>,
) -> AppResult<Json<ApiResponse<UserWithRole>>> {
    auth.require_roles(&["admin"])?;

    let existing = user_repo::find_user_by_id(&state.db, id)
        .await?
        .ok_or_else(|| AppError::NotFound("Pengguna tidak ditemukan".to_string()))?;

    user_repo::update_user_role(&state.db, id, payload.role_id, payload.is_active).await?;

    let updated = user_repo::find_user_by_id(&state.db, id)
        .await?
        .ok_or_else(|| AppError::NotFound("Pengguna tidak ditemukan".to_string()))?;

    let _ = audit_repo::insert_audit_log(
        &state.db,
        Some(auth.id),
        "UPDATE_USER_ROLE",
        "users",
        Some(id),
        Some(serde_json::json!({ "role_id": existing.role_id, "is_active": existing.is_active })),
        Some(serde_json::json!({ "role_id": updated.role_id, "is_active": updated.is_active })),
    )
    .await;

    Ok(ApiResponse::ok("Data pengguna berhasil diperbarui", updated))
}
