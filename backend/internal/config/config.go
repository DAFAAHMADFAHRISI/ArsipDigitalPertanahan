package config

import (
	"fmt"
	"os"
	"strconv"
)

type AppConfig struct {
	DatabaseURL             string
	ServerHost              string
	ServerPort              string
	JWTSecret               string
	JWTExpiresInHours       int
	StorageProvider         string
	StorageLocalPath        string
	SupabaseURL             string
	SupabaseSecretKey       string
	SupabaseStorageBucket   string
	MaxUploadSizeBytes      int64
	TesseractCmd            string
	TesseractLang           string
	ConfidenceThreshold     float64
	CORSAllowedOrigin       string
}

func Load() (*AppConfig, error) {
	dbURL := os.Getenv("DATABASE_URL")
	if dbURL == "" {
		return nil, fmt.Errorf("DATABASE_URL wajib diatur di environment")
	}

	jwtSecret := os.Getenv("JWT_SECRET")
	if jwtSecret == "" {
		jwtSecret = "dev_secret_key_minimal_32_karakter_arsip_pertanahan"
	}

	jwtHours := 24
	if v, err := strconv.Atoi(os.Getenv("JWT_EXPIRES_IN_HOURS")); err == nil && v > 0 {
		jwtHours = v
	}

	maxMB := int64(25)
	if v, err := strconv.ParseInt(os.Getenv("MAX_UPLOAD_SIZE_MB"), 10, 64); err == nil && v > 0 {
		maxMB = v
	}

	threshold := 0.75
	if v, err := strconv.ParseFloat(os.Getenv("CLASSIFICATION_CONFIDENCE_THRESHOLD"), 64); err == nil && v > 0 {
		threshold = v
	}

	port := os.Getenv("PORT")
	if port == "" {
		port = getEnvOrDefault("SERVER_PORT", "8080")
	}

	return &AppConfig{
		DatabaseURL:           dbURL,
		ServerHost:            getEnvOrDefault("SERVER_HOST", "0.0.0.0"),
		ServerPort:            port,
		JWTSecret:             jwtSecret,
		JWTExpiresInHours:     jwtHours,
		StorageProvider:       getEnvOrDefault("STORAGE_PROVIDER", "local"),
		StorageLocalPath:      getEnvOrDefault("STORAGE_LOCAL_PATH", "./storage/documents"),
		SupabaseURL:           os.Getenv("SUPABASE_URL"),
		SupabaseSecretKey:     os.Getenv("SUPABASE_SECRET_KEY"),
		SupabaseStorageBucket: getEnvOrDefault("SUPABASE_STORAGE_BUCKET", "arsip-pertanahan"),
		MaxUploadSizeBytes:    maxMB * 1024 * 1024,
		TesseractCmd:          getEnvOrDefault("TESSERACT_CMD", "tesseract"),
		TesseractLang:         getEnvOrDefault("TESSERACT_LANG", "ind+eng"),
		ConfidenceThreshold:   threshold,
		CORSAllowedOrigin:     getEnvOrDefault("CORS_ALLOWED_ORIGIN", "*"),
	}, nil
}

func getEnvOrDefault(key, fallback string) string {
	if v := os.Getenv(key); v != "" {
		return v
	}
	return fallback
}
