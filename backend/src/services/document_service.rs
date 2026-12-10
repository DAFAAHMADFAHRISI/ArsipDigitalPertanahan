use chrono::Utc;
use std::path::Path;
use uuid::Uuid;

use crate::classification::extract_land_entities;
use crate::config::AppState;
use crate::models::document::{DocumentMetadataInput, UploadDocumentResult};
use crate::repositories::{audit_repo, classification_repo, document_repo};
use crate::utils::error::{AppError, AppResult};
use crate::utils::hash::{compute_sha256_hex, generate_safe_filename};

pub struct UploadedFilePayload {
    pub original_name: String,
    pub mime_type: String,
    pub bytes: Vec<u8>,
}

pub fn validate_uploaded_file(
    file: &UploadedFilePayload,
    max_bytes: usize,
) -> AppResult<()> {
    if file.bytes.is_empty() {
        return Err(AppError::BadRequest(format!(
            "File '{}' kosong",
            file.original_name
        )));
    }

    if file.bytes.len() > max_bytes {
        return Err(AppError::BadRequest(format!(
            "Ukuran file '{}' melebihi batas maksimal {} MB",
            file.original_name,
            max_bytes / (1024 * 1024)
        )));
    }

    let ext = Path::new(&file.original_name)
        .extension()
        .and_then(|s| s.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();

    let allowed_ext = matches!(ext.as_str(), "pdf" | "jpg" | "jpeg" | "png");
    let allowed_mime = matches!(
        file.mime_type.as_str(),
        "application/pdf" | "image/jpeg" | "image/jpg" | "image/png"
    );

    if !allowed_ext || !allowed_mime {
        return Err(AppError::BadRequest(format!(
            "Format file '{}' tidak didukung. Gunakan PDF, JPG, JPEG, atau PNG.",
            file.original_name
        )));
    }

    Ok(())
}

pub async fn process_new_document_upload(
    state: &AppState,
    user_id: i64,
    file: UploadedFilePayload,
    mut metadata: DocumentMetadataInput,
) -> AppResult<UploadDocumentResult> {
    validate_uploaded_file(&file, state.config.max_upload_size_bytes)?;

    // 1. Deduplikasi SHA-256
    let sha256 = compute_sha256_hex(&file.bytes);
    if let Some(existing_doc_id) =
        document_repo::find_duplicate_by_sha256(&state.db, &sha256).await?
    {
        return Err(AppError::Conflict(format!(
            "File '{}' terdeteksi duplikat (SHA-256 sama dengan dokumen ID #{})",
            file.original_name, existing_doc_id
        )));
    }

    // 2. OCR (terpisah dari klasifikasi)
    let ocr_output = state
        .ocr
        .extract_text(&file.bytes, &file.mime_type, &file.original_name)
        .await?;

    // 3. Ekstraksi informasi pertanahan menggunakan Regex
    let extracted = extract_land_entities(&ocr_output.text);

    // Lengkapi metadata kosong dengan hasil ekstraksi otomatis
    if metadata.nomor_hak.is_none() {
        metadata.nomor_hak = extracted.nomor_hak.clone();
    }
    if metadata.jenis_hak.is_none() {
        metadata.jenis_hak = extracted.jenis_hak.clone();
    }
    if metadata.nib.is_none() {
        metadata.nib = extracted.nib.clone();
    }
    if metadata.nomor_surat_ukur.is_none() {
        metadata.nomor_surat_ukur = extracted.nomor_surat_ukur.clone();
    }
    if metadata.tahun_surat_ukur.is_none() {
        metadata.tahun_surat_ukur = extracted.tahun_surat_ukur;
    }
    if metadata.desa_kelurahan.is_none() {
        metadata.desa_kelurahan = extracted.desa_kelurahan.clone();
    }
    if metadata.kecamatan.is_none() {
        metadata.kecamatan = extracted.kecamatan.clone();
    }
    if metadata.kabupaten_kota.is_none() {
        metadata.kabupaten_kota = extracted.kabupaten_kota.clone();
    }
    if metadata.nama_pemegang_hak.is_none() {
        metadata.nama_pemegang_hak = extracted.nama_pemegang_hak.clone();
    }

    // 4. Klasifikasi dokumen & skor keyakinan
    let classification = state
        .classifier
        .classify(&ocr_output.text, &extracted, &file.original_name)
        .await;

    let threshold = state.config.classification_confidence_threshold;
    let needs_verification = classification.confidence_score < threshold || !ocr_output.success;
    let doc_status = if needs_verification {
        "PENDING_VERIFICATION"
    } else {
        "VERIFIED"
    };
    let class_status = if needs_verification {
        "PENDING"
    } else {
        "AUTO_APPROVED"
    };

    // 5. Simpan fisik file ke storage abstraction
    let now = Utc::now();
    let safe_name = generate_safe_filename(&file.original_name);
    let relative_key = format!("{}/{}/{}", now.format("%Y"), now.format("%m"), safe_name);
    let stored_path = state.storage.save(&relative_key, &file.bytes).await?;

    let document_code = format!(
        "DOC-{}-{}",
        now.format("%Y%m%d"),
        &Uuid::new_v4().to_string()[..8].to_uppercase()
    );

    // 6. Simpan ke MySQL dalam satu transaksi atomik
    let mut tx = state.db.begin().await?;

    let doc_id = document_repo::create_document_tx(
        &mut tx,
        &document_code,
        classification.predicted_type.as_str(),
        doc_status,
        user_id,
    )
    .await?;

    let meta_snapshot = serde_json::to_value(&metadata).ok();
    let version_id = document_repo::create_version_tx(
        &mut tx,
        doc_id,
        1,
        &safe_name,
        &file.original_name,
        &stored_path,
        &file.mime_type,
        file.bytes.len() as i64,
        &sha256,
        meta_snapshot,
        Some("Upload awal dokumen"),
        user_id,
    )
    .await?;

    document_repo::update_document_current_version_tx(&mut tx, doc_id, version_id).await?;
    document_repo::upsert_metadata_tx(&mut tx, doc_id, &metadata).await?;

    let extracted_json = serde_json::to_value(&extracted).unwrap_or(serde_json::Value::Null);
    classification_repo::create_classification_tx(
        &mut tx,
        doc_id,
        version_id,
        &ocr_output.text,
        extracted_json,
        classification.predicted_type.as_str(),
        classification.confidence_score,
        &classification.engine_name,
        needs_verification,
        class_status,
    )
    .await?;

    audit_repo::insert_audit_log_tx(
        &mut tx,
        Some(user_id),
        "UPLOAD_DOCUMENT",
        "documents",
        Some(doc_id),
        None,
        Some(serde_json::json!({
            "document_code": document_code,
            "predicted_type": classification.predicted_type.as_str(),
            "confidence_score": classification.confidence_score,
            "needs_verification": needs_verification,
        })),
        None,
        None,
    )
    .await?;

    tx.commit().await?;

    Ok(UploadDocumentResult {
        document_id: doc_id,
        document_code,
        original_file_name: file.original_name,
        predicted_type: classification.predicted_type.as_str().to_string(),
        confidence_score: classification.confidence_score,
        status: doc_status.to_string(),
        needs_verification,
    })
}

pub async fn upload_new_version(
    state: &AppState,
    user_id: i64,
    document_id: i64,
    file: UploadedFilePayload,
    change_note: Option<String>,
) -> AppResult<i64> {
    validate_uploaded_file(&file, state.config.max_upload_size_bytes)?;

    let existing = document_repo::get_document_by_id(&state.db, document_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Dokumen tidak ditemukan".to_string()))?;

    let sha256 = compute_sha256_hex(&file.bytes);
    let now = Utc::now();
    let safe_name = generate_safe_filename(&file.original_name);
    let relative_key = format!("{}/{}/{}", now.format("%Y"), now.format("%m"), safe_name);
    let stored_path = state.storage.save(&relative_key, &file.bytes).await?;

    let mut tx = state.db.begin().await?;
    let next_ver = document_repo::get_next_version_number_tx(&mut tx, document_id).await?;

    let snapshot = serde_json::json!({
        "nomor_hak": existing.nomor_hak,
        "jenis_hak": existing.jenis_hak,
        "nib": existing.nib,
        "nomor_surat_ukur": existing.nomor_surat_ukur,
        "tahun_surat_ukur": existing.tahun_surat_ukur,
        "desa_kelurahan": existing.desa_kelurahan,
        "kecamatan": existing.kecamatan,
        "kabupaten_kota": existing.kabupaten_kota,
        "nama_pemegang_hak": existing.nama_pemegang_hak,
        "keterangan": existing.keterangan,
    });

    let version_id = document_repo::create_version_tx(
        &mut tx,
        document_id,
        next_ver,
        &safe_name,
        &file.original_name,
        &stored_path,
        &file.mime_type,
        file.bytes.len() as i64,
        &sha256,
        Some(snapshot),
        change_note.as_deref().or(Some("Pembaruan versi file")),
        user_id,
    )
    .await?;

    document_repo::update_document_current_version_tx(&mut tx, document_id, version_id).await?;

    audit_repo::insert_audit_log_tx(
        &mut tx,
        Some(user_id),
        "NEW_VERSION",
        "documents",
        Some(document_id),
        None,
        Some(serde_json::json!({
            "version_number": next_ver,
            "original_file_name": file.original_name,
            "change_note": change_note,
        })),
        None,
        None,
    )
    .await?;

    tx.commit().await?;
    Ok(version_id)
}

pub async fn restore_version(
    state: &AppState,
    user_id: i64,
    document_id: i64,
    target_version_id: i64,
) -> AppResult<i64> {
    let target = document_repo::get_version_by_id(&state.db, document_id, target_version_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Versi dokumen tidak ditemukan".to_string()))?;

    let bytes = state.storage.read(&target.file_path).await?;
    let now = Utc::now();
    let safe_name = generate_safe_filename(&target.original_file_name);
    let relative_key = format!("{}/{}/{}", now.format("%Y"), now.format("%m"), safe_name);
    let stored_path = state.storage.save(&relative_key, &bytes).await?;

    let mut tx = state.db.begin().await?;
    let next_ver = document_repo::get_next_version_number_tx(&mut tx, document_id).await?;
    let note = format!("Pemulihan dari versi v{}", target.version_number);

    let new_version_id = document_repo::create_version_tx(
        &mut tx,
        document_id,
        next_ver,
        &safe_name,
        &target.original_file_name,
        &stored_path,
        &target.mime_type,
        target.file_size,
        &target.sha256_hash,
        target.metadata_snapshot.clone(),
        Some(&note),
        user_id,
    )
    .await?;

    document_repo::update_document_current_version_tx(&mut tx, document_id, new_version_id).await?;

    // Jika versi lama memiliki snapshot metadata, pulihkan juga metadatanya
    if let Some(snap) = target.metadata_snapshot {
        if let Ok(meta) = serde_json::from_value::<DocumentMetadataInput>(snap) {
            document_repo::upsert_metadata_tx(&mut tx, document_id, &meta).await?;
        }
    }

    audit_repo::insert_audit_log_tx(
        &mut tx,
        Some(user_id),
        "RESTORE_VERSION",
        "documents",
        Some(document_id),
        Some(serde_json::json!({ "restored_from_version": target.version_number })),
        Some(serde_json::json!({ "new_version_number": next_ver })),
        None,
        None,
    )
    .await?;

    tx.commit().await?;
    Ok(new_version_id)
}
