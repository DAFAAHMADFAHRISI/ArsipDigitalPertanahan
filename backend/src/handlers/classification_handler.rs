use axum::{
    extract::{Path, State},
    Json,
};
use validator::Validate;

use crate::config::AppState;
use crate::middleware::auth::AuthUser;
use crate::models::classification::{ClassificationQueueItem, VerifyClassificationRequest};
use crate::repositories::{audit_repo, classification_repo};
use crate::utils::error::{ApiResponse, AppError, AppResult};

pub async fn list_pending(
    auth: AuthUser,
    State(state): State<AppState>,
) -> AppResult<Json<ApiResponse<Vec<ClassificationQueueItem>>>> {
    auth.require_roles(&["admin", "verifikator"])?;

    let items = classification_repo::list_pending_classifications(&state.db).await?;
    Ok(ApiResponse::ok("Antrean verifikasi klasifikasi berhasil dimuat", items))
}

pub async fn verify(
    auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(payload): Json<VerifyClassificationRequest>,
) -> AppResult<Json<ApiResponse<serde_json::Value>>> {
    auth.require_roles(&["admin", "verifikator"])?;
    payload
        .validate()
        .map_err(|e| AppError::Validation(e.to_string()))?;

    if !matches!(
        payload.corrected_type.as_str(),
        "SURAT_UKUR" | "GAMBAR_UKUR" | "LAINNYA"
    ) {
        return Err(AppError::BadRequest(
            "Jenis klasifikasi harus SURAT_UKUR, GAMBAR_UKUR, atau LAINNYA".to_string(),
        ));
    }

    let item = classification_repo::get_classification_by_id(&state.db, id)
        .await?
        .ok_or_else(|| AppError::NotFound("Data klasifikasi tidak ditemukan".to_string()))?;

    let mut tx = state.db.begin().await?;
    classification_repo::verify_classification_tx(
        &mut tx,
        id,
        item.document_id,
        auth.id,
        &item.predicted_type,
        &payload.corrected_type,
        payload.is_approved,
        payload.notes.as_deref(),
    )
    .await?;

    audit_repo::insert_audit_log_tx(
        &mut tx,
        Some(auth.id),
        "VERIFY_CLASSIFICATION",
        "classifications",
        Some(id),
        Some(serde_json::json!({ "predicted_type": item.predicted_type })),
        Some(serde_json::json!({
            "corrected_type": payload.corrected_type,
            "is_approved": payload.is_approved,
            "notes": payload.notes,
        })),
        None,
        None,
    )
    .await?;

    tx.commit().await?;

    Ok(ApiResponse::ok(
        "Verifikasi klasifikasi berhasil disimpan",
        serde_json::json!({
            "classification_id": id,
            "document_id": item.document_id,
            "final_type": payload.corrected_type
        }),
    ))
}
