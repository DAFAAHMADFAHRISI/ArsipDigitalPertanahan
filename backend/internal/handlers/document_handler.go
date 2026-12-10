package handlers

import (
	"encoding/json"
	"fmt"
	"io"
	"math"
	"mime"
	"net/http"
	"path/filepath"
	"strconv"

	"arsip-pertanahan-backend/internal/middleware"
	"arsip-pertanahan-backend/internal/models"
	"arsip-pertanahan-backend/internal/repositories"
	"arsip-pertanahan-backend/internal/services"
	"arsip-pertanahan-backend/internal/utils"

	"github.com/go-chi/chi/v5"
)

type DocumentHandler struct {
	App *services.AppContainer
}

func (h *DocumentHandler) Upload(w http.ResponseWriter, r *http.Request) {
	auth := middleware.GetAuthUser(r.Context())

	if err := r.ParseMultipartForm(h.App.Config.MaxUploadSizeBytes * 4); err != nil {
		utils.WriteError(w, http.StatusBadRequest, "BAD_REQUEST", "Gagal membaca data multipart upload")
		return
	}

	var meta models.DocumentMetadataInput
	if metaStr := r.FormValue("metadata"); metaStr != "" {
		if err := json.Unmarshal([]byte(metaStr), &meta); err != nil {
			utils.WriteError(w, http.StatusBadRequest, "BAD_REQUEST", "Format JSON metadata tidak valid")
			return
		}
	}

	fileHeaders := r.MultipartForm.File["files"]
	if len(fileHeaders) == 0 {
		fileHeaders = r.MultipartForm.File["file"]
	}
	if len(fileHeaders) == 0 {
		utils.WriteError(w, http.StatusBadRequest, "BAD_REQUEST", "Minimal satu file harus diunggah pada field 'files'")
		return
	}

	results := make([]models.UploadDocumentResult, 0, len(fileHeaders))
	for _, fh := range fileHeaders {
		f, err := fh.Open()
		if err != nil {
			utils.WriteError(w, http.StatusBadRequest, "BAD_REQUEST", "Gagal membuka file upload")
			return
		}
		data, err := io.ReadAll(f)
		f.Close()
		if err != nil {
			utils.WriteError(w, http.StatusBadRequest, "BAD_REQUEST", "Gagal membaca isi file")
			return
		}

		mimeType := fh.Header.Get("Content-Type")
		if mimeType == "" || mimeType == "application/octet-stream" {
			if guessed := mime.TypeByExtension(filepath.Ext(fh.Filename)); guessed != "" {
				mimeType = guessed
			}
		}

		res, svcErr := services.ProcessNewDocumentUpload(r.Context(), h.App, auth.ID, services.UploadedFilePayload{
			OriginalName: fh.Filename,
			MimeType:     mimeType,
			Bytes:        data,
		}, meta)
		if svcErr != nil {
			utils.WriteError(w, svcErr.Status, svcErr.Code, svcErr.Message)
			return
		}
		results = append(results, *res)
	}

	utils.WriteJSON(w, http.StatusCreated, fmt.Sprintf("%d dokumen berhasil diunggah dan diproses", len(results)), results)
}

func (h *DocumentHandler) List(w http.ResponseWriter, r *http.Request) {
	q := r.URL.Query()
	page, _ := strconv.ParseInt(q.Get("page"), 10, 64)
	if page < 1 {
		page = 1
	}
	perPage, _ := strconv.ParseInt(q.Get("per_page"), 10, 64)
	if perPage < 1 || perPage > 100 {
		perPage = 10
	}

	var tahun *int16
	if tStr := q.Get("tahun"); tStr != "" {
		if tVal, err := strconv.ParseInt(tStr, 10, 16); err == nil {
			t16 := int16(tVal)
			tahun = &t16
		}
	}

	search := models.DocumentSearchQuery{
		Q:               q.Get("q"),
		NomorHak:        q.Get("nomor_hak"),
		NIB:             q.Get("nib"),
		NomorSuratUkur:  q.Get("nomor_surat_ukur"),
		NamaPemegangHak: q.Get("nama_pemegang_hak"),
		DocumentType:    q.Get("document_type"),
		JenisHak:        q.Get("jenis_hak"),
		Tahun:           tahun,
		DesaKelurahan:   q.Get("desa_kelurahan"),
		Kecamatan:       q.Get("kecamatan"),
		Status:          q.Get("status"),
		Page:            page,
		PerPage:         perPage,
	}

	items, total, err := repositories.SearchDocuments(r.Context(), h.App.DB, search)
	if err != nil {
		utils.WriteError(w, http.StatusInternalServerError, "DATABASE_ERROR", "Gagal memuat daftar dokumen")
		return
	}

	totalPages := int64(math.Max(1, math.Ceil(float64(total)/float64(perPage))))
	utils.WriteJSON(w, http.StatusOK, "Daftar dokumen berhasil dimuat", models.PaginatedResponse[models.DocumentListItem]{
		Items:      items,
		Total:      total,
		Page:       page,
		PerPage:    perPage,
		TotalPages: totalPages,
	})
}

func (h *DocumentHandler) GetByID(w http.ResponseWriter, r *http.Request) {
	id, err := strconv.ParseInt(chi.URLParam(r, "id"), 10, 64)
	if err != nil {
		utils.WriteError(w, http.StatusBadRequest, "BAD_REQUEST", "ID dokumen tidak valid")
		return
	}
	doc, err := repositories.GetDocumentByID(r.Context(), h.App.DB, id)
	if err != nil {
		utils.WriteError(w, http.StatusInternalServerError, "DATABASE_ERROR", "Gagal memuat dokumen")
		return
	}
	if doc == nil {
		utils.WriteError(w, http.StatusNotFound, "NOT_FOUND", "Dokumen tidak ditemukan")
		return
	}
	utils.WriteJSON(w, http.StatusOK, "Detail dokumen berhasil dimuat", doc)
}

func (h *DocumentHandler) UpdateMetadata(w http.ResponseWriter, r *http.Request) {
	auth := middleware.GetAuthUser(r.Context())
	id, err := strconv.ParseInt(chi.URLParam(r, "id"), 10, 64)
	if err != nil {
		utils.WriteError(w, http.StatusBadRequest, "BAD_REQUEST", "ID dokumen tidak valid")
		return
	}

	var payload models.DocumentMetadataInput
	if err := json.NewDecoder(r.Body).Decode(&payload); err != nil {
		utils.WriteError(w, http.StatusBadRequest, "BAD_REQUEST", "Format JSON tidak valid")
		return
	}

	existing, err := repositories.GetDocumentByID(r.Context(), h.App.DB, id)
	if err != nil {
		utils.WriteError(w, http.StatusInternalServerError, "DATABASE_ERROR", "Gagal memeriksa dokumen")
		return
	}
	if existing == nil {
		utils.WriteError(w, http.StatusNotFound, "NOT_FOUND", "Dokumen tidak ditemukan")
		return
	}

	tx, err := h.App.DB.Begin(r.Context())
	if err != nil {
		utils.WriteError(w, http.StatusInternalServerError, "DATABASE_ERROR", "Gagal memulai transaksi")
		return
	}
	defer tx.Rollback(r.Context())

	if err := repositories.UpsertMetadataTx(r.Context(), tx, id, payload); err != nil {
		utils.WriteError(w, http.StatusInternalServerError, "DATABASE_ERROR", "Gagal memperbarui metadata")
		return
	}
	_ = repositories.InsertAuditLogTx(r.Context(), tx, &auth.ID, "UPDATE_METADATA", "documents", &id,
		map[string]any{"nomor_hak": existing.NomorHak, "nib": existing.NIB, "nomor_surat_ukur": existing.NomorSuratUkur},
		payload,
	)
	if err := tx.Commit(r.Context()); err != nil {
		utils.WriteError(w, http.StatusInternalServerError, "DATABASE_ERROR", "Gagal commit perubahan")
		return
	}

	updated, _ := repositories.GetDocumentByID(r.Context(), h.App.DB, id)
	utils.WriteJSON(w, http.StatusOK, "Metadata dokumen berhasil diperbarui", updated)
}

func (h *DocumentHandler) Preview(w http.ResponseWriter, r *http.Request) {
	auth := middleware.GetAuthUser(r.Context())
	id, err := strconv.ParseInt(chi.URLParam(r, "id"), 10, 64)
	if err != nil {
		utils.WriteError(w, http.StatusBadRequest, "BAD_REQUEST", "ID dokumen tidak valid")
		return
	}

	doc, err := repositories.GetDocumentByID(r.Context(), h.App.DB, id)
	if err != nil || doc == nil || doc.CurrentVersionID == nil {
		utils.WriteError(w, http.StatusNotFound, "NOT_FOUND", "Dokumen atau versi aktif tidak ditemukan")
		return
	}

	ver, err := repositories.GetVersionByID(r.Context(), h.App.DB, id, *doc.CurrentVersionID)
	if err != nil || ver == nil {
		utils.WriteError(w, http.StatusNotFound, "NOT_FOUND", "File versi tidak ditemukan")
		return
	}

	wantsDownload := r.URL.Query().Get("download") == "true"
	if wantsDownload && !auth.HasAnyRole("admin", "petugas", "verifikator") {
		utils.WriteError(w, http.StatusForbidden, "FORBIDDEN", "Role Anda tidak memiliki izin mengunduh dokumen")
		return
	}

	data, err := h.App.Storage.Read(r.Context(), ver.FilePath)
	if err != nil {
		utils.WriteError(w, http.StatusNotFound, "NOT_FOUND", "File fisik tidak ditemukan di storage")
		return
	}

	action := "PREVIEW_DOCUMENT"
	disposition := fmt.Sprintf(`inline; filename="%s"`, ver.OriginalFileName)
	if wantsDownload {
		action = "DOWNLOAD_DOCUMENT"
		disposition = fmt.Sprintf(`attachment; filename="%s"`, ver.OriginalFileName)
	}
	_ = repositories.InsertAuditLog(r.Context(), h.App.DB, &auth.ID, action, "documents", &id, nil, map[string]any{"version_id": ver.ID})

	w.Header().Set("Content-Type", ver.MimeType)
	w.Header().Set("Content-Disposition", disposition)
	w.WriteHeader(http.StatusOK)
	_, _ = w.Write(data)
}

func (h *DocumentHandler) ListVersions(w http.ResponseWriter, r *http.Request) {
	id, err := strconv.ParseInt(chi.URLParam(r, "id"), 10, 64)
	if err != nil {
		utils.WriteError(w, http.StatusBadRequest, "BAD_REQUEST", "ID dokumen tidak valid")
		return
	}
	versions, err := repositories.ListDocumentVersions(r.Context(), h.App.DB, id)
	if err != nil {
		utils.WriteError(w, http.StatusInternalServerError, "DATABASE_ERROR", "Gagal memuat riwayat versi")
		return
	}
	utils.WriteJSON(w, http.StatusOK, "Riwayat versi dokumen berhasil dimuat", versions)
}

func (h *DocumentHandler) CreateVersion(w http.ResponseWriter, r *http.Request) {
	auth := middleware.GetAuthUser(r.Context())
	id, err := strconv.ParseInt(chi.URLParam(r, "id"), 10, 64)
	if err != nil {
		utils.WriteError(w, http.StatusBadRequest, "BAD_REQUEST", "ID dokumen tidak valid")
		return
	}

	if err := r.ParseMultipartForm(h.App.Config.MaxUploadSizeBytes * 2); err != nil {
		utils.WriteError(w, http.StatusBadRequest, "BAD_REQUEST", "Gagal membaca multipart upload")
		return
	}

	var note *string
	if n := r.FormValue("change_note"); n != "" {
		note = &n
	}

	fileHeaders := r.MultipartForm.File["file"]
	if len(fileHeaders) == 0 {
		fileHeaders = r.MultipartForm.File["files"]
	}
	if len(fileHeaders) == 0 {
		utils.WriteError(w, http.StatusBadRequest, "BAD_REQUEST", "File versi baru wajib diunggah")
		return
	}

	fh := fileHeaders[0]
	f, err := fh.Open()
	if err != nil {
		utils.WriteError(w, http.StatusBadRequest, "BAD_REQUEST", "Gagal membuka file")
		return
	}
	data, err := io.ReadAll(f)
	f.Close()
	if err != nil {
		utils.WriteError(w, http.StatusBadRequest, "BAD_REQUEST", "Gagal membaca file")
		return
	}

	mimeType := fh.Header.Get("Content-Type")
	if mimeType == "" || mimeType == "application/octet-stream" {
		if guessed := mime.TypeByExtension(filepath.Ext(fh.Filename)); guessed != "" {
			mimeType = guessed
		}
	}

	verID, svcErr := services.UploadNewVersion(r.Context(), h.App, auth.ID, id, services.UploadedFilePayload{
		OriginalName: fh.Filename,
		MimeType:     mimeType,
		Bytes:        data,
	}, note)
	if svcErr != nil {
		utils.WriteError(w, svcErr.Status, svcErr.Code, svcErr.Message)
		return
	}

	utils.WriteJSON(w, http.StatusCreated, "Versi baru dokumen berhasil disimpan", map[string]int64{"version_id": verID})
}

func (h *DocumentHandler) RestoreVersion(w http.ResponseWriter, r *http.Request) {
	auth := middleware.GetAuthUser(r.Context())
	id, err := strconv.ParseInt(chi.URLParam(r, "id"), 10, 64)
	if err != nil {
		utils.WriteError(w, http.StatusBadRequest, "BAD_REQUEST", "ID dokumen tidak valid")
		return
	}
	verID, err := strconv.ParseInt(chi.URLParam(r, "version_id"), 10, 64)
	if err != nil {
		utils.WriteError(w, http.StatusBadRequest, "BAD_REQUEST", "ID versi tidak valid")
		return
	}

	newVerID, svcErr := services.RestoreVersion(r.Context(), h.App, auth.ID, id, verID)
	if svcErr != nil {
		utils.WriteError(w, svcErr.Status, svcErr.Code, svcErr.Message)
		return
	}

	utils.WriteJSON(w, http.StatusCreated, "Versi dokumen berhasil dipulihkan sebagai versi baru", map[string]int64{"new_version_id": newVerID})
}
