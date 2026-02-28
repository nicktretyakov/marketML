// ✅ Объявляем подмодули
mod handlers;
mod state;

// ✅ Импортируем всё из подмодулей
pub use handlers::*;
pub use state::AppState;

use axum::{Router, routing::{get, post, put, delete}};
use tower_http::cors::{CorsLayer, Any};
use std::sync::Arc;

pub fn create_router(state: Arc<AppState>) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);
    
    Router::new()
        .route("/api/v1/products", post(create_product))
        .route("/api/v1/products/:id", get(get_product))
        .route("/api/v1/products/:id/discount", put(apply_discount))
        .route("/api/v1/products/:id", delete(delete_product))
        .route("/api/v1/orders", post(create_order))
        .route("/api/v1/orders/:id/checkout", post(checkout))
        .route("/health", get(health_check))
        .layer(cors)
        .with_state(state)
}