package handlers

import (
	"encoding/json"
	"net/http"
	"strings"

	"arsip-pertanahan-backend/internal/middleware"
	"arsip-pertanahan-backend/internal/models"
	"arsip-pertanahan-backend/internal/repositories"
	"arsip-pertanahan-backend/internal/services"
	"arsip-pertanahan-backend/internal/utils"
)

type AuthHandler struct {
	App *services.AppContainer
}

func (h *AuthHandler) Login(w http.ResponseWriter, r *http.Request) {
	var req models.LoginRequest
	if err := json.NewDecoder(r.Body).Decode(&req); err != nil {
		utils.WriteError(w, http.StatusBadRequest, "BAD_REQUEST", "Format JSON tidak valid")
		return
	}
	req.Email = strings.TrimSpace(req.Email)
	if !strings.Contains(req.Email, "@") || len(req.Password) < 6 {
		utils.WriteError(w, http.StatusUnprocessableEntity, "VALIDATION_ERROR", "Email tidak valid atau password minimal 6 karakter")
		return
	}

	user, err := repositories.FindUserByEmail(r.Context(), h.App.DB, req.Email)
	if err != nil {
		utils.WriteError(w, http.StatusInternalServerError, "DATABASE_ERROR", "Kesalahan basis data")
		return
	}
	if user == nil || !utils.VerifyPassword(req.Password, user.PasswordHash) {
		utils.WriteError(w, http.StatusUnauthorized, "UNAUTHORIZED", "Email atau password salah")
		return
	}
	if !user.IsActive {
		utils.WriteError(w, http.StatusForbidden, "FORBIDDEN", "Akun pengguna sedang dinonaktifkan")
		return
	}

	token, err := utils.GenerateJWT(user.ID, user.Email, user.Name, user.RoleName, h.App.Config.JWTSecret, h.App.Config.JWTExpiresInHours)
	if err != nil {
		utils.WriteError(w, http.StatusInternalServerError, "INTERNAL_ERROR", "Gagal membuat token JWT")
		return
	}

	_ = repositories.InsertAuditLog(r.Context(), h.App.DB, &user.ID, "LOGIN", "users", &user.ID, nil, map[string]any{"email": user.Email})

	utils.WriteJSON(w, http.StatusOK, "Login berhasil", models.AuthResponse{
		Token: token,
		User: models.UserProfile{
			ID:       user.ID,
			Name:     user.Name,
			Email:    user.Email,
			Role:     user.RoleName,
			IsActive: user.IsActive,
		},
	})
}

func (h *AuthHandler) Register(w http.ResponseWriter, r *http.Request) {
	h.registerInternal(w, r, false)
}

func (h *AuthHandler) AdminCreateUser(w http.ResponseWriter, r *http.Request) {
	h.registerInternal(w, r, true)
}

func (h *AuthHandler) registerInternal(w http.ResponseWriter, r *http.Request, allowRoleSelect bool) {
	var req models.RegisterRequest
	if err := json.NewDecoder(r.Body).Decode(&req); err != nil {
		utils.WriteError(w, http.StatusBadRequest, "BAD_REQUEST", "Format JSON tidak valid")
		return
	}
	req.Name = strings.TrimSpace(req.Name)
	req.Email = strings.TrimSpace(req.Email)
	if len(req.Name) < 2 || !strings.Contains(req.Email, "@") || len(req.Password) < 8 {
		utils.WriteError(w, http.StatusUnprocessableEntity, "VALIDATION_ERROR", "Nama minimal 2 karakter, email valid, dan password minimal 8 karakter")
		return
	}

	existing, err := repositories.FindUserByEmail(r.Context(), h.App.DB, req.Email)
	if err != nil {
		utils.WriteError(w, http.StatusInternalServerError, "DATABASE_ERROR", "Kesalahan basis data")
		return
	}
	if existing != nil {
		utils.WriteError(w, http.StatusConflict, "CONFLICT", "Email sudah terdaftar")
		return
	}

	roleName := "pengguna"
	if allowRoleSelect && req.Role != nil && *req.Role != "" {
		roleName = *req.Role
	}
	role, err := repositories.FindRoleByName(r.Context(), h.App.DB, roleName)
	if err != nil || role == nil {
		utils.WriteError(w, http.StatusBadRequest, "BAD_REQUEST", "Role tidak ditemukan")
		return
	}

	hash, err := utils.HashPassword(req.Password)
	if err != nil {
		utils.WriteError(w, http.StatusInternalServerError, "INTERNAL_ERROR", "Gagal memproses password")
		return
	}

	userID, err := repositories.CreateUser(r.Context(), h.App.DB, role.ID, req.Name, req.Email, hash)
	if err != nil {
		utils.WriteError(w, http.StatusInternalServerError, "DATABASE_ERROR", "Gagal menyimpan pengguna")
		return
	}

	_ = repositories.InsertAuditLog(r.Context(), h.App.DB, &userID, "REGISTER", "users", &userID, nil, map[string]any{"email": req.Email, "role": role.Name})

	msg := "Registrasi berhasil"
	if allowRoleSelect {
		msg = "Pengguna baru berhasil dibuat"
	}
	utils.WriteJSON(w, http.StatusCreated, msg, models.UserProfile{
		ID:       userID,
		Name:     req.Name,
		Email:    req.Email,
		Role:     role.Name,
		IsActive: true,
	})
}

func (h *AuthHandler) Me(w http.ResponseWriter, r *http.Request) {
	auth := middleware.GetAuthUser(r.Context())
	user, err := repositories.FindUserByID(r.Context(), h.App.DB, auth.ID)
	if err != nil {
		utils.WriteError(w, http.StatusInternalServerError, "DATABASE_ERROR", "Kesalahan basis data")
		return
	}
	if user == nil {
		utils.WriteError(w, http.StatusNotFound, "NOT_FOUND", "Pengguna tidak ditemukan")
		return
	}
	utils.WriteJSON(w, http.StatusOK, "Profil pengguna", models.UserProfile{
		ID:       user.ID,
		Name:     user.Name,
		Email:    user.Email,
		Role:     user.RoleName,
		IsActive: user.IsActive,
	})
}
