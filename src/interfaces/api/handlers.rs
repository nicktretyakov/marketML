use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use validator::Validate;
use super::state::AppState;

#[derive(Deserialize, Validate)]
pub struct CreateProductRequest {
    #[validate(length(min = 1, max = 200))]
    pub name: String,
    #[validate(range(min = 0.01))]
    pub price: f64,
    #[validate(range(min = 0))]
    pub stock: u32,
}

#[derive(Serialize)]
pub struct ProductResponse {
    pub id: String,
    pub name: String,
    pub price: f64,
    pub final_price: f64,
    pub stock: u32,
    pub has_discount: bool,
}

impl From<crate::domain::entities::Product> for ProductResponse {
    fn from(product: crate::domain::entities::Product) -> Self {
        Self {
            id: product.id().0.to_string(),
            name: product.name().to_string(),
            price: product.price().amount(),
            final_price: product.final_price().amount(),
            stock: product.stock_quantity(),
            has_discount: product.has_discount(),
        }
    }
}

pub async fn create_product(
    State(state): State<Arc<AppState>>,
    Json(request): Json<CreateProductRequest>,
) -> impl IntoResponse {
    if let Err(e) = request.validate() {
        return (StatusCode::BAD_REQUEST, Json(serde_json::json!({
            "error": "Validation failed",
            "details": e.to_string()
        }))).into_response();
    }
    
    match state.product_service
        .create_product(request.name, request.price, request.stock)
        .await 
    {
        Ok(product) => (StatusCode::CREATED, Json(ProductResponse::from(product))).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({
            "error": e.to_string()
        }))).into_response(),
    }
}

pub async fn get_product(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.product_service.get_product(&id).await {
        Ok(product) => (StatusCode::OK, Json(ProductResponse::from(product))).into_response(),
        Err(e) => (StatusCode::NOT_FOUND, Json(serde_json::json!({
            "error": e.to_string()
        }))).into_response(),
    }
}

pub async fn apply_discount(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(request): Json<ApplyDiscountRequest>,
) -> impl IntoResponse {
    match state.product_service.apply_discount(&id, request.percentage, request.days).await {
        Ok(_) => (StatusCode::OK, Json(serde_json::json!({"success": true}))).into_response(),
        Err(e) => (StatusCode::BAD_REQUEST, Json(serde_json::json!({
            "error": e.to_string()
        }))).into_response(),
    }
}

pub async fn delete_product(
    State(_state): State<Arc<AppState>>,
    Path(_id): Path<String>,
) -> impl IntoResponse {
    (StatusCode::NO_CONTENT, "").into_response()
}

pub async fn create_order(
    State(_state): State<Arc<AppState>>,
) -> impl IntoResponse {
    (StatusCode::NOT_IMPLEMENTED, "").into_response()
}

pub async fn checkout(
    State(_state): State<Arc<AppState>>,
    Path(_id): Path<String>,
) -> impl IntoResponse {
    (StatusCode::NOT_IMPLEMENTED, "").into_response()
}

#[derive(Deserialize)]
pub struct ApplyDiscountRequest {
    pub percentage: f64,
    pub days: i64,
}

pub async fn health_check() -> impl IntoResponse {
    Json(serde_json::json!({
        "status": "healthy",
        "timestamp": chrono::Utc::now().to_rfc3339()
    }))
}