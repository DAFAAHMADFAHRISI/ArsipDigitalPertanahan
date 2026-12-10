package main

import (
	"context"
	"log"
	"net/http"

	"arsip-pertanahan-backend/internal/bootstrap"
)

func main() {
	ctx := context.Background()
	handler, cfg, err := bootstrap.BuildApp(ctx)
	if err != nil {
		log.Fatalf("Gagal menginisialisasi aplikasi: %v", err)
	}

	addr := cfg.ServerHost + ":" + cfg.ServerPort
	log.Printf("Backend Go berjalan di http://%s", addr)
	if err := http.ListenAndServe(addr, handler); err != nil {
		log.Fatalf("Server berhenti: %v", err)
	}
}
