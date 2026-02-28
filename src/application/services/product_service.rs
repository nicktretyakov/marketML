use async_trait::async_trait;
use std::sync::Arc;
use tokio::sync::RwLock;
use dashmap::DashMap;
use crate::domain::entities::Product;
use crate::core::error::{DomainResult, DomainError};
use crate::core::event_bus::{EventBus, ProductEvent, InMemoryEventBus};
use crate::core::repository::Repository;

#[async_trait]
pub trait ProductRepository: Repository<Product, String> + Send + Sync {
    async fn find_by_name(&self, name: &str) -> DomainResult<Vec<Product>>;
    async fn find_with_discount(&self) -> DomainResult<Vec<Product>>;
}

pub struct ProductService<Repo> {
    repository: Arc<RwLock<Repo>>,
    event_bus: Arc<InMemoryEventBus>,
    cache: DashMap<String, Product>,
}

impl<Repo: ProductRepository> ProductService<Repo> {
    pub fn new(repository: Repo, event_bus: Arc<InMemoryEventBus>) -> Self {
        Self {
            repository: Arc::new(RwLock::new(repository)),
            event_bus,
            cache: DashMap::new(),
        }
    }
    
    pub async fn create_product(&self, name: String, price: f64, stock: u32) -> DomainResult<Product> {
        let mut product = Product::create(name.clone(), price, stock)?;
        
        {
            let repo = self.repository.write().await;
            product = repo.save(product).await?;
        }
        
        self.event_bus.publish_product(ProductEvent::Created {
            id: product.id().0.to_string(),
            name,
        }).await;
        
        self.cache.insert(product.id().0.to_string(), product.clone());
        
        Ok(product)
    }
    
    pub async fn apply_discount(&self, product_id: &str, percentage: f64, days: i64) -> DomainResult<()> {
        let mut product = {
            let repo = self.repository.read().await;
            repo.find_by_id(&product_id.to_string())
                .await?
                .ok_or_else(|| DomainError::NotFound(product_id.to_string()))?
        };
        
        product.apply_discount(percentage, days)?;
        
        {
            let repo = self.repository.write().await;
            repo.save(product.clone()).await?;
        }
        
        self.cache.remove(product_id);
        
        self.event_bus.publish_product(ProductEvent::DiscountApplied {
            id: product_id.to_string(),
            discount: percentage,
        }).await;
        
        Ok(())
    }
    
    pub async fn get_product(&self, id: &str) -> DomainResult<Product> {
        if let Some(product) = self.cache.get(id) {
            return Ok(product.clone());
        }
        
        let repo = self.repository.read().await;
        let product = repo.find_by_id(&id.to_string())
            .await?
            .ok_or_else(|| DomainError::NotFound(id.to_string()))?;
        
        self.cache.insert(id.to_string(), product.clone());
        
        Ok(product)
    }
}