use axum::{Json, http::StatusCode, response::IntoResponse};

use crate::{application::error::AppError, delivery};

impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        let (status, message) = match self {
            AppError::Database(err) => {
                tracing::error!(error = ?err, "database error");
                (StatusCode::INTERNAL_SERVER_ERROR, "internal server error".to_string())
            },
            AppError::Internal(err) => {
                tracing::error!(error = ?err, "internal server error");
                (StatusCode::INTERNAL_SERVER_ERROR, "internal server error".to_string())
            },
            AppError::NotFound(err) => {
                tracing::warn!(error = ?err, "resource not found");
                (StatusCode::NOT_FOUND, err)
            },
            AppError::BadRequest(err) => {
                tracing::warn!(error = ?err, "bad request");
                (StatusCode::BAD_REQUEST, err)
            },
            AppError::Unauthorized(err) => {
                tracing::warn!(error = ?err, "unauthorized");
                (StatusCode::UNAUTHORIZED, err)
            },
        };

        let body = delivery::dto::ErrorResponse{ error: message };

        (status, Json(body)).into_response()
    }
}