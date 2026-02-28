use std::sync::Arc;
use sqlx::PgPool;
use redis::Client as RedisClient;
use crate::application::services::ProductService;
use crate::infrastructure::repositories::PostgresProductRepository;
use crate::core::event_bus::InMemoryEventBus;

pub struct AppState {
    pub product_service: Arc<ProductService<PostgresProductRepository>>,
    pub db_pool: PgPool,
    pub redis: RedisClient,
    pub event_bus: Arc<InMemoryEventBus>,
}

impl AppState {
    pub fn new(
        product_service: ProductService<PostgresProductRepository>,
        db_pool: PgPool,
        redis: RedisClient,
        event_bus: Arc<InMemoryEventBus>,
    ) -> Self {
        Self {
            product_service: Arc::new(product_service),
            db_pool,
            redis,
            event_bus,
        }
    }
}