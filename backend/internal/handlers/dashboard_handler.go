package handlers

import (
	"net/http"

	"arsip-pertanahan-backend/internal/repositories"
	"arsip-pertanahan-backend/internal/services"
	"arsip-pertanahan-backend/internal/utils"
)

type DashboardHandler struct {
	App *services.AppContainer
}

func (h *DashboardHandler) GetStatistics(w http.ResponseWriter, r *http.Request) {
	stats, err := repositories.GetDashboardStatistics(r.Context(), h.App.DB)
	if err != nil {
		utils.WriteError(w, http.StatusInternalServerError, "DATABASE_ERROR", "Gagal memuat statistik dashboard")
		return
	}
	utils.WriteJSON(w, http.StatusOK, "Statistik dashboard berhasil dimuat", stats)
}
