use axum::{http::StatusCode, response::IntoResponse};

pub enum AppError {
    Database(sqlx::Error),
    Internal(String),
    NotFound(String),
    BadRequest(String),
    Unauthorized(String)
}

impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        let (status, message) = match self {
            AppError::Database(err) => (StatusCode::INTERNAL_SERVER_ERROR, err.to_string()),
            AppError::Internal(_) => (StatusCode::INTERNAL_SERVER_ERROR, "internal server error".to_string()),
            AppError::NotFound(err) => (StatusCode::NOT_FOUND, err),
            AppError::BadRequest(err) => (StatusCode::BAD_REQUEST, err),
            AppError::Unauthorized(err) => (StatusCode::UNAUTHORIZED, err),
        };

        (status, message).into_response()
    }
}