use sha2::{Digest, Sha256};
use std::path::Path;
use uuid::Uuid;

pub fn compute_sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hex::encode(hasher.finalize())
}

pub fn generate_safe_filename(original_name: &str) -> String {
    let ext = Path::new(original_name)
        .extension()
        .and_then(|s| s.to_str())
        .map(|s| s.to_ascii_lowercase())
        .filter(|s| matches!(s.as_str(), "pdf" | "jpg" | "jpeg" | "png"))
        .unwrap_or_else(|| "bin".to_string());

    format!("{}.{}", Uuid::new_v4(), ext)
}
