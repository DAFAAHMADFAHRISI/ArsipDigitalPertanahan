use sqlx::{MySql, MySqlPool, QueryBuilder, Transaction};

use crate::models::document::{
    DocumentListItem, DocumentMetadataInput, DocumentSearchQuery, DocumentVersionItem,
};
use crate::utils::error::AppResult;

pub async fn find_duplicate_by_sha256(pool: &MySqlPool, sha256: &str) -> AppResult<Option<u64>> {
    let row: Option<(u64,)> = sqlx::query_as(
        "SELECT document_id FROM document_versions WHERE sha256_hash = ? LIMIT 1",
    )
    .bind(sha256)
    .fetch_optional(pool)
    .await?;

    Ok(row.map(|r| r.0))
}

pub async fn create_document_tx(
    tx: &mut Transaction<'_, MySql>,
    document_code: &str,
    document_type: &str,
    status: &str,
    uploaded_by: u64,
) -> AppResult<u64> {
    let res = sqlx::query(
        r#"
        INSERT INTO documents (document_code, document_type, status, uploaded_by)
        VALUES (?, ?, ?, ?)
        "#,
    )
    .bind(document_code)
    .bind(document_type)
    .bind(status)
    .bind(uploaded_by)
    .execute(&mut **tx)
    .await?;

    Ok(res.last_insert_id())
}

pub async fn create_version_tx(
    tx: &mut Transaction<'_, MySql>,
    document_id: u64,
    version_number: u32,
    stored_file_name: &str,
    original_file_name: &str,
    file_path: &str,
    mime_type: &str,
    file_size: u64,
    sha256_hash: &str,
    metadata_snapshot: Option<serde_json::Value>,
    change_note: Option<&str>,
    created_by: u64,
) -> AppResult<u64> {
    let res = sqlx::query(
        r#"
        INSERT INTO document_versions
            (document_id, version_number, stored_file_name, original_file_name,
             file_path, mime_type, file_size, sha256_hash, metadata_snapshot, change_note, created_by)
        VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(document_id)
    .bind(version_number)
    .bind(stored_file_name)
    .bind(original_file_name)
    .bind(file_path)
    .bind(mime_type)
    .bind(file_size)
    .bind(sha256_hash)
    .bind(metadata_snapshot)
    .bind(change_note)
    .bind(created_by)
    .execute(&mut **tx)
    .await?;

    Ok(res.last_insert_id())
}

pub async fn update_document_current_version_tx(
    tx: &mut Transaction<'_, MySql>,
    document_id: u64,
    version_id: u64,
) -> AppResult<()> {
    sqlx::query("UPDATE documents SET current_version_id = ? WHERE id = ?")
        .bind(version_id)
        .bind(document_id)
        .execute(&mut **tx)
        .await?;

    Ok(())
}

pub async fn upsert_metadata_tx(
    tx: &mut Transaction<'_, MySql>,
    document_id: u64,
    meta: &DocumentMetadataInput,
) -> AppResult<()> {
    sqlx::query(
        r#"
        INSERT INTO document_metadata
            (document_id, nomor_hak, jenis_hak, nib, nomor_surat_ukur, tahun_surat_ukur,
             desa_kelurahan, kecamatan, kabupaten_kota, nama_pemegang_hak, keterangan)
        VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
        ON DUPLICATE KEY UPDATE
            nomor_hak = VALUES(nomor_hak),
            jenis_hak = VALUES(jenis_hak),
            nib = VALUES(nib),
            nomor_surat_ukur = VALUES(nomor_surat_ukur),
            tahun_surat_ukur = VALUES(tahun_surat_ukur),
            desa_kelurahan = VALUES(desa_kelurahan),
            kecamatan = VALUES(kecamatan),
            kabupaten_kota = VALUES(kabupaten_kota),
            nama_pemegang_hak = VALUES(nama_pemegang_hak),
            keterangan = VALUES(keterangan)
        "#,
    )
    .bind(document_id)
    .bind(&meta.nomor_hak)
    .bind(&meta.jenis_hak)
    .bind(&meta.nib)
    .bind(&meta.nomor_surat_ukur)
    .bind(meta.tahun_surat_ukur)
    .bind(&meta.desa_kelurahan)
    .bind(&meta.kecamatan)
    .bind(&meta.kabupaten_kota)
    .bind(&meta.nama_pemegang_hak)
    .bind(&meta.keterangan)
    .execute(&mut **tx)
    .await?;

    Ok(())
}

pub async fn search_documents(
    pool: &MySqlPool,
    params: &DocumentSearchQuery,
    limit: u64,
    offset: u64,
) -> AppResult<(Vec<DocumentListItem>, i64)> {
    let mut count_qb: QueryBuilder<MySql> = QueryBuilder::new(
        "SELECT COUNT(*) FROM documents d LEFT JOIN document_metadata dm ON dm.document_id = d.id WHERE 1=1",
    );
    apply_filters(&mut count_qb, params);

    let total: (i64,) = count_qb.build_query_as().fetch_one(pool).await?;

    let mut qb: QueryBuilder<MySql> = QueryBuilder::new(
        r#"
        SELECT d.id, d.document_code, d.document_type, d.status, d.current_version_id,
               dv.version_number, dv.original_file_name, dv.mime_type, dv.file_size,
               d.uploaded_by, u.name AS uploader_name,
               dm.nomor_hak, dm.jenis_hak, dm.nib, dm.nomor_surat_ukur, dm.tahun_surat_ukur,
               dm.desa_kelurahan, dm.kecamatan, dm.kabupaten_kota, dm.nama_pemegang_hak, dm.keterangan,
               CAST(c.confidence_score AS DOUBLE) AS confidence_score,
               d.created_at, d.updated_at
        FROM documents d
        INNER JOIN users u ON u.id = d.uploaded_by
        LEFT JOIN document_versions dv ON dv.id = d.current_version_id
        LEFT JOIN document_metadata dm ON dm.document_id = d.id
        LEFT JOIN classifications c ON c.document_id = d.id AND c.version_id = d.current_version_id
        WHERE 1=1
        "#,
    );
    apply_filters(&mut qb, params);
    qb.push(" ORDER BY d.created_at DESC LIMIT ");
    qb.push_bind(limit);
    qb.push(" OFFSET ");
    qb.push_bind(offset);

    let items = qb.build_query_as::<DocumentListItem>().fetch_all(pool).await?;

    Ok((items, total.0))
}

fn apply_filters<'a>(qb: &mut QueryBuilder<'a, MySql>, params: &'a DocumentSearchQuery) {
    if let Some(q) = params.q.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        let like = format!("%{q}%");
        qb.push(" AND (d.document_code LIKE ");
        qb.push_bind(like.clone());
        qb.push(" OR dm.nomor_hak LIKE ");
        qb.push_bind(like.clone());
        qb.push(" OR dm.nib LIKE ");
        qb.push_bind(like.clone());
        qb.push(" OR dm.nomor_surat_ukur LIKE ");
        qb.push_bind(like.clone());
        qb.push(" OR dm.nama_pemegang_hak LIKE ");
        qb.push_bind(like);
        qb.push(")");
    }

    if let Some(v) = params.nomor_hak.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        qb.push(" AND dm.nomor_hak LIKE ");
        qb.push_bind(format!("%{v}%"));
    }
    if let Some(v) = params.nib.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        qb.push(" AND dm.nib LIKE ");
        qb.push_bind(format!("%{v}%"));
    }
    if let Some(v) = params.nomor_surat_ukur.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        qb.push(" AND dm.nomor_surat_ukur LIKE ");
        qb.push_bind(format!("%{v}%"));
    }
    if let Some(v) = params.nama_pemegang_hak.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        qb.push(" AND dm.nama_pemegang_hak LIKE ");
        qb.push_bind(format!("%{v}%"));
    }
    if let Some(v) = params.document_type.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        qb.push(" AND d.document_type = ");
        qb.push_bind(v.to_string());
    }
    if let Some(v) = params.jenis_hak.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        qb.push(" AND dm.jenis_hak = ");
        qb.push_bind(v.to_string());
    }
    if let Some(tahun) = params.tahun {
        qb.push(" AND dm.tahun_surat_ukur = ");
        qb.push_bind(tahun);
    }
    if let Some(v) = params.desa_kelurahan.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        qb.push(" AND dm.desa_kelurahan LIKE ");
        qb.push_bind(format!("%{v}%"));
    }
    if let Some(v) = params.kecamatan.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        qb.push(" AND dm.kecamatan LIKE ");
        qb.push_bind(format!("%{v}%"));
    }
    if let Some(v) = params.status.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        qb.push(" AND d.status = ");
        qb.push_bind(v.to_string());
    }
}

pub async fn get_document_by_id(pool: &MySqlPool, id: u64) -> AppResult<Option<DocumentListItem>> {
    let item = sqlx::query_as::<_, DocumentListItem>(
        r#"
        SELECT d.id, d.document_code, d.document_type, d.status, d.current_version_id,
               dv.version_number, dv.original_file_name, dv.mime_type, dv.file_size,
               d.uploaded_by, u.name AS uploader_name,
               dm.nomor_hak, dm.jenis_hak, dm.nib, dm.nomor_surat_ukur, dm.tahun_surat_ukur,
               dm.desa_kelurahan, dm.kecamatan, dm.kabupaten_kota, dm.nama_pemegang_hak, dm.keterangan,
               CAST(c.confidence_score AS DOUBLE) AS confidence_score,
               d.created_at, d.updated_at
        FROM documents d
        INNER JOIN users u ON u.id = d.uploaded_by
        LEFT JOIN document_versions dv ON dv.id = d.current_version_id
        LEFT JOIN document_metadata dm ON dm.document_id = d.id
        LEFT JOIN classifications c ON c.document_id = d.id AND c.version_id = d.current_version_id
        WHERE d.id = ?
        LIMIT 1
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;

    Ok(item)
}

pub async fn list_document_versions(
    pool: &MySqlPool,
    document_id: u64,
) -> AppResult<Vec<DocumentVersionItem>> {
    let versions = sqlx::query_as::<_, DocumentVersionItem>(
        r#"
        SELECT dv.id, dv.document_id, dv.version_number, dv.stored_file_name,
               dv.original_file_name, dv.file_path, dv.mime_type, dv.file_size,
               dv.sha256_hash, dv.metadata_snapshot, dv.change_note, dv.created_by,
               u.name AS creator_name, dv.created_at
        FROM document_versions dv
        INNER JOIN users u ON u.id = dv.created_by
        WHERE dv.document_id = ?
        ORDER BY dv.version_number DESC
        "#,
    )
    .bind(document_id)
    .fetch_all(pool)
    .await?;

    Ok(versions)
}

pub async fn get_version_by_id(
    pool: &MySqlPool,
    document_id: u64,
    version_id: u64,
) -> AppResult<Option<DocumentVersionItem>> {
    let version = sqlx::query_as::<_, DocumentVersionItem>(
        r#"
        SELECT dv.id, dv.document_id, dv.version_number, dv.stored_file_name,
               dv.original_file_name, dv.file_path, dv.mime_type, dv.file_size,
               dv.sha256_hash, dv.metadata_snapshot, dv.change_note, dv.created_by,
               u.name AS creator_name, dv.created_at
        FROM document_versions dv
        INNER JOIN users u ON u.id = dv.created_by
        WHERE dv.document_id = ? AND dv.id = ?
        LIMIT 1
        "#,
    )
    .bind(document_id)
    .bind(version_id)
    .fetch_optional(pool)
    .await?;

    Ok(version)
}

pub async fn get_next_version_number_tx(
    tx: &mut Transaction<'_, MySql>,
    document_id: u64,
) -> AppResult<u32> {
    let (max_ver,): (Option<u32>,) = sqlx::query_as(
        "SELECT MAX(version_number) FROM document_versions WHERE document_id = ?",
    )
    .bind(document_id)
    .fetch_one(&mut **tx)
    .await?;

    Ok(max_ver.unwrap_or(0) + 1)
}
