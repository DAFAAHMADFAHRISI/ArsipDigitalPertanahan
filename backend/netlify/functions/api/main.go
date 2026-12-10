package main

import (
	"context"
	"log"
	"net/http"
	"sync"

	"arsip-pertanahan-backend/internal/bootstrap"

	"github.com/aws/aws-lambda-go/events"
	"github.com/aws/aws-lambda-go/lambda"
	"github.com/awslabs/aws-lambda-go-api-proxy/httpadapter"
)

var (
	once    sync.Once
	adapter *httpadapter.HandlerAdapter
	initErr error
)

func initHandler() {
	var handler http.Handler
	handler, _, initErr = bootstrap.BuildApp(context.Background())
	if initErr != nil {
		log.Printf("Gagal inisialisasi Netlify Function: %v", initErr)
		return
	}
	adapter = httpadapter.New(handler)
}

func Handler(ctx context.Context, req events.APIGatewayProxyRequest) (events.APIGatewayProxyResponse, error) {
	once.Do(initHandler)
	if initErr != nil {
		return events.APIGatewayProxyResponse{
			StatusCode: http.StatusInternalServerError,
			Body:       `{"success":false,"error_code":"INIT_ERROR","message":"Konfigurasi backend belum lengkap"}`,
		}, nil
	}
	return adapter.ProxyWithContext(ctx, req)
}

func main() {
	lambda.Start(Handler)
}
