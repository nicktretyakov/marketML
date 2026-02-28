use async_trait::async_trait;
use crate::core::error::DomainResult;

#[async_trait]
pub trait Repository<T, ID>: Send + Sync {
    async fn find_by_id(&self, id: &ID) -> DomainResult<Option<T>>;
    async fn save(&self, entity: T) -> DomainResult<T>;
    async fn delete(&self, id: &ID) -> DomainResult<()>;
}

#[async_trait]
pub trait Findable<T, Criteria>: Send + Sync {
    async fn find(&self, criteria: &Criteria) -> DomainResult<Vec<T>>;
}

#[async_trait]
pub trait EventSourced: Send + Sync {
    type Event;
    async fn apply_event(&mut self, event: Self::Event);
    async fn get_events(&self) -> Vec<Self::Event>;
    async fn clear_events(&mut self);
}