use axum::{
    async_trait,
    extract::FromRequestParts,
    http::{header::AUTHORIZATION, request::Parts},
};

use crate::config::AppState;
use crate::utils::error::AppError;
use crate::utils::jwt::{verify_jwt, Claims};

#[derive(Debug, Clone)]
pub struct AuthUser {
    pub id: i64,
    pub email: String,
    pub name: String,
    pub role: String,
}

impl AuthUser {
    pub fn has_any_role(&self, allowed: &[&str]) -> bool {
        allowed.iter().any(|r| r.eq_ignore_ascii_case(&self.role))
    }

    pub fn require_roles(&self, allowed: &[&str]) -> Result<(), AppError> {
        if self.has_any_role(allowed) {
            Ok(())
        } else {
            Err(AppError::Forbidden(format!(
                "Role '{}' tidak memiliki izin untuk mengakses sumber daya ini",
                self.role
            )))
        }
    }
}

#[async_trait]
impl FromRequestParts<AppState> for AuthUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let token = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.strip_prefix("Bearer "))
            .map(str::trim)
            .ok_or_else(|| AppError::Unauthorized("Header Authorization Bearer tidak ditemukan".to_string()))?;

        let claims: Claims = verify_jwt(token, &state.config.jwt_secret)?;

        Ok(AuthUser {
            id: claims.sub,
            email: claims.email,
            name: claims.name,
            role: claims.role,
        })
    }
}
