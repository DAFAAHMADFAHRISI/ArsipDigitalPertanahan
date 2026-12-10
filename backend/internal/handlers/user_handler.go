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

type UserHandler struct {
	App *services.AppContainer
}

func (h *UserHandler) ListUsers(w http.ResponseWriter, r *http.Request) {
	users, err := repositories.ListUsers(r.Context(), h.App.DB)
	if err != nil {
		utils.WriteError(w, http.StatusInternalServerError, "DATABASE_ERROR", "Gagal memuat daftar pengguna")
		return
	}
	utils.WriteJSON(w, http.StatusOK, "Daftar pengguna berhasil dimuat", users)
}

func (h *UserHandler) ListRoles(w http.ResponseWriter, r *http.Request) {
	roles, err := repositories.ListRoles(r.Context(), h.App.DB)
	if err != nil {
		utils.WriteError(w, http.StatusInternalServerError, "DATABASE_ERROR", "Gagal memuat daftar role")
		return
	}
	utils.WriteJSON(w, http.StatusOK, "Daftar role berhasil dimuat", roles)
}

func (h *UserHandler) UpdateUserRole(w http.ResponseWriter, r *http.Request) {
	auth := middleware.GetAuthUser(r.Context())
	id, err := strconv.ParseInt(chi.URLParam(r, "id"), 10, 64)
	if err != nil {
		utils.WriteError(w, http.StatusBadRequest, "BAD_REQUEST", "ID pengguna tidak valid")
		return
	}

	var req models.UpdateUserRoleRequest
	if err := json.NewDecoder(r.Body).Decode(&req); err != nil {
		utils.WriteError(w, http.StatusBadRequest, "BAD_REQUEST", "Format JSON tidak valid")
		return
	}

	existing, err := repositories.FindUserByID(r.Context(), h.App.DB, id)
	if err != nil {
		utils.WriteError(w, http.StatusInternalServerError, "DATABASE_ERROR", "Kesalahan basis data")
		return
	}
	if existing == nil {
		utils.WriteError(w, http.StatusNotFound, "NOT_FOUND", "Pengguna tidak ditemukan")
		return
	}

	if err := repositories.UpdateUserRole(r.Context(), h.App.DB, id, req.RoleID, req.IsActive); err != nil {
		utils.WriteError(w, http.StatusInternalServerError, "DATABASE_ERROR", "Gagal memperbarui role pengguna")
		return
	}

	updated, _ := repositories.FindUserByID(r.Context(), h.App.DB, id)
	_ = repositories.InsertAuditLog(r.Context(), h.App.DB, &auth.ID, "UPDATE_USER_ROLE", "users", &id,
		map[string]any{"role_id": existing.RoleID, "is_active": existing.IsActive},
		map[string]any{"role_id": updated.RoleID, "is_active": updated.IsActive},
	)

	utils.WriteJSON(w, http.StatusOK, "Data pengguna berhasil diperbarui", updated)
}
