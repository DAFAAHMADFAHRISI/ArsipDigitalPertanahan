# Sistem Manajemen Arsip Digital Pertanahan

Aplikasi web untuk mengelola, mengindeks, mengklasifikasi, memverifikasi, dan menelusuri arsip dokumen pertanahan secara digital (khususnya **Surat Ukur** dan **Gambar Ukur**) dengan arsitektur **Frontend + Backend terpisah**, siap dijalankan secara lokal maupun di-deploy ke **Netlify + Supabase**.

---

## 1. Arsitektur & Teknologi

| Lapisan | Teknologi | Fungsi |
| :--- | :--- | :--- |
| **Frontend** | React 18, TypeScript, Vite, Tailwind CSS | Antarmuka dashboard responsif (tema hijau tua, putih, abu-abu) |
| | Axios, React Router DOM, Lucide React | Komunikasi REST API `/api/v1`, routing berbasis role, dan ikon |
| | PDF.js (`pdfjs-dist`), Recharts | Preview PDF di browser (zoom, navigasi, thumbnail) & grafik statistik |
| **Backend** | Golang (`chi`, `pgx/v5`, `jwt/v5`, `argon2`) | REST API, autentikasi JWT, RBAC, validasi, deduplikasi SHA-256, versioning |
| | Tesseract OCR + Regex + Rule-Based Classifier | Pembacaan teks dokumen, ekstraksi entitas pertanahan, & klasifikasi otomatis |
| | `aws-lambda-go` + `aws-lambda-go-api-proxy` | Adapter agar backend Go berjalan di **Netlify Functions** maupun server lokal |
| **Database** | PostgreSQL (Supabase) | Penyimpanan relasional (`roles`, `users`, `documents`, `document_versions`, `document_metadata`, `classifications`, `verification_logs`, `audit_logs`) |
| **Storage** | Local Storage (dev) / Supabase Storage (cloud) | Penyimpanan file fisik PDF/JPG/JPEG/PNG melalui interface `StorageProvider` |

---

## 2. Struktur Folder

```text
Arsip Digital Pertanahan/
├── netlify.toml                         # Konfigurasi build Frontend + Go Functions + Redirects
├── database/
│   └── scripts/
│       ├── supabase_schema.sql          # Skema PostgreSQL lengkap untuk Supabase SQL Editor
│       └── backup.ps1                   # Skrip backup database & arsip
├── docs/
│   └── architecture.md                  # Ringkasan arsitektur sistem
├── backend/
│   ├── go.mod
│   ├── .env.example
│   ├── cmd/server/main.go               # Entrypoint server lokal (:8080)
│   ├── netlify/functions/api/main.go    # Entrypoint Netlify Serverless Function
│   └── internal/
│       ├── bootstrap/                   # Inisialisasi DB, Storage, OCR, Classifier, Router
│       ├── config/                      # Pembacaan environment variables
│       ├── db/                          # Koneksi pgxpool PostgreSQL
│       ├── models/                      # Struct domain & DTO
│       ├── middleware/                  # JWT Auth & RBAC guard
│       ├── storage/                     # Interface StorageProvider (LocalStorage & SupabaseStorage)
│       ├── ocr/                         # Interface OcrEngine (Tesseract OCR + PDF text fallback)
│       ├── classification/              # Ekstraktor Regex & RuleBasedClassifier
│       ├── repositories/                # Query SQL PostgreSQL
│       ├── services/                    # Logika upload, deduplikasi SHA-256, versioning, restore
│       ├── handlers/                    # HTTP handlers REST API
│       ├── router/                      # Definisi route /api/v1
│       └── utils/                       # Argon2id, JWT, SHA-256, JSON response
└── frontend/
    ├── package.json
    ├── .env.example
    ├── public/_redirects                # Redirect SPA & /api/v1/* di Netlify
    └── src/
        ├── components/                  # StatCard, ConfirmModal, EmptyState, PdfViewer
        ├── layouts/                     # DashboardLayout (Sidebar hijau tua & Header)
        ├── pages/                       # 10 Halaman utama (Login, Dashboard, Arsip, Upload, Cari, Preview, Verifikasi, Riwayat, Users, Pengaturan)
        ├── services/                    # Axios client & API service
        ├── hooks/                       # useAuth, useToast
        ├── routes/                      # ProtectedRoute berbasis role
        ├── types/                       # TypeScript interfaces
        └── utils/                       # Formatter & helper izin akses
```

---

## 3. Alur Klasifikasi & Keamanan

### Alur Klasifikasi Dokumen Otomatis
1. Petugas mengunggah dokumen (`PDF`, `JPG`, `JPEG`, `PNG`, maks. 25 MB).
2. Backend memvalidasi format/ukuran dan menghitung hash **SHA-256** untuk mencegah duplikat.
3. File disimpan ke `StorageProvider` (`local` atau `supabase`), lalu dicatat sebagai versi `v1`.
4. Modul **OCR** membaca teks dokumen (Tesseract / stream PDF), terpisah dari modul klasifikasi.
5. Modul **Ekstraktor Regex** mengambil `Nomor Hak`, `Jenis Hak`, `NIB`, `Nomor Surat Ukur`, `Tahun`, wilayah, dan `Nama Pemegang Hak`.
6. Modul **Classifier** menghitung skor keyakinan (`0.00 - 1.00`):
   - Skor `>= 0.75` → status otomatis `VERIFIED`.
   - Skor `< 0.75` atau OCR gagal → status `PENDING_VERIFICATION` (masuk antrean Verifikator).

### Role-Based Access Control (RBAC)
- **Admin:** Kelola pengguna, role, seluruh arsip, verifikasi, dan audit log.
- **Petugas:** Upload dokumen, kelola metadata, unggah/pulihkan versi, cari & unduh dokumen.
- **Verifikator:** Periksa hasil OCR & klasifikasi pada antrean verifikasi, terima/koreksi jenis dokumen.
- **Pengguna:** Cari dan lihat preview dokumen sesuai izin (tanpa hak download/ubah).

---

## 4. Cara Menjalankan Secara Lokal

### Prasyarat
- **Go 1.23+** (`go version`)
- **Node.js 20+** & **npm** (`node -v`)
- **Database PostgreSQL** (bisa langsung memakai URI **Session pooler** dari Supabase)
- **Tesseract OCR** (opsional; jika tidak terpasang di `PATH`, dokumen tetap tersimpan dan masuk antrean verifikasi manual)

### Langkah 1 — Siapkan Database di Supabase
1. Buka **Supabase Dashboard → SQL Editor → New query**.
2. Jalankan seluruh isi file `database/scripts/supabase_schema.sql`.
3. Buka **Storage → New bucket** → buat bucket private bernama `arsip-pertanahan`.

### Langkah 2 — Jalankan Backend (Terminal 1)
```powershell
cd backend
Copy-Item .env.example .env
```
Isi `backend/.env` minimal dengan:
```env
DATABASE_URL=postgresql://postgres.<PROJECT-REF>:<PASSWORD>@aws-1-ap-southeast-1.pooler.supabase.com:5432/postgres
SERVER_HOST=127.0.0.1
SERVER_PORT=8080
JWT_SECRET=rahasia_minimal_32_karakter_yang_aman
STORAGE_PROVIDER=supabase
SUPABASE_URL=https://<PROJECT-REF>.supabase.co
SUPABASE_SECRET_KEY=sb_secret_...
SUPABASE_STORAGE_BUCKET=arsip-pertanahan
CORS_ALLOWED_ORIGIN=http://localhost:5173
```
Lalu jalankan server Go:
```powershell
go run ./cmd/server
```
Server berjalan di `http://127.0.0.1:8080`. Saat pertama kali terhubung, akun admin default otomatis dibuat:
- **Email:** `admin@arsip.go.id`
- **Password:** `Admin123!`

### Langkah 3 — Jalankan Frontend (Terminal 2)
```powershell
cd frontend
Copy-Item .env.example .env
npm install
npm run dev
```
Buka browser ke **`http://localhost:5173`**. Vite otomatis meneruskan request `/api` ke `http://127.0.0.1:8080`.

---

## 5. Cara Deploy ke Netlify + Supabase

1. Hubungkan repository GitHub ke **Netlify** (**Add new site → Import an existing project**).
2. Netlify otomatis membaca `netlify.toml` (build `frontend/dist` dan compile Go Function `backend/netlify/functions/api`).
3. Tambahkan **Environment variables** di Netlify (**Site configuration → Environment variables**):
   - `DATABASE_URL` *(URI **Session pooler** dari Supabase, tanpa tanda `[` `]`)*
   - `JWT_SECRET` *(string acak minimal 32 karakter)*
   - `STORAGE_PROVIDER` = `supabase`
   - `SUPABASE_URL` = `https://<PROJECT-REF>.supabase.co`
   - `SUPABASE_SECRET_KEY` = `sb_secret_...`
   - `SUPABASE_STORAGE_BUCKET` = `arsip-pertanahan`
   - `VITE_API_BASE_URL` = `/api/v1`
4. Klik **Deploys → Trigger deploy → Clear cache and deploy site**.

---

## 6. Daftar Endpoint REST API (`/api/v1`)

- `POST /auth/login` & `POST /auth/register` & `GET /auth/me`
- `GET /dashboard/statistics`
- `POST /documents/upload` & `GET /documents` & `GET /documents/:id`
- `PUT /documents/:id/metadata` & `GET /documents/:id/preview`
- `GET /documents/:id/versions` & `POST /documents/:id/versions` & `POST /documents/:id/restore/:version_id`
- `GET /classifications/pending` & `POST /classifications/:id/verify`
- `GET /audit-logs` & `GET /users` & `POST /users` & `PATCH /users/:id/role` & `GET /roles`
