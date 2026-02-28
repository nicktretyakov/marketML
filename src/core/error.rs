use thiserror::Error;

#[derive(Error, Debug)]
pub enum DomainError {
    #[error("Entity not found: {0}")]
    NotFound(String),
    
    #[error("Validation failed: {0}")]
    Validation(String),
    
    #[error("Business rule violation: {0}")]
    BusinessRule(String),
    
    #[error("Infrastructure error: {0}")]
    Infrastructure(String),
    
    #[error("Concurrency error: {0}")]
    Concurrency(String),
}

pub type DomainResult<T> = Result<T, DomainError>;

pub trait ErrorHandler: Send + Sync {
    fn handle(&self, error: &DomainError) -> String;
    fn log(&self, error: &DomainError, context: &str);
}