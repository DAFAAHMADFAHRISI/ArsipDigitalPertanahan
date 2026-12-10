use sqlx::{MySql, MySqlPool, Transaction};

use crate::models::audit::{
    AuditLogItem, RecentUploadStat, TypeYearStat, UserActivityStat,
};
use crate::utils::error::AppResult;

pub async fn insert_audit_log_tx(
    tx: &mut Transaction<'_, MySql>,
    user_id: Option<u64>,
    action: &str,
    entity_type: &str,
    entity_id: Option<u64>,
    old_values: Option<serde_json::Value>,
    new_values: Option<serde_json::Value>,
    ip_address: Option<&str>,
    user_agent: Option<&str>,
) -> AppResult<()> {
    sqlx::query(
        r#"
        INSERT INTO audit_logs
            (user_id, action, entity_type, entity_id, old_values, new_values, ip_address, user_agent)
        VALUES (?, ?, ?, ?, ?, ?, ?, ?)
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
    pool: &MySqlPool,
    user_id: Option<u64>,
    action: &str,
    entity_type: &str,
    entity_id: Option<u64>,
    old_values: Option<serde_json::Value>,
    new_values: Option<serde_json::Value>,
) -> AppResult<()> {
    sqlx::query(
        r#"
        INSERT INTO audit_logs
            (user_id, action, entity_type, entity_id, old_values, new_values)
        VALUES (?, ?, ?, ?, ?, ?)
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

pub async fn list_audit_logs(pool: &MySqlPool, limit: u64, offset: u64) -> AppResult<(Vec<AuditLogItem>, i64)> {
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
        LIMIT ? OFFSET ?
        "#,
    )
    .bind(limit)
    .bind(offset)
    .fetch_all(pool)
    .await?;

    Ok((items, total))
}

pub async fn get_dashboard_counts(pool: &MySqlPool) -> AppResult<(i64, i64, i64, i64)> {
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

pub async fn get_documents_by_type_and_year(pool: &MySqlPool) -> AppResult<Vec<TypeYearStat>> {
    let stats = sqlx::query_as::<_, TypeYearStat>(
        r#"
        SELECT
            CAST(COALESCE(dm.tahun_surat_ukur, YEAR(d.created_at)) AS SIGNED) AS year,
            CAST(SUM(CASE WHEN d.document_type = 'SURAT_UKUR' THEN 1 ELSE 0 END) AS SIGNED) AS surat_ukur,
            CAST(SUM(CASE WHEN d.document_type = 'GAMBAR_UKUR' THEN 1 ELSE 0 END) AS SIGNED) AS gambar_ukur,
            CAST(SUM(CASE WHEN d.document_type = 'LAINNYA' THEN 1 ELSE 0 END) AS SIGNED) AS lainnya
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

pub async fn get_recent_uploads(pool: &MySqlPool, limit: u64) -> AppResult<Vec<RecentUploadStat>> {
    let rows = sqlx::query_as::<_, RecentUploadStat>(
        r#"
        SELECT d.id, d.document_code, d.document_type, d.status,
               dv.original_file_name, u.name AS uploader_name, d.created_at
        FROM documents d
        LEFT JOIN document_versions dv ON dv.id = d.current_version_id
        INNER JOIN users u ON u.id = d.uploaded_by
        ORDER BY d.created_at DESC
        LIMIT ?
        "#,
    )
    .bind(limit)
    .fetch_all(pool)
    .await?;

    Ok(rows)
}

pub async fn get_user_activity_stats(pool: &MySqlPool) -> AppResult<Vec<UserActivityStat>> {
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
