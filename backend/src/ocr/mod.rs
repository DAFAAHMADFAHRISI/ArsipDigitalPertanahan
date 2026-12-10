pub mod tesseract;

use async_trait::async_trait;
use serde::Serialize;

use crate::utils::error::AppResult;

#[derive(Debug, Clone, Serialize)]
pub struct OcrOutput {
    pub text: String,
    pub engine: String,
    pub success: bool,
    pub note: Option<String>,
}

#[async_trait]
pub trait OcrEngine: Send + Sync {
    async fn extract_text(
        &self,
        file_bytes: &[u8],
        mime_type: &str,
        original_name: &str,
    ) -> AppResult<OcrOutput>;
}
