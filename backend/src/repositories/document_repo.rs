use sqlx::{PgPool, Postgres, QueryBuilder, Transaction};

use crate::models::document::{
    DocumentListItem, DocumentMetadataInput, DocumentSearchQuery, DocumentVersionItem,
};
use crate::utils::error::AppResult;

pub async fn find_duplicate_by_sha256(pool: &PgPool, sha256: &str) -> AppResult<Option<i64>> {
    let row: Option<(i64,)> = sqlx::query_as(
        "SELECT document_id FROM document_versions WHERE sha256_hash = $1 LIMIT 1",
    )
    .bind(sha256)
    .fetch_optional(pool)
    .await?;

    Ok(row.map(|r| r.0))
}

pub async fn create_document_tx(
    tx: &mut Transaction<'_, Postgres>,
    document_code: &str,
    document_type: &str,
    status: &str,
    uploaded_by: i64,
) -> AppResult<i64> {
    let (id,): (i64,) = sqlx::query_as(
        r#"
        INSERT INTO documents (document_code, document_type, status, uploaded_by)
        VALUES ($1, $2::public.document_type_enum, $3::public.document_status_enum, $4)
        RETURNING id
        "#,
    )
    .bind(document_code)
    .bind(document_type)
    .bind(status)
    .bind(uploaded_by)
    .fetch_one(&mut **tx)
    .await?;

    Ok(id)
}

pub async fn create_version_tx(
    tx: &mut Transaction<'_, Postgres>,
    document_id: i64,
    version_number: i32,
    stored_file_name: &str,
    original_file_name: &str,
    file_path: &str,
    mime_type: &str,
    file_size: i64,
    sha256_hash: &str,
    metadata_snapshot: Option<serde_json::Value>,
    change_note: Option<&str>,
    created_by: i64,
) -> AppResult<i64> {
    let (id,): (i64,) = sqlx::query_as(
        r#"
        INSERT INTO document_versions
            (document_id, version_number, stored_file_name, original_file_name,
             file_path, mime_type, file_size, sha256_hash, metadata_snapshot, change_note, created_by)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
        RETURNING id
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
    .fetch_one(&mut **tx)
    .await?;

    Ok(id)
}

pub async fn update_document_current_version_tx(
    tx: &mut Transaction<'_, Postgres>,
    document_id: i64,
    version_id: i64,
) -> AppResult<()> {
    sqlx::query("UPDATE documents SET current_version_id = $1 WHERE id = $2")
        .bind(version_id)
        .bind(document_id)
        .execute(&mut **tx)
        .await?;

    Ok(())
}

pub async fn upsert_metadata_tx(
    tx: &mut Transaction<'_, Postgres>,
    document_id: i64,
    meta: &DocumentMetadataInput,
) -> AppResult<()> {
    sqlx::query(
        r#"
        INSERT INTO document_metadata
            (document_id, nomor_hak, jenis_hak, nib, nomor_surat_ukur, tahun_surat_ukur,
             desa_kelurahan, kecamatan, kabupaten_kota, nama_pemegang_hak, keterangan)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
        ON CONFLICT (document_id) DO UPDATE SET
            nomor_hak = EXCLUDED.nomor_hak,
            jenis_hak = EXCLUDED.jenis_hak,
            nib = EXCLUDED.nib,
            nomor_surat_ukur = EXCLUDED.nomor_surat_ukur,
            tahun_surat_ukur = EXCLUDED.tahun_surat_ukur,
            desa_kelurahan = EXCLUDED.desa_kelurahan,
            kecamatan = EXCLUDED.kecamatan,
            kabupaten_kota = EXCLUDED.kabupaten_kota,
            nama_pemegang_hak = EXCLUDED.nama_pemegang_hak,
            keterangan = EXCLUDED.keterangan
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
    pool: &PgPool,
    params: &DocumentSearchQuery,
    limit: i64,
    offset: i64,
) -> AppResult<(Vec<DocumentListItem>, i64)> {
    let mut count_qb: QueryBuilder<Postgres> = QueryBuilder::new(
        "SELECT COUNT(*) FROM documents d LEFT JOIN document_metadata dm ON dm.document_id = d.id WHERE 1=1",
    );
    apply_filters(&mut count_qb, params);

    let total: (i64,) = count_qb.build_query_as().fetch_one(pool).await?;

    let mut qb: QueryBuilder<Postgres> = QueryBuilder::new(
        r#"
        SELECT d.id, d.document_code, d.document_type::TEXT AS document_type,
               d.status::TEXT AS status, d.current_version_id,
               dv.version_number, dv.original_file_name, dv.mime_type, dv.file_size,
               d.uploaded_by, u.name AS uploader_name,
               dm.nomor_hak, dm.jenis_hak, dm.nib, dm.nomor_surat_ukur, dm.tahun_surat_ukur,
               dm.desa_kelurahan, dm.kecamatan, dm.kabupaten_kota, dm.nama_pemegang_hak, dm.keterangan,
               c.confidence_score::DOUBLE PRECISION AS confidence_score,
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

fn apply_filters<'a>(qb: &mut QueryBuilder<'a, Postgres>, params: &'a DocumentSearchQuery) {
    if let Some(q) = params.q.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        let like = format!("%{q}%");
        qb.push(" AND (d.document_code ILIKE ");
        qb.push_bind(like.clone());
        qb.push(" OR dm.nomor_hak ILIKE ");
        qb.push_bind(like.clone());
        qb.push(" OR dm.nib ILIKE ");
        qb.push_bind(like.clone());
        qb.push(" OR dm.nomor_surat_ukur ILIKE ");
        qb.push_bind(like.clone());
        qb.push(" OR dm.nama_pemegang_hak ILIKE ");
        qb.push_bind(like);
        qb.push(")");
    }

    if let Some(v) = params.nomor_hak.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        qb.push(" AND dm.nomor_hak ILIKE ");
        qb.push_bind(format!("%{v}%"));
    }
    if let Some(v) = params.nib.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        qb.push(" AND dm.nib ILIKE ");
        qb.push_bind(format!("%{v}%"));
    }
    if let Some(v) = params.nomor_surat_ukur.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        qb.push(" AND dm.nomor_surat_ukur ILIKE ");
        qb.push_bind(format!("%{v}%"));
    }
    if let Some(v) = params.nama_pemegang_hak.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        qb.push(" AND dm.nama_pemegang_hak ILIKE ");
        qb.push_bind(format!("%{v}%"));
    }
    if let Some(v) = params.document_type.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        qb.push(" AND d.document_type::TEXT = ");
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
        qb.push(" AND dm.desa_kelurahan ILIKE ");
        qb.push_bind(format!("%{v}%"));
    }
    if let Some(v) = params.kecamatan.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        qb.push(" AND dm.kecamatan ILIKE ");
        qb.push_bind(format!("%{v}%"));
    }
    if let Some(v) = params.status.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        qb.push(" AND d.status::TEXT = ");
        qb.push_bind(v.to_string());
    }
}

pub async fn get_document_by_id(pool: &PgPool, id: i64) -> AppResult<Option<DocumentListItem>> {
    let item = sqlx::query_as::<_, DocumentListItem>(
        r#"
        SELECT d.id, d.document_code, d.document_type::TEXT AS document_type,
               d.status::TEXT AS status, d.current_version_id,
               dv.version_number, dv.original_file_name, dv.mime_type, dv.file_size,
               d.uploaded_by, u.name AS uploader_name,
               dm.nomor_hak, dm.jenis_hak, dm.nib, dm.nomor_surat_ukur, dm.tahun_surat_ukur,
               dm.desa_kelurahan, dm.kecamatan, dm.kabupaten_kota, dm.nama_pemegang_hak, dm.keterangan,
               c.confidence_score::DOUBLE PRECISION AS confidence_score,
               d.created_at, d.updated_at
        FROM documents d
        INNER JOIN users u ON u.id = d.uploaded_by
        LEFT JOIN document_versions dv ON dv.id = d.current_version_id
        LEFT JOIN document_metadata dm ON dm.document_id = d.id
        LEFT JOIN classifications c ON c.document_id = d.id AND c.version_id = d.current_version_id
        WHERE d.id = $1
        LIMIT 1
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;

    Ok(item)
}

pub async fn list_document_versions(
    pool: &PgPool,
    document_id: i64,
) -> AppResult<Vec<DocumentVersionItem>> {
    let versions = sqlx::query_as::<_, DocumentVersionItem>(
        r#"
        SELECT dv.id, dv.document_id, dv.version_number, dv.stored_file_name,
               dv.original_file_name, dv.file_path, dv.mime_type, dv.file_size,
               dv.sha256_hash, dv.metadata_snapshot, dv.change_note, dv.created_by,
               u.name AS creator_name, dv.created_at
        FROM document_versions dv
        INNER JOIN users u ON u.id = dv.created_by
        WHERE dv.document_id = $1
        ORDER BY dv.version_number DESC
        "#,
    )
    .bind(document_id)
    .fetch_all(pool)
    .await?;

    Ok(versions)
}

pub async fn get_version_by_id(
    pool: &PgPool,
    document_id: i64,
    version_id: i64,
) -> AppResult<Option<DocumentVersionItem>> {
    let version = sqlx::query_as::<_, DocumentVersionItem>(
        r#"
        SELECT dv.id, dv.document_id, dv.version_number, dv.stored_file_name,
               dv.original_file_name, dv.file_path, dv.mime_type, dv.file_size,
               dv.sha256_hash, dv.metadata_snapshot, dv.change_note, dv.created_by,
               u.name AS creator_name, dv.created_at
        FROM document_versions dv
        INNER JOIN users u ON u.id = dv.created_by
        WHERE dv.document_id = $1 AND dv.id = $2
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
    tx: &mut Transaction<'_, Postgres>,
    document_id: i64,
) -> AppResult<i32> {
    let (max_ver,): (Option<i32>,) = sqlx::query_as(
        "SELECT MAX(version_number) FROM document_versions WHERE document_id = $1",
    )
    .bind(document_id)
    .fetch_one(&mut **tx)
    .await?;

    Ok(max_ver.unwrap_or(0) + 1)
}
