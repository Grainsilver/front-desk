use axum::{extract::Path, routing::get, Json, Router};

use crate::catalog;
use crate::error::AppError;
use crate::models::{Health, Service};

pub fn router() -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/hello", get(hello))
        .route("/services/{name}", get(get_service))
}

async fn health() -> Json<Health> {
    tracing::info!("someone checked my health");
    Json(Health {
        status: "ok".to_string(),
        service: "front-desk".to_string(),
    })
}

async fn hello() -> &'static str {
    "Hello, thanks for calling!"
}

async fn get_service(Path(name): Path<String>) -> Result<Json<Service>, AppError> {
    let service = catalog::find_service(&name)?;
    Ok(Json(service))
}