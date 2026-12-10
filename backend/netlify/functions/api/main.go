package main

import (
	"context"
	"encoding/json"
	"log"
	"net/http"
	"strings"
	"sync"

	"arsip-pertanahan-backend/internal/bootstrap"

	"github.com/aws/aws-lambda-go/events"
	"github.com/aws/aws-lambda-go/lambda"
	"github.com/awslabs/aws-lambda-go-api-proxy/httpadapter"
)

var (
	mu      sync.Mutex
	adapter *httpadapter.HandlerAdapter
)

func getAdapter() (*httpadapter.HandlerAdapter, error) {
	mu.Lock()
	defer mu.Unlock()

	if adapter != nil {
		return adapter, nil
	}

	handler, _, err := bootstrap.BuildApp(context.Background())
	if err != nil {
		return nil, err
	}
	adapter = httpadapter.New(handler)
	return adapter, nil
}

func safeErrorMessage(err error) string {
	msg := err.Error()
	if strings.Contains(msg, "DATABASE_URL wajib") {
		return "DATABASE_URL belum diatur di Environment Variables Netlify"
	}
	if strings.Contains(msg, "parse DATABASE_URL") {
		return "Format DATABASE_URL tidak valid (pastikan tanpa tanda kurung siku [ ] di sekitar password)"
	}
	if strings.Contains(msg, "ping database") || strings.Contains(msg, "pool koneksi") {
		return "Gagal terhubung ke database Supabase (pastikan memakai URI Session Pooler IPv4, bukan Direct connection db.*.supabase.co)"
	}
	return "Konfigurasi backend belum lengkap: " + msg
}

func Handler(ctx context.Context, req events.APIGatewayProxyRequest) (events.APIGatewayProxyResponse, error) {
	adp, err := getAdapter()
	if err != nil {
		log.Printf("Gagal inisialisasi Netlify Function: %v", err)
		body, _ := json.Marshal(map[string]any{
			"success":    false,
			"error_code": "INIT_ERROR",
			"message":    safeErrorMessage(err),
		})
		return events.APIGatewayProxyResponse{
			StatusCode: http.StatusInternalServerError,
			Headers:    map[string]string{"Content-Type": "application/json"},
			Body:       string(body),
		}, nil
	}
	return adp.ProxyWithContext(ctx, req)
}

func main() {
	lambda.Start(Handler)
}
