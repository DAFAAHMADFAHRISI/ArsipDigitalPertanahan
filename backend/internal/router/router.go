package router

import (
	"net/http"

	"arsip-pertanahan-backend/internal/handlers"
	"arsip-pertanahan-backend/internal/middleware"
	"arsip-pertanahan-backend/internal/services"

	"github.com/go-chi/chi/v5"
	chimw "github.com/go-chi/chi/v5/middleware"
	"github.com/go-chi/cors"
)

func New(app *services.AppContainer) http.Handler {
	r := chi.NewRouter()
	r.Use(chimw.Recoverer)
	r.Use(cors.Handler(cors.Options{
		AllowedOrigins:   []string{app.Config.CORSAllowedOrigin, "http://localhost:5173"},
		AllowedMethods:   []string{"GET", "POST", "PUT", "PATCH", "DELETE", "OPTIONS"},
		AllowedHeaders:   []string{"Accept", "Authorization", "Content-Type"},
		ExposedHeaders:   []string{"Content-Disposition"},
		AllowCredentials: false,
		MaxAge:           300,
	}))

	authH := &handlers.AuthHandler{App: app}
	dashH := &handlers.DashboardHandler{App: app}
	docH := &handlers.DocumentHandler{App: app}
	clsH := &handlers.ClassificationHandler{App: app}
	userH := &handlers.UserHandler{App: app}
	auditH := &handlers.AuditHandler{App: app}

	registerRoutes := func(api chi.Router) {
		api.Post("/auth/login", authH.Login)
		api.Post("/auth/register", authH.Register)

		api.Group(func(priv chi.Router) {
			priv.Use(middleware.JWTAuth(app.Config.JWTSecret))

			priv.Get("/auth/me", authH.Me)
			priv.Get("/dashboard/statistics", dashH.GetStatistics)

			priv.Get("/documents", docH.List)
			priv.Get("/documents/{id}", docH.GetByID)
			priv.Get("/documents/{id}/preview", docH.Preview)
			priv.Get("/documents/{id}/versions", docH.ListVersions)

			priv.With(middleware.RequireRoles("admin", "petugas")).Post("/documents/upload", docH.Upload)
			priv.With(middleware.RequireRoles("admin", "petugas", "verifikator")).Put("/documents/{id}/metadata", docH.UpdateMetadata)
			priv.With(middleware.RequireRoles("admin", "petugas")).Post("/documents/{id}/versions", docH.CreateVersion)
			priv.With(middleware.RequireRoles("admin", "petugas")).Post("/documents/{id}/restore/{version_id}", docH.RestoreVersion)

			priv.With(middleware.RequireRoles("admin", "verifikator")).Get("/classifications/pending", clsH.ListPending)
			priv.With(middleware.RequireRoles("admin", "verifikator")).Post("/classifications/{id}/verify", clsH.Verify)

			priv.With(middleware.RequireRoles("admin", "verifikator")).Get("/audit-logs", auditH.List)

			priv.With(middleware.RequireRoles("admin")).Get("/users", userH.ListUsers)
			priv.With(middleware.RequireRoles("admin")).Post("/users", authH.AdminCreateUser)
			priv.With(middleware.RequireRoles("admin")).Patch("/users/{id}/role", userH.UpdateUserRole)
			priv.With(middleware.RequireRoles("admin")).Get("/roles", userH.ListRoles)
		})
	}

	// Mendukung path /api/v1/... (lokal & redirect Netlify) serta /.netlify/functions/api/...
	r.Route("/api/v1", registerRoutes)
	r.Route("/.netlify/functions/api", registerRoutes)

	return r
}
