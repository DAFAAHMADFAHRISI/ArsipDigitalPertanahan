package handlers

import (
	"math"
	"net/http"
	"strconv"

	"arsip-pertanahan-backend/internal/models"
	"arsip-pertanahan-backend/internal/repositories"
	"arsip-pertanahan-backend/internal/services"
	"arsip-pertanahan-backend/internal/utils"
)

type AuditHandler struct {
	App *services.AppContainer
}

func (h *AuditHandler) List(w http.ResponseWriter, r *http.Request) {
	q := r.URL.Query()
	page, _ := strconv.ParseInt(q.Get("page"), 10, 64)
	if page < 1 {
		page = 1
	}
	perPage, _ := strconv.ParseInt(q.Get("per_page"), 10, 64)
	if perPage < 1 || perPage > 100 {
		perPage = 20
	}
	offset := (page - 1) * perPage

	items, total, err := repositories.ListAuditLogs(r.Context(), h.App.DB, perPage, offset)
	if err != nil {
		utils.WriteError(w, http.StatusInternalServerError, "DATABASE_ERROR", "Gagal memuat audit log")
		return
	}

	totalPages := int64(math.Max(1, math.Ceil(float64(total)/float64(perPage))))
	utils.WriteJSON(w, http.StatusOK, "Audit log berhasil dimuat", models.PaginatedResponse[models.AuditLogItem]{
		Items:      items,
		Total:      total,
		Page:       page,
		PerPage:    perPage,
		TotalPages: totalPages,
	})
}
