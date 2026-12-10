# Arsitektur Sistem Manajemen Arsip Digital Pertanahan

## 1. Gambaran Umum
Sistem ini memisahkan Frontend (SPA React + TypeScript) dan Backend (REST API Rust + Axum) dengan komunikasi melalui JSON/Multipart pada prefix `/api/v1`.

## 2. Lapisan Backend (Rust)
- `config/`: Pengaturan environment, pool koneksi MySQL (`sqlx`), dan threshold klasifikasi.
- `middleware/`: Ekstraksi JWT, validasi token, dan guard RBAC (`Admin`, `Petugas`, `Verifikator`, `Pengguna`).
- `storage/`: Trait `StorageProvider` dengan implementasi `LocalStorage` untuk development dan kerangka `S3Storage` untuk migrasi MinIO/S3.
- `ocr/`: Trait `OcrEngine` dengan implementasi `TesseractOcr` (memanggil CLI `tesseract` dengan dukungan bahasa `ind+eng` serta fallback aman jika file adalah PDF teks/gambar).
- `classification/`:
  1. `extractor.rs`: Ekstraksi entitas pertanahan menggunakan Regex (`Nomor Hak`, `NIB`, `Nomor Surat Ukur`, `Tahun`, `Desa/Kelurahan`, `Kecamatan`, `Kabupaten/Kota`, `Pemegang Hak`).
  2. `classifier.rs`: Trait `DocumentClassifier` dengan implementasi `RuleBasedClassifier` (kata kunci + pola + skor keyakinan) dan struktur siap ekstensi untuk `OnnxClassifier`.
- `repositories/` & `services/`: Pemisahan akses data SQLx dan logika bisnis (menggunakan transaksi MySQL untuk konsistensi).

## 3. Keamanan
- Password di-hash menggunakan **Argon2id**.
- Autentikasi stateless menggunakan **JWT (HS256)**.
- Deduplikasi upload berbasis **SHA-256**.
- Nama file disimpan menggunakan UUID v4 yang aman (mencegah path traversal).
- Setiap aksi penting dicatat pada tabel `audit_logs`.
