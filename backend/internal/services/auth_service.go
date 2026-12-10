package services

import (
	"context"
	"log"

	"arsip-pertanahan-backend/internal/config"
	"arsip-pertanahan-backend/internal/repositories"
	"arsip-pertanahan-backend/internal/utils"

	"github.com/jackc/pgx/v5/pgxpool"
)

func SeedDefaultAdminIfEmpty(ctx context.Context, pool *pgxpool.Pool, _ *config.AppConfig) {
	count, err := repositories.CountUsers(ctx, pool)
	if err != nil || count > 0 {
		return
	}

	role, err := repositories.FindRoleByName(ctx, pool, "admin")
	if err != nil || role == nil {
		log.Printf("Seed admin dilewati: role admin tidak ditemukan")
		return
	}

	hash, err := utils.HashPassword("Admin123!")
	if err != nil {
		return
	}

	id, err := repositories.CreateUser(ctx, pool, role.ID, "Administrator Utama", "admin@arsip.go.id", hash)
	if err != nil {
		log.Printf("Gagal membuat default admin: %v", err)
		return
	}
	log.Printf("Default admin dibuat (id=%d): email=admin@arsip.go.id, password=Admin123!", id)
}
