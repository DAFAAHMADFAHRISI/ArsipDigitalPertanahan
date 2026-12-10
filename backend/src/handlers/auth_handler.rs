use axum::{extract::State, http::StatusCode, Json};
use validator::Validate;

use crate::config::AppState;
use crate::middleware::auth::AuthUser;
use crate::models::user::{AuthResponse, LoginRequest, RegisterRequest, UserProfile};
use crate::repositories::user_repo;
use crate::services::auth_service;
use crate::utils::error::{ApiResponse, AppError, AppResult};

pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> AppResult<Json<ApiResponse<AuthResponse>>> {
    payload
        .validate()
        .map_err(|e| AppError::Validation(e.to_string()))?;

    let result = auth_service::login(&state, payload).await?;
    Ok(ApiResponse::ok("Login berhasil", result))
}

pub async fn register(
    State(state): State<AppState>,
    Json(payload): Json<RegisterRequest>,
) -> AppResult<(StatusCode, Json<ApiResponse<UserProfile>>)> {
    payload
        .validate()
        .map_err(|e| AppError::Validation(e.to_string()))?;

    let user = auth_service::register(&state, payload, None).await?;
    Ok(ApiResponse::created("Registrasi berhasil", user))
}

pub async fn admin_create_user(
    auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<RegisterRequest>,
) -> AppResult<(StatusCode, Json<ApiResponse<UserProfile>>)> {
    auth.require_roles(&["admin"])?;
    payload
        .validate()
        .map_err(|e| AppError::Validation(e.to_string()))?;

    let user = auth_service::register(&state, payload, Some("admin")).await?;
    Ok(ApiResponse::created("Pengguna baru berhasil dibuat", user))
}

pub async fn me(
    auth: AuthUser,
    State(state): State<AppState>,
) -> AppResult<Json<ApiResponse<UserProfile>>> {
    let user = user_repo::find_user_by_id(&state.db, auth.id)
        .await?
        .ok_or_else(|| AppError::NotFound("Pengguna tidak ditemukan".to_string()))?;

    Ok(ApiResponse::ok("Profil pengguna", user.into()))
}
