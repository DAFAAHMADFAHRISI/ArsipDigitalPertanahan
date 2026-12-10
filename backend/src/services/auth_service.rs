use crate::config::AppState;
use crate::models::user::{AuthResponse, LoginRequest, RegisterRequest, UserProfile};
use crate::repositories::{audit_repo, user_repo};
use crate::utils::error::{AppError, AppResult};
use crate::utils::jwt::generate_jwt;
use crate::utils::password::{hash_password, verify_password};

pub async fn login(state: &AppState, req: LoginRequest) -> AppResult<AuthResponse> {
    let user = user_repo::find_user_by_email(&state.db, &req.email)
        .await?
        .ok_or_else(|| AppError::Unauthorized("Email atau password salah".to_string()))?;

    if !user.is_active {
        return Err(AppError::Forbidden("Akun pengguna sedang dinonaktifkan".to_string()));
    }

    let valid = verify_password(&req.password, &user.password_hash)?;
    if !valid {
        return Err(AppError::Unauthorized("Email atau password salah".to_string()));
    }

    let token = generate_jwt(
        user.id,
        &user.email,
        &user.name,
        &user.role_name,
        &state.config.jwt_secret,
        state.config.jwt_expires_in_hours,
    )?;

    let _ = audit_repo::insert_audit_log(
        &state.db,
        Some(user.id),
        "LOGIN",
        "users",
        Some(user.id),
        None,
        Some(serde_json::json!({ "email": user.email })),
    )
    .await;

    Ok(AuthResponse {
        token,
        user: user.into(),
    })
}

pub async fn register(
    state: &AppState,
    req: RegisterRequest,
    creator_role: Option<&str>,
) -> AppResult<UserProfile> {
    if user_repo::find_user_by_email(&state.db, &req.email)
        .await?
        .is_some()
    {
        return Err(AppError::Conflict("Email sudah terdaftar".to_string()));
    }

    let requested_role = req.role.as_deref().unwrap_or("pengguna");
    let final_role = if matches!(creator_role, Some("admin")) {
        requested_role
    } else {
        "pengguna"
    };

    let role = user_repo::find_role_by_name(&state.db, final_role)
        .await?
        .ok_or_else(|| AppError::BadRequest(format!("Role '{final_role}' tidak ditemukan")))?;

    let password_hash = hash_password(&req.password)?;
    let user_id = user_repo::create_user(&state.db, role.id, &req.name, &req.email, &password_hash).await?;

    let created = user_repo::find_user_by_id(&state.db, user_id)
        .await?
        .ok_or_else(|| AppError::Internal("Gagal memuat data user baru".to_string()))?;

    let _ = audit_repo::insert_audit_log(
        &state.db,
        Some(user_id),
        "REGISTER",
        "users",
        Some(user_id),
        None,
        Some(serde_json::json!({ "email": created.email, "role": created.role_name })),
    )
    .await;

    Ok(created.into())
}

pub async fn seed_default_admin_if_empty(state: &AppState) -> AppResult<()> {
    let total = user_repo::count_users(&state.db).await?;
    if total > 0 {
        return Ok(());
    }

    let admin_role = user_repo::find_role_by_name(&state.db, "admin")
        .await?
        .ok_or_else(|| AppError::Internal("Role admin belum tersedia di database".to_string()))?;

    let password_hash = hash_password("Admin123!")?;
    let user_id = user_repo::create_user(
        &state.db,
        admin_role.id,
        "Administrator Utama",
        "admin@arsip.go.id",
        &password_hash,
    )
    .await?;

    tracing::info!(
        "Default admin dibuat (id={}): email=admin@arsip.go.id, password=Admin123!",
        user_id
    );
    Ok(())
}
