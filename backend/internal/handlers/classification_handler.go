package handlers

import (
	"encoding/json"
	"net/http"
	"strconv"

	"arsip-pertanahan-backend/internal/middleware"
	"arsip-pertanahan-backend/internal/models"
	"arsip-pertanahan-backend/internal/repositories"
	"arsip-pertanahan-backend/internal/services"
	"arsip-pertanahan-backend/internal/utils"

	"github.com/go-chi/chi/v5"
)

type ClassificationHandler struct {
	App *services.AppContainer
}

func (h *ClassificationHandler) ListPending(w http.ResponseWriter, r *http.Request) {
	items, err := repositories.ListPendingClassifications(r.Context(), h.App.DB)
	if err != nil {
		utils.WriteError(w, http.StatusInternalServerError, "DATABASE_ERROR", "Gagal memuat antrean verifikasi")
		return
	}
	utils.WriteJSON(w, http.StatusOK, "Antrean verifikasi klasifikasi berhasil dimuat", items)
}

func (h *ClassificationHandler) Verify(w http.ResponseWriter, r *http.Request) {
	auth := middleware.GetAuthUser(r.Context())
	id, err := strconv.ParseInt(chi.URLParam(r, "id"), 10, 64)
	if err != nil {
		utils.WriteError(w, http.StatusBadRequest, "BAD_REQUEST", "ID klasifikasi tidak valid")
		return
	}

	var req models.VerifyClassificationRequest
	if err := json.NewDecoder(r.Body).Decode(&req); err != nil {
		utils.WriteError(w, http.StatusBadRequest, "BAD_REQUEST", "Format JSON tidak valid")
		return
	}
	if req.CorrectedType != "SURAT_UKUR" && req.CorrectedType != "GAMBAR_UKUR" && req.CorrectedType != "LAINNYA" {
		utils.WriteError(w, http.StatusBadRequest, "BAD_REQUEST", "Jenis klasifikasi harus SURAT_UKUR, GAMBAR_UKUR, atau LAINNYA")
		return
	}

	item, err := repositories.GetClassificationByID(r.Context(), h.App.DB, id)
	if err != nil {
		utils.WriteError(w, http.StatusInternalServerError, "DATABASE_ERROR", "Gagal memuat klasifikasi")
		return
	}
	if item == nil {
		utils.WriteError(w, http.StatusNotFound, "NOT_FOUND", "Data klasifikasi tidak ditemukan")
		return
	}

	tx, err := h.App.DB.Begin(r.Context())
	if err != nil {
		utils.WriteError(w, http.StatusInternalServerError, "DATABASE_ERROR", "Gagal memulai transaksi")
		return
	}
	defer tx.Rollback(r.Context())

	if err := repositories.VerifyClassificationTx(
		r.Context(), tx, id, item.DocumentID, auth.ID,
		item.PredictedType, req.CorrectedType, req.IsApproved, req.Notes,
	); err != nil {
		utils.WriteError(w, http.StatusInternalServerError, "DATABASE_ERROR", "Gagal menyimpan hasil verifikasi")
		return
	}

	_ = repositories.InsertAuditLogTx(r.Context(), tx, &auth.ID, "VERIFY_CLASSIFICATION", "classifications", &id,
		map[string]any{"predicted_type": item.PredictedType},
		map[string]any{"corrected_type": req.CorrectedType, "is_approved": req.IsApproved, "notes": req.Notes},
	)
	if err := tx.Commit(r.Context()); err != nil {
		utils.WriteError(w, http.StatusInternalServerError, "DATABASE_ERROR", "Gagal commit transaksi")
		return
	}

	utils.WriteJSON(w, http.StatusOK, "Verifikasi klasifikasi berhasil disimpan", map[string]any{
		"classification_id": id,
		"document_id":       item.DocumentID,
		"final_type":        req.CorrectedType,
	})
}
