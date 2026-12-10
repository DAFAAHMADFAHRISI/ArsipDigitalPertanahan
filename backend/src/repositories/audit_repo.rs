use sqlx::{PgPool, Postgres, Transaction};

use crate::models::audit::{
    AuditLogItem, RecentUploadStat, TypeYearStat, UserActivityStat,
};
use crate::utils::error::AppResult;

pub async fn insert_audit_log_tx(
    tx: &mut Transaction<'_, Postgres>,
    user_id: Option<i64>,
    action: &str,
    entity_type: &str,
    entity_id: Option<i64>,
    old_values: Option<serde_json::Value>,
    new_values: Option<serde_json::Value>,
    ip_address: Option<&str>,
    user_agent: Option<&str>,
) -> AppResult<()> {
    sqlx::query(
        r#"
        INSERT INTO audit_logs
            (user_id, action, entity_type, entity_id, old_values, new_values, ip_address, user_agent)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
        "#,
    )
    .bind(user_id)
    .bind(action)
    .bind(entity_type)
    .bind(entity_id)
    .bind(old_values)
    .bind(new_values)
    .bind(ip_address)
    .bind(user_agent)
    .execute(&mut **tx)
    .await?;

    Ok(())
}

pub async fn insert_audit_log(
    pool: &PgPool,
    user_id: Option<i64>,
    action: &str,
    entity_type: &str,
    entity_id: Option<i64>,
    old_values: Option<serde_json::Value>,
    new_values: Option<serde_json::Value>,
) -> AppResult<()> {
    sqlx::query(
        r#"
        INSERT INTO audit_logs
            (user_id, action, entity_type, entity_id, old_values, new_values)
        VALUES ($1, $2, $3, $4, $5, $6)
        "#,
    )
    .bind(user_id)
    .bind(action)
    .bind(entity_type)
    .bind(entity_id)
    .bind(old_values)
    .bind(new_values)
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn list_audit_logs(pool: &PgPool, limit: i64, offset: i64) -> AppResult<(Vec<AuditLogItem>, i64)> {
    let (total,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM audit_logs")
        .fetch_one(pool)
        .await?;

    let items = sqlx::query_as::<_, AuditLogItem>(
        r#"
        SELECT a.id, a.user_id, u.name AS user_name, u.email AS user_email,
               a.action, a.entity_type, a.entity_id, a.old_values, a.new_values,
               a.ip_address, a.user_agent, a.created_at
        FROM audit_logs a
        LEFT JOIN users u ON u.id = a.user_id
        ORDER BY a.created_at DESC
        LIMIT $1 OFFSET $2
        "#,
    )
    .bind(limit)
    .bind(offset)
    .fetch_all(pool)
    .await?;

    Ok((items, total))
}

pub async fn get_dashboard_counts(pool: &PgPool) -> AppResult<(i64, i64, i64, i64)> {
    let (total_docs,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM documents")
        .fetch_one(pool)
        .await?;

    let (total_su,): (i64,) =
        sqlx::query_as("SELECT COUNT(*) FROM documents WHERE document_type = 'SURAT_UKUR'")
            .fetch_one(pool)
            .await?;

    let (total_gu,): (i64,) =
        sqlx::query_as("SELECT COUNT(*) FROM documents WHERE document_type = 'GAMBAR_UKUR'")
            .fetch_one(pool)
            .await?;

    let (pending_verif,): (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM documents WHERE status = 'PENDING_VERIFICATION'",
    )
    .fetch_one(pool)
    .await?;

    Ok((total_docs, total_su, total_gu, pending_verif))
}

pub async fn get_documents_by_type_and_year(pool: &PgPool) -> AppResult<Vec<TypeYearStat>> {
    let stats = sqlx::query_as::<_, TypeYearStat>(
        r#"
        SELECT
            COALESCE(dm.tahun_surat_ukur::INT, EXTRACT(YEAR FROM d.created_at)::INT) AS year,
            SUM(CASE WHEN d.document_type = 'SURAT_UKUR' THEN 1 ELSE 0 END)::BIGINT AS surat_ukur,
            SUM(CASE WHEN d.document_type = 'GAMBAR_UKUR' THEN 1 ELSE 0 END)::BIGINT AS gambar_ukur,
            SUM(CASE WHEN d.document_type = 'LAINNYA' THEN 1 ELSE 0 END)::BIGINT AS lainnya
        FROM documents d
        LEFT JOIN document_metadata dm ON dm.document_id = d.id
        GROUP BY year
        ORDER BY year ASC
        LIMIT 10
        "#,
    )
    .fetch_all(pool)
    .await?;

    Ok(stats)
}

pub async fn get_recent_uploads(pool: &PgPool, limit: i64) -> AppResult<Vec<RecentUploadStat>> {
    let rows = sqlx::query_as::<_, RecentUploadStat>(
        r#"
        SELECT d.id, d.document_code, d.document_type::TEXT AS document_type,
               d.status::TEXT AS status, dv.original_file_name,
               u.name AS uploader_name, d.created_at
        FROM documents d
        LEFT JOIN document_versions dv ON dv.id = d.current_version_id
        INNER JOIN users u ON u.id = d.uploaded_by
        ORDER BY d.created_at DESC
        LIMIT $1
        "#,
    )
    .bind(limit)
    .fetch_all(pool)
    .await?;

    Ok(rows)
}

pub async fn get_user_activity_stats(pool: &PgPool) -> AppResult<Vec<UserActivityStat>> {
    let rows = sqlx::query_as::<_, UserActivityStat>(
        r#"
        SELECT u.name AS user_name, r.name AS role_name, COUNT(a.id) AS total_actions
        FROM users u
        INNER JOIN roles r ON r.id = u.role_id
        LEFT JOIN audit_logs a ON a.user_id = u.id
        GROUP BY u.id, u.name, r.name
        ORDER BY total_actions DESC
        LIMIT 8
        "#,
    )
    .fetch_all(pool)
    .await?;

    Ok(rows)
}
