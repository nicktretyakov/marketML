mod core;
mod domain;
mod application;
mod infrastructure;
mod interfaces;

use std::sync::Arc;
use std::net::SocketAddr;  // ✅ Добавлен импорт
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use interfaces::api::{create_router, AppState};
use application::services::ProductService;
use infrastructure::repositories::PostgresProductRepository;
use core::event_bus::InMemoryEventBus;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(
            std::env::var("RUST_LOG").unwrap_or_else(|_| "info".into()),
        ))
        .with(tracing_subscriber::fmt::layer())
        .init();
    
    tracing::info!("🚀 Starting Marketplace Service...");
    
    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://user:pass@localhost/marketplace".into());
    
    let db_pool = infrastructure::database::create_pool(&database_url).await?;
    
    let redis_url = std::env::var("REDIS_URL")
        .unwrap_or_else(|_| "redis://127.0.0.1".into());
    
    let redis = redis::Client::open(redis_url)?;
    
    let event_bus = Arc::new(InMemoryEventBus::new());
    
    let product_repo = PostgresProductRepository::new(db_pool.clone());
    
    let product_service = ProductService::new(product_repo, event_bus.clone());
    
    let state = Arc::new(AppState::new(
        product_service,
        db_pool,
        redis,
        event_bus,
    ));
    
    let app = create_router(state);
    
    // ✅ Исправлено: явная типизация SocketAddr
    let addr: SocketAddr = "0.0.0.0:3000".parse().unwrap();
    tracing::info!("📡 Server listening on {}", addr);
    
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;
    
    Ok(())
}