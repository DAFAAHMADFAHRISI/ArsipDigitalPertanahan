package bootstrap

import (
	"context"
	"net/http"
	"strings"

	"arsip-pertanahan-backend/internal/classification"
	"arsip-pertanahan-backend/internal/config"
	"arsip-pertanahan-backend/internal/db"
	"arsip-pertanahan-backend/internal/ocr"
	"arsip-pertanahan-backend/internal/router"
	"arsip-pertanahan-backend/internal/services"
	"arsip-pertanahan-backend/internal/storage"

	"github.com/joho/godotenv"
)

func BuildApp(ctx context.Context) (http.Handler, *config.AppConfig, error) {
	_ = godotenv.Load()

	cfg, err := config.Load()
	if err != nil {
		return nil, nil, err
	}

	pool, err := db.Connect(ctx, cfg.DatabaseURL)
	if err != nil {
		return nil, nil, err
	}

	var store storage.StorageProvider
	if strings.EqualFold(cfg.StorageProvider, "supabase") {
		store = storage.NewSupabaseStorage(cfg.SupabaseURL, cfg.SupabaseSecretKey, cfg.SupabaseStorageBucket)
	} else {
		store = storage.NewLocalStorage(cfg.StorageLocalPath)
	}

	services.SeedDefaultAdminIfEmpty(ctx, pool, cfg)

	app := &services.AppContainer{
		DB:         pool,
		Config:     cfg,
		Storage:    store,
		OCR:        ocr.NewTesseractOcr(cfg.TesseractCmd, cfg.TesseractLang),
		Classifier: classification.NewRuleBasedClassifier(),
	}

	return router.New(app), cfg, nil
}
