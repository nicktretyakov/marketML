use sqlx::postgres::PgPoolOptions;
use crate::core::error::DomainResult;

pub async fn create_pool(database_url: &str) -> DomainResult<sqlx::PgPool> {
    PgPoolOptions::new()
        .max_connections(20)
        .min_connections(5)
        .connect(database_url)
        .await
        .map_err(|e| crate::core::error::DomainError::Infrastructure(e.to_string()))
}