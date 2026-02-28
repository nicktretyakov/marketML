use sqlx::{PgPool, Row};
use crate::domain::entities::Product;
use crate::core::error::{DomainResult, DomainError};
use crate::application::services::product_service::ProductRepository;
use async_trait::async_trait;
use crate::core::repository::Repository;

pub struct PostgresProductRepository {
    pool: PgPool,
}

impl PostgresProductRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
    
    fn map_row_to_product(row: &sqlx::postgres::PgRow) -> Option<Product> {
        let name: String = row.get("name");
        let price: f64 = row.get("price");
        let stock_quantity: i32 = row.get("stock_quantity");
        
        Product::create(name, price, stock_quantity as u32).ok()
    }
}

#[async_trait]
impl Repository<Product, String> for PostgresProductRepository {
    async fn find_by_id(&self, id: &String) -> DomainResult<Option<Product>> {
        let row = sqlx::query(
            "SELECT id, name, price, stock_quantity, version FROM products WHERE id = $1"
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| DomainError::Infrastructure(e.to_string()))?;
        
        Ok(row.as_ref().and_then(|r| Self::map_row_to_product(r)))
    }
    
    async fn save(&self, entity: Product) -> DomainResult<Product> {
        sqlx::query(
            "INSERT INTO products (id, name, price, stock_quantity, version)
             VALUES ($1, $2, $3, $4, $5)
             ON CONFLICT (id) DO UPDATE SET
             name = $2, price = $3, stock_quantity = $4, version = $5"
        )
        .bind(entity.id().0.to_string())
        .bind(entity.name())
        .bind(entity.price().amount())
        .bind(entity.stock_quantity() as i32)
        .bind(entity.version() as i32)
        .execute(&self.pool)
        .await
        .map_err(|e| DomainError::Infrastructure(e.to_string()))?;
        
        Ok(entity)
    }
    
    async fn delete(&self, id: &String) -> DomainResult<()> {
        sqlx::query("DELETE FROM products WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(|e| DomainError::Infrastructure(e.to_string()))?;
        Ok(())
    }
}

#[async_trait]
impl ProductRepository for PostgresProductRepository {
    async fn find_by_name(&self, name: &str) -> DomainResult<Vec<Product>> {
        let rows = sqlx::query(
            "SELECT id, name, price, stock_quantity, version FROM products WHERE name ILIKE $1"
        )
        .bind(format!("%{}%", name))
        .fetch_all(&self.pool)
        .await
        .map_err(|e| DomainError::Infrastructure(e.to_string()))?;
        
        Ok(rows.iter()
            .filter_map(|r| Self::map_row_to_product(r))
            .collect())
    }
    
    async fn find_with_discount(&self) -> DomainResult<Vec<Product>> {
        Ok(Vec::new())
    }
}