use axum::{
    middleware::Next,
    http::{Request, StatusCode},
    response::Response,
};
use axum::body::Body;

pub async fn auth_middleware(
    req: Request<Body>,
    next: Next,
) -> Result<Response, StatusCode> {
    let auth_header = req.headers().get("Authorization");
    
    if auth_header.is_none() {
        return Err(StatusCode::UNAUTHORIZED);
    }
    
    Ok(next.run(req).await)
}

pub struct AuthenticatedUser(pub String);