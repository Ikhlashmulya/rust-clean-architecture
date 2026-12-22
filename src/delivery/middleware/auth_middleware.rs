use axum::{extract::Request, http::{header}, middleware::Next, response::Response};

use crate::{application::error::AppError, infrastructure::security::{verify_token}};

pub async fn auth_middleware(mut req: Request, next: Next) -> Result<Response, AppError> {
    let Some(auth_header) = req
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|s| s.to_str().ok()) else {
            return Err(AppError::Unauthorized("token is empty".to_string()));
        };
    
    if !auth_header.starts_with("Bearer") {
        return Err(AppError::Unauthorized("token is not valid".to_string()));
    }

    let token: Vec<&str> = auth_header.split(' ').collect();

    let claims = verify_token(token[1], "secret")?;

    req.extensions_mut().insert(claims);
    
    Ok(next.run(req).await)
}