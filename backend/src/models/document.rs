use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use validator::Validate;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DocumentType {
    SuratUkur,
    GambarUkur,
    Lainnya,
}

impl DocumentType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SuratUkur => "SURAT_UKUR",
            Self::GambarUkur => "GAMBAR_UKUR",
            Self::Lainnya => "LAINNYA",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, Validate)]
pub struct DocumentMetadataInput {
    #[validate(length(max = 100))]
    pub nomor_hak: Option<String>,
    #[validate(length(max = 50))]
    pub jenis_hak: Option<String>,
    #[validate(length(max = 100))]
    pub nib: Option<String>,
    #[validate(length(max = 100))]
    pub nomor_surat_ukur: Option<String>,
    pub tahun_surat_ukur: Option<i16>,
    #[validate(length(max = 150))]
    pub desa_kelurahan: Option<String>,
    #[validate(length(max = 150))]
    pub kecamatan: Option<String>,
    #[validate(length(max = 150))]
    pub kabupaten_kota: Option<String>,
    #[validate(length(max = 200))]
    pub nama_pemegang_hak: Option<String>,
    pub keterangan: Option<String>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct DocumentListItem {
    pub id: i64,
    pub document_code: String,
    pub document_type: String,
    pub status: String,
    pub current_version_id: Option<i64>,
    pub version_number: Option<i32>,
    pub original_file_name: Option<String>,
    pub mime_type: Option<String>,
    pub file_size: Option<i64>,
    pub uploaded_by: i64,
    pub uploader_name: String,
    pub nomor_hak: Option<String>,
    pub jenis_hak: Option<String>,
    pub nib: Option<String>,
    pub nomor_surat_ukur: Option<String>,
    pub tahun_surat_ukur: Option<i16>,
    pub desa_kelurahan: Option<String>,
    pub kecamatan: Option<String>,
    pub kabupaten_kota: Option<String>,
    pub nama_pemegang_hak: Option<String>,
    pub keterangan: Option<String>,
    pub confidence_score: Option<f64>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, FromRow)]
pub struct DocumentVersionItem {
    pub id: i64,
    pub document_id: i64,
    pub version_number: i32,
    pub stored_file_name: String,
    pub original_file_name: String,
    pub file_path: String,
    pub mime_type: String,
    pub file_size: i64,
    pub sha256_hash: String,
    pub metadata_snapshot: Option<serde_json::Value>,
    pub change_note: Option<String>,
    pub created_by: i64,
    pub creator_name: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct DocumentSearchQuery {
    pub q: Option<String>,
    pub nomor_hak: Option<String>,
    pub nib: Option<String>,
    pub nomor_surat_ukur: Option<String>,
    pub nama_pemegang_hak: Option<String>,
    pub document_type: Option<String>,
    pub jenis_hak: Option<String>,
    pub tahun: Option<i16>,
    pub desa_kelurahan: Option<String>,
    pub kecamatan: Option<String>,
    pub status: Option<String>,
    pub page: Option<i64>,
    pub per_page: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct PaginatedResponse<T: Serialize> {
    pub items: Vec<T>,
    pub total: i64,
    pub page: i64,
    pub per_page: i64,
    pub total_pages: i64,
}

#[derive(Debug, Serialize)]
pub struct UploadDocumentResult {
    pub document_id: i64,
    pub document_code: String,
    pub original_file_name: String,
    pub predicted_type: String,
    pub confidence_score: f64,
    pub status: String,
    pub needs_verification: bool,
}
