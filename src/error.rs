use axum::{http::StatusCode, response::{IntoResponse, Response}, Json};
use serde_json::json;

pub enum AppError {
    BadRequest(String),
    Unauthorized(String),
    Forbidden(String),
    NotFound(String),
    Conflict(String),
    Busy(String),
    Database(sqlx::Error),
    Internal(String),
}

impl AppError {
    // Logs private details, and returns only what a caller may see.
    pub fn explain(self) -> (StatusCode, String) {
        let hidden = "something went wrong on our side".to_string();

        match self {
            AppError::BadRequest(message) => (StatusCode::BAD_REQUEST, message),
            AppError::Unauthorized(message) => (StatusCode::UNAUTHORIZED, message),
            AppError::Forbidden(message) => (StatusCode::FORBIDDEN, message),
            AppError::NotFound(message) => (StatusCode::NOT_FOUND, message),
            AppError::Conflict(message) => (StatusCode::CONFLICT, message),
            AppError::Busy(message) => (StatusCode::SERVICE_UNAVAILABLE, message),
            AppError::Database(error) => {
                tracing::error!("database error: {error}");
                (StatusCode::INTERNAL_SERVER_ERROR, hidden)
            }
            AppError::Internal(details) => {
                tracing::error!("internal error: {details}");
                (StatusCode::INTERNAL_SERVER_ERROR, hidden)
            }
        }
    }
}

impl From<sqlx::Error> for AppError {
    fn from(error: sqlx::Error) -> Self {
        AppError::Database(error)
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = self.explain();
        tracing::warn!("{status}: {message}");
        (status, Json(json!({ "error": message }))).into_response()
    }
}
