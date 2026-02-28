use async_trait::async_trait;
use tokio::sync::broadcast;
use chrono;

pub trait DomainEvent: Clone + Send + Sync + 'static {
    fn event_type(&self) -> &'static str;
    fn timestamp(&self) -> chrono::DateTime<chrono::Utc>;
}

#[derive(Clone)]
pub enum ProductEvent {
    Created { id: String, name: String },
    Updated { id: String, price: f64 },
    DiscountApplied { id: String, discount: f64 },
    Deleted { id: String },
}

#[derive(Clone)]
pub enum OrderEvent {
    Created { id: String, user_id: String, total: f64 },
    Paid { id: String },
    Shipped { id: String },
    Cancelled { id: String },
}

impl DomainEvent for ProductEvent {
    fn event_type(&self) -> &'static str {
        match self {
            ProductEvent::Created { .. } => "product.created",
            ProductEvent::Updated { .. } => "product.updated",
            ProductEvent::DiscountApplied { .. } => "product.discount_applied",
            ProductEvent::Deleted { .. } => "product.deleted",
        }
    }
    
    fn timestamp(&self) -> chrono::DateTime<chrono::Utc> {
        chrono::Utc::now()
    }
}

impl DomainEvent for OrderEvent {
    fn event_type(&self) -> &'static str {
        match self {
            OrderEvent::Created { .. } => "order.created",
            OrderEvent::Paid { .. } => "order.paid",
            OrderEvent::Shipped { .. } => "order.shipped",
            OrderEvent::Cancelled { .. } => "order.cancelled",
        }
    }
    
    fn timestamp(&self) -> chrono::DateTime<chrono::Utc> {
        chrono::Utc::now()
    }
}

#[async_trait]
pub trait EventBus: Send + Sync {
    async fn publish_product(&self, event: ProductEvent);
    async fn publish_order(&self, event: OrderEvent);
    fn subscribe_product(&self) -> broadcast::Receiver<ProductEvent>;
    fn subscribe_order(&self) -> broadcast::Receiver<OrderEvent>;
}

pub struct InMemoryEventBus {
    product_tx: broadcast::Sender<ProductEvent>,
    order_tx: broadcast::Sender<OrderEvent>,
}

impl InMemoryEventBus {
    pub fn new() -> Self {
        let (product_tx, _) = broadcast::channel(1000);
        let (order_tx, _) = broadcast::channel(1000);
        Self { product_tx, order_tx }
    }
}

impl Default for InMemoryEventBus {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl EventBus for InMemoryEventBus {
    async fn publish_product(&self, event: ProductEvent) {
        let _ = self.product_tx.send(event);
    }
    
    async fn publish_order(&self, event: OrderEvent) {
        let _ = self.order_tx.send(event);
    }
    
    fn subscribe_product(&self) -> broadcast::Receiver<ProductEvent> {
        self.product_tx.subscribe()
    }
    
    fn subscribe_order(&self) -> broadcast::Receiver<OrderEvent> {
        self.order_tx.subscribe()
    }
}