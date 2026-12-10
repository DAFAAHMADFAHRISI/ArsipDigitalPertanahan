use axum::{
    body::Body,
    extract::{Multipart, Path, Query, State},
    http::{header, HeaderMap, StatusCode},
    response::Response,
    Json,
};
use validator::Validate;

use crate::config::AppState;
use crate::middleware::auth::AuthUser;
use crate::models::document::{
    DocumentListItem, DocumentMetadataInput, DocumentSearchQuery, DocumentVersionItem,
    PaginatedResponse, UploadDocumentResult,
};
use crate::repositories::{audit_repo, document_repo};
use crate::services::document_service::{self, UploadedFilePayload};
use crate::utils::error::{ApiResponse, AppError, AppResult};

pub async fn upload_documents(
    auth: AuthUser,
    State(state): State<AppState>,
    mut multipart: Multipart,
) -> AppResult<(StatusCode, Json<ApiResponse<Vec<UploadDocumentResult>>>)> {
    auth.require_roles(&["admin", "petugas"])?;

    let mut files: Vec<UploadedFilePayload> = Vec::new();
    let mut metadata = DocumentMetadataInput::default();

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| AppError::BadRequest(format!("Gagal membaca multipart field: {e}")))?
    {
        let name = field.name().unwrap_or_default().to_string();
        if name == "metadata" {
            let text = field
                .text()
                .await
                .map_err(|e| AppError::BadRequest(format!("Metadata tidak valid: {e}")))?;
            if !text.trim().is_empty() {
                metadata = serde_json::from_str(&text)
                    .map_err(|e| AppError::BadRequest(format!("Format JSON metadata salah: {e}")))?;
                metadata
                    .validate()
                    .map_err(|e| AppError::Validation(e.to_string()))?;
            }
        } else if name == "files" || name == "file" {
            let original_name = field
                .file_name()
                .unwrap_or("dokumen.pdf")
                .to_string();
            let mime_type = field
                .content_type()
                .map(|s| s.to_string())
                .unwrap_or_else(|| {
                    mime_guess::from_path(&original_name)
                        .first_or_octet_stream()
                        .to_string()
                });
            let bytes = field
                .bytes()
                .await
                .map_err(|e| AppError::BadRequest(format!("Gagal membaca file: {e}")))?
                .to_vec();

            files.push(UploadedFilePayload {
                original_name,
                mime_type,
                bytes,
            });
        }
    }

    if files.is_empty() {
        return Err(AppError::BadRequest(
            "Minimal satu file harus diunggah pada field 'files'".to_string(),
        ));
    }

    let mut results = Vec::with_capacity(files.len());
    for file in files {
        let res = document_service::process_new_document_upload(
            &state,
            auth.id,
            file,
            metadata.clone(),
        )
        .await?;
        results.push(res);
    }

    Ok(ApiResponse::created(
        format!("{} dokumen berhasil diunggah dan diproses", results.len()),
        results,
    ))
}

pub async fn list_documents(
    _auth: AuthUser,
    State(state): State<AppState>,
    Query(query): Query<DocumentSearchQuery>,
) -> AppResult<Json<ApiResponse<PaginatedResponse<DocumentListItem>>>> {
    let page = query.page.unwrap_or(1).max(1);
    let per_page = query.per_page.unwrap_or(10).clamp(1, 100);
    let offset = (page - 1) * per_page;

    let (items, total) = document_repo::search_documents(&state.db, &query, per_page, offset).await?;
    let total_pages = ((total as f64) / (per_page as f64)).ceil().max(1.0) as u64;

    Ok(ApiResponse::ok(
        "Daftar dokumen berhasil dimuat",
        PaginatedResponse {
            items,
            total,
            page,
            per_page,
            total_pages,
        },
    ))
}

pub async fn get_document(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<u64>,
) -> AppResult<Json<ApiResponse<DocumentListItem>>> {
    let doc = document_repo::get_document_by_id(&state.db, id)
        .await?
        .ok_or_else(|| AppError::NotFound("Dokumen tidak ditemukan".to_string()))?;

    Ok(ApiResponse::ok("Detail dokumen berhasil dimuat", doc))
}

pub async fn update_metadata(
    auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<u64>,
    Json(payload): Json<DocumentMetadataInput>,
) -> AppResult<Json<ApiResponse<DocumentListItem>>> {
    auth.require_roles(&["admin", "petugas", "verifikator"])?;
    payload
        .validate()
        .map_err(|e| AppError::Validation(e.to_string()))?;

    let existing = document_repo::get_document_by_id(&state.db, id)
        .await?
        .ok_or_else(|| AppError::NotFound("Dokumen tidak ditemukan".to_string()))?;

    let mut tx = state.db.begin().await?;
    document_repo::upsert_metadata_tx(&mut tx, id, &payload).await?;
    audit_repo::insert_audit_log_tx(
        &mut tx,
        Some(auth.id),
        "UPDATE_METADATA",
        "documents",
        Some(id),
        Some(serde_json::json!({
            "nomor_hak": existing.nomor_hak,
            "nib": existing.nib,
            "nomor_surat_ukur": existing.nomor_surat_ukur,
            "nama_pemegang_hak": existing.nama_pemegang_hak,
        })),
        serde_json::to_value(&payload).ok(),
        None,
        None,
    )
    .await?;
    tx.commit().await?;

    let updated = document_repo::get_document_by_id(&state.db, id)
        .await?
        .ok_or_else(|| AppError::NotFound("Dokumen tidak ditemukan".to_string()))?;

    Ok(ApiResponse::ok("Metadata dokumen berhasil diperbarui", updated))
}

pub async fn preview_document(
    auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<u64>,
    Query(params): Query<std::collections::HashMap<String, String>>,
) -> AppResult<Response> {
    let doc = document_repo::get_document_by_id(&state.db, id)
        .await?
        .ok_or_else(|| AppError::NotFound("Dokumen tidak ditemukan".to_string()))?;

    let version_id = doc
        .current_version_id
        .ok_or_else(|| AppError::NotFound("Versi aktif dokumen tidak tersedia".to_string()))?;

    let version = document_repo::get_version_by_id(&state.db, id, version_id)
        .await?
        .ok_or_else(|| AppError::NotFound("File versi tidak ditemukan".to_string()))?;

    let wants_download = params.get("download").map(|v| v == "true").unwrap_or(false);
    if wants_download {
        auth.require_roles(&["admin", "petugas", "verifikator"])?;
    }

    let bytes = state.storage.read(&version.file_path).await?;
    let disposition = if wants_download {
        format!("attachment; filename=\"{}\"", version.original_file_name)
    } else {
        format!("inline; filename=\"{}\"", version.original_file_name)
    };

    let action = if wants_download { "DOWNLOAD_DOCUMENT" } else { "PREVIEW_DOCUMENT" };
    let _ = audit_repo::insert_audit_log(
        &state.db,
        Some(auth.id),
        action,
        "documents",
        Some(id),
        None,
        Some(serde_json::json!({ "version_id": version_id })),
    )
    .await;

    let mut headers = HeaderMap::new();
    headers.insert(
        header::CONTENT_TYPE,
        version.mime_type.parse().unwrap_or_else(|_| "application/octet-stream".parse().unwrap()),
    );
    headers.insert(
        header::CONTENT_DISPOSITION,
        disposition.parse().unwrap_or_else(|_| "inline".parse().unwrap()),
    );

    Ok((StatusCode::OK, headers, Body::from(bytes)).into_response())
}

use axum::response::IntoResponse;

pub async fn list_versions(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<u64>,
) -> AppResult<Json<ApiResponse<Vec<DocumentVersionItem>>>> {
    let versions = document_repo::list_document_versions(&state.db, id).await?;
    Ok(ApiResponse::ok("Riwayat versi dokumen berhasil dimuat", versions))
}

pub async fn create_version(
    auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<u64>,
    mut multipart: Multipart,
) -> AppResult<(StatusCode, Json<ApiResponse<serde_json::Value>>)> {
    auth.require_roles(&["admin", "petugas"])?;

    let mut file_payload: Option<UploadedFilePayload> = None;
    let mut change_note: Option<String> = None;

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| AppError::BadRequest(format!("Gagal membaca multipart: {e}")))?
    {
        let name = field.name().unwrap_or_default().to_string();
        if name == "change_note" {
            change_note = field.text().await.ok().filter(|s| !s.trim().is_empty());
        } else if name == "file" || name == "files" {
            let original_name = field.file_name().unwrap_or("dokumen.pdf").to_string();
            let mime_type = field
                .content_type()
                .map(|s| s.to_string())
                .unwrap_or_else(|| "application/pdf".to_string());
            let bytes = field
                .bytes()
                .await
                .map_err(|e| AppError::BadRequest(format!("Gagal membaca file: {e}")))?
                .to_vec();
            file_payload = Some(UploadedFilePayload {
                original_name,
                mime_type,
                bytes,
            });
        }
    }

    let payload = file_payload
        .ok_or_else(|| AppError::BadRequest("File versi baru wajib diunggah".to_string()))?;

    let version_id =
        document_service::upload_new_version(&state, auth.id, id, payload, change_note).await?;

    Ok(ApiResponse::created(
        "Versi baru dokumen berhasil disimpan",
        serde_json::json!({ "version_id": version_id }),
    ))
}

pub async fn restore_version(
    auth: AuthUser,
    State(state): State<AppState>,
    Path((id, version_id)): Path<(u64, u64)>,
) -> AppResult<(StatusCode, Json<ApiResponse<serde_json::Value>>)> {
    auth.require_roles(&["admin", "petugas"])?;

    let new_version_id =
        document_service::restore_version(&state, auth.id, id, version_id).await?;

    Ok(ApiResponse::created(
        "Versi dokumen berhasil dipulihkan sebagai versi baru",
        serde_json::json!({ "new_version_id": new_version_id }),
    ))
}
