use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use validator::Validate;

#[derive(Debug, Serialize, FromRow)]
pub struct ClassificationQueueItem {
    pub classification_id: u64,
    pub document_id: u64,
    pub document_code: String,
    pub version_id: u64,
    pub original_file_name: String,
    pub mime_type: String,
    pub ocr_text: Option<String>,
    pub extracted_entities: Option<serde_json::Value>,
    pub predicted_type: String,
    pub confidence_score: f64,
    pub classifier_engine: String,
    pub needs_verification: bool,
    pub status: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct VerifyClassificationRequest {
    pub is_approved: bool,
    #[validate(length(min = 3, max = 30))]
    pub corrected_type: String,
    #[validate(length(max = 1000))]
    pub notes: Option<String>,
}
