use async_trait::async_trait;
use std::path::Path;
use tokio::fs;
use tokio::process::Command;
use uuid::Uuid;

use crate::ocr::{OcrEngine, OcrOutput};
use crate::utils::error::AppResult;

pub struct TesseractOcr {
    cmd: String,
    lang: String,
}

impl TesseractOcr {
    pub fn new(cmd: impl Into<String>, lang: impl Into<String>) -> Self {
        Self {
            cmd: cmd.into(),
            lang: lang.into(),
        }
    }
}

#[async_trait]
impl OcrEngine for TesseractOcr {
    async fn extract_text(
        &self,
        file_bytes: &[u8],
        mime_type: &str,
        original_name: &str,
    ) -> AppResult<OcrOutput> {
        let ext = Path::new(original_name)
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("bin")
            .to_ascii_lowercase();

        // Untuk file PDF, ekstrak teks ASCII/UTF-8 yang tertanam jika ada sebagai pelengkap
        if mime_type == "application/pdf" || ext == "pdf" {
            let embedded = extract_basic_pdf_text(file_bytes);
            if embedded.len() >= 40 {
                return Ok(OcrOutput {
                    text: embedded,
                    engine: "PDF_TEXT_EXTRACTOR+TESSERACT_READY".to_string(),
                    success: true,
                    note: Some("Teks diekstrak langsung dari stream PDF".to_string()),
                });
            }
        }

        let temp_path = std::env::temp_dir().join(format!("ocr_{}.{}", Uuid::new_v4(), ext));
        if let Err(e) = fs::write(&temp_path, file_bytes).await {
            tracing::warn!("Gagal menulis file sementara OCR: {}", e);
            return Ok(OcrOutput {
                text: String::new(),
                engine: "TESSERACT".to_string(),
                success: false,
                note: Some(format!("Gagal menulis file sementara: {e}")),
            });
        }

        let output = Command::new(&self.cmd)
            .arg(&temp_path)
            .arg("stdout")
            .arg("-l")
            .arg(&self.lang)
            .output()
            .await;

        let _ = fs::remove_file(&temp_path).await;

        match output {
            Ok(out) if out.status.success() => {
                let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
                Ok(OcrOutput {
                    text,
                    engine: "TESSERACT_OCR".to_string(),
                    success: true,
                    note: None,
                })
            }
            Ok(out) => {
                let stderr = String::from_utf8_lossy(&out.stderr).to_string();
                tracing::warn!("Tesseract mengembalikan status non-zero: {}", stderr);
                Ok(OcrOutput {
                    text: String::new(),
                    engine: "TESSERACT_OCR".to_string(),
                    success: false,
                    note: Some(format!("Tesseract gagal memproses berkas: {stderr}")),
                })
            }
            Err(e) => {
                tracing::warn!("Binary Tesseract tidak tersedia di sistem: {}", e);
                Ok(OcrOutput {
                    text: String::new(),
                    engine: "TESSERACT_UNAVAILABLE".to_string(),
                    success: false,
                    note: Some(
                        "Tesseract OCR tidak terpasang di PATH; dokumen diarahkan ke verifikasi manual."
                            .to_string(),
                    ),
                })
            }
        }
    }
}

fn extract_basic_pdf_text(bytes: &[u8]) -> String {
    let raw = String::from_utf8_lossy(bytes);
    let mut collected = Vec::new();
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.contains("SURAT UKUR")
            || trimmed.contains("GAMBAR UKUR")
            || trimmed.contains("NIB")
            || trimmed.contains("Hak Milik")
            || trimmed.contains("Nomor")
        {
            collected.push(trimmed.to_string());
        }
    }
    collected.join("\n")
}
