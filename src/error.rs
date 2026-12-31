use axum::{http::StatusCode, response::{IntoResponse, Response}, Json};
use serde_json::json;

pub enum AppError {
    BadRequest(String),
    NotFound(String),
    Conflict(String),
    Busy(String),
    Database(sqlx::Error),
    Internal(String),
}

impl From<sqlx::Error> for AppError {
    fn from(error: sqlx::Error) -> Self {
        AppError::Database(error)
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            AppError::BadRequest(message) => (StatusCode::BAD_REQUEST, message),
            AppError::NotFound(message) => (StatusCode::NOT_FOUND, message),
            AppError::Conflict(message) => (StatusCode::CONFLICT, message),
            AppError::Busy(message) => (StatusCode::SERVICE_UNAVAILABLE, message),
            AppError::Database(error) => {
                tracing::error!("database error: {error}");
                hidden_error()
            }
            AppError::Internal(details) => {
                tracing::error!("internal error: {details}");
                hidden_error()
            }
        };

        tracing::warn!("{status}: {message}");
        (status, Json(json!({ "error": message }))).into_response()
    }
}

fn hidden_error() -> (StatusCode, String) {
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        "something went wrong on our side".to_string(),
    )
}