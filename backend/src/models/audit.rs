use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::FromRow;

#[derive(Debug, Serialize, FromRow)]
pub struct AuditLogItem {
    pub id: i64,
    pub user_id: Option<i64>,
    pub user_name: Option<String>,
    pub user_email: Option<String>,
    pub action: String,
    pub entity_type: String,
    pub entity_id: Option<i64>,
    pub old_values: Option<serde_json::Value>,
    pub new_values: Option<serde_json::Value>,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct DashboardStatistics {
    pub total_documents: i64,
    pub total_surat_ukur: i64,
    pub total_gambar_ukur: i64,
    pub pending_verification: i64,
    pub documents_by_type_year: Vec<TypeYearStat>,
    pub recent_uploads: Vec<RecentUploadStat>,
    pub user_activity_stats: Vec<UserActivityStat>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct TypeYearStat {
    pub year: i32,
    pub surat_ukur: i64,
    pub gambar_ukur: i64,
    pub lainnya: i64,
}

#[derive(Debug, Serialize, FromRow)]
pub struct RecentUploadStat {
    pub id: i64,
    pub document_code: String,
    pub document_type: String,
    pub status: String,
    pub original_file_name: Option<String>,
    pub uploader_name: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct UserActivityStat {
    pub user_name: String,
    pub role_name: String,
    pub total_actions: i64,
}
