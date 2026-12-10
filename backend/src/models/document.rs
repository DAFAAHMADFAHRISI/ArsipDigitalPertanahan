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

    pub fn from_db(val: &str) -> Self {
        match val {
            "SURAT_UKUR" => Self::SuratUkur,
            "GAMBAR_UKUR" => Self::GambarUkur,
            _ => Self::Lainnya,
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
    pub tahun_surat_ukur: Option<u16>,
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
    pub id: u64,
    pub document_code: String,
    pub document_type: String,
    pub status: String,
    pub current_version_id: Option<u64>,
    pub version_number: Option<u32>,
    pub original_file_name: Option<String>,
    pub mime_type: Option<String>,
    pub file_size: Option<u64>,
    pub uploaded_by: u64,
    pub uploader_name: String,
    pub nomor_hak: Option<String>,
    pub jenis_hak: Option<String>,
    pub nib: Option<String>,
    pub nomor_surat_ukur: Option<String>,
    pub tahun_surat_ukur: Option<u16>,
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
    pub id: u64,
    pub document_id: u64,
    pub version_number: u32,
    pub stored_file_name: String,
    pub original_file_name: String,
    pub file_path: String,
    pub mime_type: String,
    pub file_size: u64,
    pub sha256_hash: String,
    pub metadata_snapshot: Option<serde_json::Value>,
    pub change_note: Option<String>,
    pub created_by: u64,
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
    pub tahun: Option<u16>,
    pub desa_kelurahan: Option<String>,
    pub kecamatan: Option<String>,
    pub status: Option<String>,
    pub page: Option<u64>,
    pub per_page: Option<u64>,
}

#[derive(Debug, Serialize)]
pub struct PaginatedResponse<T: Serialize> {
    pub items: Vec<T>,
    pub total: i64,
    pub page: u64,
    pub per_page: u64,
    pub total_pages: u64,
}

#[derive(Debug, Serialize)]
pub struct UploadDocumentResult {
    pub document_id: u64,
    pub document_code: String,
    pub original_file_name: String,
    pub predicted_type: String,
    pub confidence_score: f64,
    pub status: String,
    pub needs_verification: bool,
}
