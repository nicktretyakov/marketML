use tokio::sync::Semaphore;
use std::sync::Arc;
use dashmap::DashMap;

pub struct RateLimiter {
    semaphore: Arc<Semaphore>,
}

impl RateLimiter {
    pub fn new(max_concurrent: usize) -> Self {
        Self {
            semaphore: Arc::new(Semaphore::new(max_concurrent)),
        }
    }
    
    pub async fn acquire(&self) -> tokio::sync::SemaphorePermit<'_> {
        self.semaphore.acquire().await.unwrap()
    }
}

pub struct ShardedCache<K, V> {
    cache: DashMap<K, V>,
    rate_limiter: RateLimiter,
}

impl<K, V> ShardedCache<K, V>
where
    K: std::hash::Hash + Eq + Clone + Send + Sync + 'static,
    V: Clone + Send + Sync + 'static,
{
    pub fn new(max_concurrent: usize) -> Self {
        Self {
            cache: DashMap::new(),
            rate_limiter: RateLimiter::new(max_concurrent),
        }
    }
    
    pub async fn get(&self, key: &K) -> Option<V> {
        let _permit = self.rate_limiter.acquire().await;
        self.cache.get(key).map(|v| v.clone())
    }
    
    pub async fn set(&self, key: K, value: V) {
        let _permit = self.rate_limiter.acquire().await;
        self.cache.insert(key, value);
    }
}