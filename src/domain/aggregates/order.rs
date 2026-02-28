use crate::domain::value_objects::*;
use crate::core::error::{DomainResult, DomainError};
use crate::core::event_bus::OrderEvent;

#[derive(Clone, Debug, PartialEq)]
pub enum OrderStatus {
    Pending,
    Confirmed,
    Paid,
    Shipped,
    Delivered,
    Cancelled,
}

#[derive(Clone, Debug)]
pub struct OrderItem {
    pub product_id: EntityId,
    pub product_name: String,
    pub quantity: u32,
    pub unit_price: Money,
    pub subtotal: Money,
}

pub struct Order {
    id: EntityId,
    user_id: EntityId,
    items: Vec<OrderItem>,
    total: Money,
    status: OrderStatus,
    version: u64,
    events: Vec<OrderEvent>,
}

impl Order {
    pub fn create(user_id: EntityId) -> Self {
        let id = EntityId::new();
        Self {
            id: id.clone(),
            user_id,
            items: Vec::new(),
            total: Money::new(0.0, Currency::USD),
            status: OrderStatus::Pending,
            version: 1,
            events: vec![],
        }
    }
    
    pub fn id(&self) -> &EntityId { &self.id }
    pub fn user_id(&self) -> &EntityId { &self.user_id }
    pub fn status(&self) -> &OrderStatus { &self.status }
    pub fn total(&self) -> &Money { &self.total }
    pub fn items(&self) -> &[OrderItem] { &self.items }
    
    pub fn add_item(&mut self, product_id: EntityId, product_name: String, 
                    quantity: u32, unit_price: Money) -> DomainResult<()> {
        if self.status != OrderStatus::Pending {
            return Err(DomainError::BusinessRule(
                "Can only add items to pending order".into()
            ));
        }
        
        let subtotal = Money::new(unit_price.amount() * quantity as f64, Currency::USD);
        self.total = self.total.add(&subtotal)
            .map_err(|e| DomainError::BusinessRule(e))?;
        
        self.items.push(OrderItem {
            product_id,
            product_name,
            quantity,
            unit_price,
            subtotal,
        });
        
        self.version += 1;
        Ok(())
    }
    
    pub fn confirm(&mut self) -> DomainResult<()> {
        if self.items.is_empty() {
            return Err(DomainError::BusinessRule("Cannot confirm empty order".into()));
        }
        
        self.status = OrderStatus::Confirmed;
        self.version += 1;
        Ok(())
    }
    
    pub fn pay(&mut self) -> DomainResult<()> {
        if self.status != OrderStatus::Confirmed {
            return Err(DomainError::BusinessRule("Can only pay confirmed orders".into()));
        }
        
        self.status = OrderStatus::Paid;
        self.version += 1;
        self.events.push(OrderEvent::Paid { id: self.id.0.to_string() });
        Ok(())
    }
    
    pub fn cancel(&mut self) -> DomainResult<()> {
        if self.status == OrderStatus::Shipped || self.status == OrderStatus::Delivered {
            return Err(DomainError::BusinessRule("Cannot cancel shipped order".into()));
        }
        
        self.status = OrderStatus::Cancelled;
        self.version += 1;
        self.events.push(OrderEvent::Cancelled { id: self.id.0.to_string() });
        Ok(())
    }
}