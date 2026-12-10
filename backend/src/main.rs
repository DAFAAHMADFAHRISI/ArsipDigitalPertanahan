mod classification;
mod config;
mod handlers;
mod middleware;
mod models;
mod ocr;
mod repositories;
mod routes;
mod services;
mod storage;
mod utils;

use axum::http::{header, Method};
use sqlx::postgres::PgPoolOptions;
use std::sync::Arc;
use tokio::net::TcpListener;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::classification::RuleBasedClassifier;
use crate::config::{AppConfig, AppState};
use crate::ocr::tesseract::TesseractOcr;
use crate::storage::local::LocalStorage;
use crate::storage::supabase::SupabaseStorage;
use crate::storage::StorageProvider;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,arsip_pertanahan_backend=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let config = AppConfig::from_env().expect("Konfigurasi environment tidak valid");

    tracing::info!("Menghubungkan ke PostgreSQL (Supabase)...");
    let db = PgPoolOptions::new()
        .max_connections(10)
        .connect(&config.database_url)
        .await
        .expect("Gagal terhubung ke PostgreSQL");

    if config.run_migrations {
        tracing::info!("Menjalankan migrasi SQLx...");
        sqlx::migrate!("./migrations")
            .run(&db)
            .await
            .expect("Gagal menjalankan migrasi database");
    }

    let storage: Arc<dyn StorageProvider> =
        if config.storage_provider.eq_ignore_ascii_case("supabase") {
            tracing::info!(
                "Menggunakan Supabase Storage (bucket: {})",
                config.supabase_storage_bucket
            );
            Arc::new(SupabaseStorage::new(
                config.supabase_url.clone(),
                config.supabase_secret_key.clone(),
                config.supabase_storage_bucket.clone(),
            ))
        } else {
            tracing::info!("Menggunakan Local Storage ({})", config.storage_local_path);
            Arc::new(LocalStorage::new(&config.storage_local_path))
        };

    let ocr = Arc::new(TesseractOcr::new(
        config.tesseract_cmd.clone(),
        config.tesseract_lang.clone(),
    ));
    let classifier = Arc::new(RuleBasedClassifier::new());

    let state = AppState {
        db,
        config: config.clone(),
        storage,
        ocr,
        classifier,
    };

    if let Err(err) = services::auth_service::seed_default_admin_if_empty(&state).await {
        tracing::warn!("Seed admin gagal: {}", err);
    }

    let cors = CorsLayer::new()
        .allow_origin(
            config
                .cors_allowed_origin
                .parse::<axum::http::HeaderValue>()
                .unwrap_or_else(|_| "*".parse().unwrap()),
        )
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([header::AUTHORIZATION, header::CONTENT_TYPE, header::ACCEPT])
        .allow_credentials(false)
        .expose_headers([header::CONTENT_DISPOSITION]);

    let app = routes::api_router(config.max_upload_size_bytes)
        .with_state(state)
        .layer(cors)
        .layer(TraceLayer::new_for_http());

    let addr = format!("{}:{}", config.server_host, config.server_port);
    tracing::info!("Server Backend berjalan di http://{}", addr);

    let listener = TcpListener::bind(&addr)
        .await
        .expect("Gagal melakukan bind port server");
    axum::serve(listener, app)
        .await
        .expect("Server Axum berhenti secara tidak terduga");
}
