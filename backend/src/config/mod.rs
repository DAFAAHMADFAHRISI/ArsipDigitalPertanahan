use std::env;
use std::sync::Arc;
use sqlx::PgPool;

use crate::classification::DocumentClassifier;
use crate::ocr::OcrEngine;
use crate::storage::StorageProvider;

#[derive(Clone, Debug)]
pub struct AppConfig {
    pub database_url: String,
    pub run_migrations: bool,
    pub server_host: String,
    pub server_port: u16,
    pub jwt_secret: String,
    pub jwt_expires_in_hours: i64,
    pub storage_provider: String,
    pub storage_local_path: String,
    pub supabase_url: String,
    pub supabase_secret_key: String,
    pub supabase_storage_bucket: String,
    pub max_upload_size_bytes: usize,
    pub tesseract_cmd: String,
    pub tesseract_lang: String,
    pub classification_confidence_threshold: f64,
    pub cors_allowed_origin: String,
}

impl AppConfig {
    pub fn from_env() -> Result<Self, String> {
        let database_url = env::var("DATABASE_URL")
            .map_err(|_| "DATABASE_URL wajib diatur di environment".to_string())?;
        let jwt_secret = env::var("JWT_SECRET")
            .unwrap_or_else(|_| "dev_secret_key_minimal_32_karakter_arsip_pertanahan".to_string());

        let max_upload_mb: usize = env::var("MAX_UPLOAD_SIZE_MB")
            .unwrap_or_else(|_| "25".to_string())
            .parse()
            .unwrap_or(25);

        let run_migrations = env::var("RUN_MIGRATIONS")
            .unwrap_or_else(|_| "false".to_string())
            .eq_ignore_ascii_case("true");

        Ok(Self {
            database_url,
            run_migrations,
            server_host: env::var("SERVER_HOST").unwrap_or_else(|_| "0.0.0.0".to_string()),
            server_port: env::var("PORT")
                .or_else(|_| env::var("SERVER_PORT"))
                .unwrap_or_else(|_| "8080".to_string())
                .parse()
                .unwrap_or(8080),
            jwt_secret,
            jwt_expires_in_hours: env::var("JWT_EXPIRES_IN_HOURS")
                .unwrap_or_else(|_| "24".to_string())
                .parse()
                .unwrap_or(24),
            storage_provider: env::var("STORAGE_PROVIDER").unwrap_or_else(|_| "local".to_string()),
            storage_local_path: env::var("STORAGE_LOCAL_PATH")
                .unwrap_or_else(|_| "./storage/documents".to_string()),
            supabase_url: env::var("SUPABASE_URL").unwrap_or_default(),
            supabase_secret_key: env::var("SUPABASE_SECRET_KEY").unwrap_or_default(),
            supabase_storage_bucket: env::var("SUPABASE_STORAGE_BUCKET")
                .unwrap_or_else(|_| "arsip-pertanahan".to_string()),
            max_upload_size_bytes: max_upload_mb * 1024 * 1024,
            tesseract_cmd: env::var("TESSERACT_CMD").unwrap_or_else(|_| "tesseract".to_string()),
            tesseract_lang: env::var("TESSERACT_LANG").unwrap_or_else(|_| "ind+eng".to_string()),
            classification_confidence_threshold: env::var("CLASSIFICATION_CONFIDENCE_THRESHOLD")
                .unwrap_or_else(|_| "0.75".to_string())
                .parse()
                .unwrap_or(0.75),
            cors_allowed_origin: env::var("CORS_ALLOWED_ORIGIN")
                .unwrap_or_else(|_| "http://localhost:5173".to_string()),
        })
    }
}

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub config: AppConfig,
    pub storage: Arc<dyn StorageProvider>,
    pub ocr: Arc<dyn OcrEngine>,
    pub classifier: Arc<dyn DocumentClassifier>,
}
