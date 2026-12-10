use axum::{extract::State, Json};

use crate::config::AppState;
use crate::middleware::auth::AuthUser;
use crate::models::audit::DashboardStatistics;
use crate::repositories::audit_repo;
use crate::utils::error::{ApiResponse, AppResult};

pub async fn get_statistics(
    _auth: AuthUser,
    State(state): State<AppState>,
) -> AppResult<Json<ApiResponse<DashboardStatistics>>> {
    let (total_documents, total_surat_ukur, total_gambar_ukur, pending_verification) =
        audit_repo::get_dashboard_counts(&state.db).await?;
    let documents_by_type_year = audit_repo::get_documents_by_type_and_year(&state.db).await?;
    let recent_uploads = audit_repo::get_recent_uploads(&state.db, 8).await?;
    let user_activity_stats = audit_repo::get_user_activity_stats(&state.db).await?;

    Ok(ApiResponse::ok(
        "Statistik dashboard berhasil dimuat",
        DashboardStatistics {
            total_documents,
            total_surat_ukur,
            total_gambar_ukur,
            pending_verification,
            documents_by_type_year,
            recent_uploads,
            user_activity_stats,
        },
    ))
}
