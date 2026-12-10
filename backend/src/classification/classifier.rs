use async_trait::async_trait;
use serde::Serialize;

use crate::classification::ExtractedEntities;
use crate::models::document::DocumentType;

#[derive(Debug, Clone, Serialize)]
pub struct ClassificationResult {
    pub predicted_type: DocumentType,
    pub confidence_score: f64,
    pub engine_name: String,
    pub matched_signals: Vec<String>,
}

#[async_trait]
pub trait DocumentClassifier: Send + Sync {
    async fn classify(
        &self,
        ocr_text: &str,
        entities: &ExtractedEntities,
        original_filename: &str,
    ) -> ClassificationResult;
}

pub struct RuleBasedClassifier;

impl RuleBasedClassifier {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl DocumentClassifier for RuleBasedClassifier {
    async fn classify(
        &self,
        ocr_text: &str,
        entities: &ExtractedEntities,
        original_filename: &str,
    ) -> ClassificationResult {
        let lower_text = ocr_text.to_ascii_lowercase();
        let lower_name = original_filename.to_ascii_lowercase();

        let mut su_score: f64 = 0.0;
        let mut gu_score: f64 = 0.0;
        let mut signals: Vec<String> = Vec::new();

        // Sinyal dari teks OCR untuk Surat Ukur
        let su_keywords = [
            ("surat ukur", 0.45),
            ("daftar isian 207", 0.25),
            ("di 207", 0.20),
            ("luas tanah", 0.15),
            ("batas-batas", 0.10),
            ("keadaan tanah", 0.10),
        ];
        for (kw, weight) in su_keywords {
            if lower_text.contains(kw) {
                su_score += weight;
                signals.push(format!("ocr:{kw}"));
            }
        }

        // Sinyal dari teks OCR untuk Gambar Ukur
        let gu_keywords = [
            ("gambar ukur", 0.45),
            ("daftar isian 107", 0.25),
            ("di 107", 0.20),
            ("skala", 0.15),
            ("titik ikat", 0.15),
            ("sketsa bidang", 0.15),
            ("pengukuran bidang", 0.10),
        ];
        for (kw, weight) in gu_keywords {
            if lower_text.contains(kw) {
                gu_score += weight;
                signals.push(format!("ocr:{kw}"));
            }
        }

        // Sinyal dari entitas hasil ekstraksi Regex
        if entities.nomor_surat_ukur.is_some() {
            su_score += 0.20;
            signals.push("entity:nomor_surat_ukur".to_string());
        }
        if entities.nib.is_some() {
            su_score += 0.05;
            gu_score += 0.10;
            signals.push("entity:nib".to_string());
        }

        // Sinyal lemah dari nama file (bobot kecil agar tidak mendominasi OCR)
        if lower_name.contains("surat_ukur") || lower_name.contains("surat-ukur") || lower_name.starts_with("su_") {
            su_score += 0.25;
            signals.push("filename:surat_ukur".to_string());
        }
        if lower_name.contains("gambar_ukur") || lower_name.contains("gambar-ukur") || lower_name.starts_with("gu_") {
            gu_score += 0.25;
            signals.push("filename:gambar_ukur".to_string());
        }

        let su_clamped = su_score.min(0.99);
        let gu_clamped = gu_score.min(0.99);

        if su_clamped == 0.0 && gu_clamped == 0.0 {
            return ClassificationResult {
                predicted_type: DocumentType::Lainnya,
                confidence_score: 0.30,
                engine_name: "RULE_BASED_V1".to_string(),
                matched_signals: signals,
            };
        }

        if (su_clamped - gu_clamped).abs() < 0.08 {
            return ClassificationResult {
                predicted_type: if su_clamped >= gu_clamped {
                    DocumentType::SuratUkur
                } else {
                    DocumentType::GambarUkur
                },
                confidence_score: 0.50,
                engine_name: "RULE_BASED_V1".to_string(),
                matched_signals: signals,
            };
        }

        if su_clamped > gu_clamped {
            ClassificationResult {
                predicted_type: DocumentType::SuratUkur,
                confidence_score: (su_clamped * 10000.0).round() / 10000.0,
                engine_name: "RULE_BASED_V1".to_string(),
                matched_signals: signals,
            }
        } else {
            ClassificationResult {
                predicted_type: DocumentType::GambarUkur,
                confidence_score: (gu_clamped * 10000.0).round() / 10000.0,
                engine_name: "RULE_BASED_V1".to_string(),
                matched_signals: signals,
            }
        }
    }
}

/// Placeholder arsitektur untuk pengembangan Machine Learning menggunakan ONNX Runtime (`ort`).
#[allow(dead_code)]
pub struct OnnxClassifierStub {
    pub model_path: String,
}
