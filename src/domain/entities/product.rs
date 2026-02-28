use crate::domain::value_objects::*;
use crate::core::error::{DomainResult, DomainError};

#[derive(Clone, Debug)]
pub struct Product {
    id: EntityId,
    name: String,
    description: Option<String>,
    price: Money,
    discount: Option<Discount>,
    stock_quantity: u32,
    version: u64,
}

impl Product {
    pub fn create(name: String, price: f64, stock_quantity: u32) -> DomainResult<Self> {
        if name.trim().is_empty() {
            return Err(DomainError::Validation("Name cannot be empty".into()));
        }
        
        let money = Money::try_new(price, Currency::USD)
            .map_err(|e| DomainError::Validation(e))?;
        
        Ok(Self {
            id: EntityId::new(),
            name,
            description: None,
            price: money,
            discount: None,
            stock_quantity,
            version: 1,
        })
    }
    
    pub fn id(&self) -> &EntityId { &self.id }
    pub fn name(&self) -> &str { &self.name }
    pub fn price(&self) -> &Money { &self.price }
    pub fn stock_quantity(&self) -> u32 { self.stock_quantity }
    pub fn version(&self) -> u64 { self.version }
    
    // ✅ Добавлен getter для discount
    pub fn has_discount(&self) -> bool {
        self.discount.is_some()
    }
    
    pub fn final_price(&self) -> Money {
        match &self.discount {
            Some(d) if d.is_valid() => self.price.apply_discount(d.percentage()),
            _ => self.price.clone(),
        }
    }
    
    pub fn apply_discount(&mut self, percentage: f64, days: i64) -> DomainResult<()> {
        if self.stock_quantity == 0 {
            return Err(DomainError::BusinessRule(
                "Cannot apply discount to out-of-stock product".into()
            ));
        }
        
        let discount = Discount::new(percentage, days)
            .map_err(|e| DomainError::Validation(e))?;
        
        self.discount = Some(discount);
        self.version += 1;
        Ok(())
    }
    
    pub fn remove_discount(&mut self) {
        self.discount = None;
        self.version += 1;
    }
    
    pub fn update_stock(&mut self, quantity: u32, expected_version: u64) -> DomainResult<()> {
        if self.version != expected_version {
            return Err(DomainError::Concurrency(
                "Version mismatch - concurrent modification detected".into()
            ));
        }
        
        if quantity > self.stock_quantity {
            return Err(DomainError::BusinessRule("Insufficient stock".into()));
        }
        
        self.stock_quantity -= quantity;
        self.version += 1;
        Ok(())
    }
    
    pub fn restock(&mut self, quantity: u32) {
        self.stock_quantity += quantity;
        self.version += 1;
    }
}