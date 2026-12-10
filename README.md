# Sistem Manajemen Arsip Digital Pertanahan

Aplikasi web manajemen arsip dokumen pertanahan (khususnya **Surat Ukur** dan **Gambar Ukur**) dengan pipeline **OCR Tesseract**, **ekstraksi informasi Regex**, **klasifikasi otomatis**, **versioning imutabel**, **preview PDF.js**, serta **RBAC**.

## Struktur Direktori
- `frontend/` — React.js + TypeScript + Vite + Tailwind CSS + Axios + Recharts + PDF.js
- `backend/` — Rust + Axum + Tokio + SQLx (MySQL 8) + Argon2 + JWT + Tesseract OCR
- `database/` — Skrip inisialisasi & backup MySQL (`db_arsip_pertanahan`)
- `docs/` — Dokumentasi arsitektur

## Prasyarat Lokal
1. **MySQL 8** berjalan di port `3306` dengan database `db_arsip_pertanahan`.
2. **Rust & Cargo** (`https://rustup.rs/`) untuk membangun dan menjalankan backend.
3. **Node.js 20+** & **npm** untuk frontend.
4. **Tesseract OCR** (`tesseract` di `PATH`, opsional — jika belum terpasang, sistem tetap berjalan dan mengarahkan dokumen ke antrean verifikasi manual).

## Cara Instalasi & Menjalankan

### 1. Siapkan Database MySQL 8
Jalankan SQL pada `database/scripts/init.sql` di MySQL 8 Anda:
```sql
CREATE DATABASE IF NOT EXISTS db_arsip_pertanahan
  CHARACTER SET utf8mb4
  COLLATE utf8mb4_unicode_ci;
```

### 2. Jalankan Backend (Rust + Axum)
```bash
cd backend
cp .env.example .env
# Sesuaikan DATABASE_URL dan JWT_SECRET di .env
cargo run
```
Saat pertama kali dijalankan, backend otomatis menjalankan migrasi SQLx dan membuat akun admin default:
- **Email**: `admin@arsip.go.id`
- **Password**: `Admin123!`

### 3. Jalankan Frontend (React + Vite)
```bash
cd frontend
cp .env.example .env
npm install
npm run dev
```
Buka browser ke `http://localhost:5173`.
