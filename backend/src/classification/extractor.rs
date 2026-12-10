use regex::Regex;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ExtractedEntities {
    pub nomor_hak: Option<String>,
    pub jenis_hak: Option<String>,
    pub nib: Option<String>,
    pub nomor_surat_ukur: Option<String>,
    pub tahun_surat_ukur: Option<i16>,
    pub desa_kelurahan: Option<String>,
    pub kecamatan: Option<String>,
    pub kabupaten_kota: Option<String>,
    pub nama_pemegang_hak: Option<String>,
}

pub fn extract_land_entities(ocr_text: &str) -> ExtractedEntities {
    let mut entities = ExtractedEntities::default();
    if ocr_text.trim().is_empty() {
        return entities;
    }

    if let Some(val) = capture_first(
        ocr_text,
        r"(?i)(?:nomor\s+hak|no\.?\s*hak)\s*[:\-]?\s*([A-Z0-9./\-]{2,40})",
    ) {
        entities.nomor_hak = Some(val);
    }

    if let Some(val) = capture_first(
        ocr_text,
        r"(?i)\b(Hak\s+Milik|Hak\s+Guna\s+Bangunan|Hak\s+Pakai|Hak\s+Guna\s+Usaha|HM|HGB|HP|HGU)\b",
    ) {
        entities.jenis_hak = Some(normalize_jenis_hak(&val));
    }

    if let Some(val) = capture_first(
        ocr_text,
        r"(?i)(?:NIB|Nomor\s+Identifikasi\s+Bidang|No\.?\s*Bidang)\s*[:\-]?\s*([0-9.\-]{4,35})",
    ) {
        entities.nib = Some(val);
    }

    if let Some(val) = capture_first(
        ocr_text,
        r"(?i)(?:Surat\s+Ukur\s+Nomor|No\.?\s*Surat\s+Ukur|SU\s+No\.?)\s*[:\-]?\s*([A-Z0-9./\-]{2,40})",
    ) {
        entities.nomor_surat_ukur = Some(val);
    }

    if let Some(year_str) = capture_first(
        ocr_text,
        r"(?i)(?:Tahun|Thn\.?)\s*[:\-]?\s*((?:19|20)\d{2})\b",
    ) {
        if let Ok(year) = year_str.parse::<i16>() {
            entities.tahun_surat_ukur = Some(year);
        }
    }

    if let Some(val) = capture_first(
        ocr_text,
        r"(?i)(?:Desa|Kelurahan|Desa/Kelurahan)\s*[:\-]?\s*([A-Za-z0-9\s]{3,60})",
    ) {
        entities.desa_kelurahan = Some(clean_line_value(&val));
    }

    if let Some(val) = capture_first(
        ocr_text,
        r"(?i)(?:Kecamatan|Kec\.?)\s*[:\-]?\s*([A-Za-z0-9\s]{3,60})",
    ) {
        entities.kecamatan = Some(clean_line_value(&val));
    }

    if let Some(val) = capture_first(
        ocr_text,
        r"(?i)(?:Kabupaten|Kota|Kabupaten/Kota)\s*[:\-]?\s*([A-Za-z0-9\s]{3,60})",
    ) {
        entities.kabupaten_kota = Some(clean_line_value(&val));
    }

    if let Some(val) = capture_first(
        ocr_text,
        r"(?i)(?:Pemegang\s+Hak|Atas\s+Nama)\s*[:\-]?\s*([A-Za-z0-9.,\s]{3,80})",
    ) {
        entities.nama_pemegang_hak = Some(clean_line_value(&val));
    }

    entities
}

fn capture_first(text: &str, pattern: &str) -> Option<String> {
    let re = Regex::new(pattern).ok()?;
    let caps = re.captures(text)?;
    caps.get(1).map(|m| m.as_str().trim().to_string())
}

fn clean_line_value(raw: &str) -> String {
    raw.lines()
        .next()
        .unwrap_or(raw)
        .trim()
        .trim_matches(|c: char| c == ',' || c == '.' || c == ':')
        .to_string()
}

fn normalize_jenis_hak(raw: &str) -> String {
    let upper = raw.to_ascii_uppercase();
    if upper.contains("MILIK") || upper == "HM" {
        "HM".to_string()
    } else if upper.contains("GUNA BANGUNAN") || upper == "HGB" {
        "HGB".to_string()
    } else if upper.contains("PAKAI") || upper == "HP" {
        "HP".to_string()
    } else if upper.contains("GUNA USAHA") || upper == "HGU" {
        "HGU".to_string()
    } else {
        raw.to_string()
    }
}
