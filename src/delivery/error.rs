use axum::{Json, http::StatusCode, response::IntoResponse};

use crate::{application::error::AppError, delivery};

impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        let (status, message) = match self {
            AppError::Database(err) => (StatusCode::INTERNAL_SERVER_ERROR, err.to_string()),
            AppError::Internal => (StatusCode::INTERNAL_SERVER_ERROR, "internal server error".to_string()),
            AppError::NotFound(err) => (StatusCode::NOT_FOUND, err),
            AppError::BadRequest(err) => (StatusCode::BAD_REQUEST, err),
            AppError::Unauthorized(err) => (StatusCode::UNAUTHORIZED, err),
        };

        let body = delivery::dto::ErrorResponse{ error: message };

        (status, Json(body)).into_response()
    }
}