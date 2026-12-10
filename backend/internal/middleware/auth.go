package middleware

import (
	"context"
	"net/http"
	"strings"

	"arsip-pertanahan-backend/internal/utils"
)

type contextKey string

const authUserKey contextKey = "auth_user"

type AuthUser struct {
	ID    int64
	Email string
	Name  string
	Role  string
}

func (a *AuthUser) HasAnyRole(allowed ...string) bool {
	for _, r := range allowed {
		if strings.EqualFold(a.Role, r) {
			return true
		}
	}
	return false
}

func JWTAuth(jwtSecret string) func(http.Handler) http.Handler {
	return func(next http.Handler) http.Handler {
		return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
			authHeader := r.Header.Get("Authorization")
			if !strings.HasPrefix(authHeader, "Bearer ") {
				utils.WriteError(w, http.StatusUnauthorized, "UNAUTHORIZED", "Header Authorization Bearer tidak ditemukan")
				return
			}
			tokenStr := strings.TrimSpace(strings.TrimPrefix(authHeader, "Bearer "))
			claims, err := utils.VerifyJWT(tokenStr, jwtSecret)
			if err != nil {
				utils.WriteError(w, http.StatusUnauthorized, "UNAUTHORIZED", "Token tidak valid atau telah kedaluwarsa")
				return
			}

			user := &AuthUser{
				ID:    claims.Sub,
				Email: claims.Email,
				Name:  claims.Name,
				Role:  claims.Role,
			}
			ctx := context.WithValue(r.Context(), authUserKey, user)
			next.ServeHTTP(w, r.WithContext(ctx))
		})
	}
}

func RequireRoles(allowed ...string) func(http.Handler) http.Handler {
	return func(next http.Handler) http.Handler {
		return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
			user := GetAuthUser(r.Context())
			if user == nil {
				utils.WriteError(w, http.StatusUnauthorized, "UNAUTHORIZED", "Autentikasi diperlukan")
				return
			}
			if !user.HasAnyRole(allowed...) {
				utils.WriteError(w, http.StatusForbidden, "FORBIDDEN", "Role Anda tidak memiliki izin untuk aksi ini")
				return
			}
			next.ServeHTTP(w, r)
		})
	}
}

func GetAuthUser(ctx context.Context) *AuthUser {
	u, _ := ctx.Value(authUserKey).(*AuthUser)
	return u
}
