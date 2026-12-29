use axum::{extract::{Path, State}, routing::get, Json, Router};
use sqlx::PgPool;

use crate::catalog;
use crate::db;
use crate::error::AppError;
use crate::models::{Health, Service};

pub fn router(pool: PgPool) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/hello", get(hello))
        .route("/services/{name}", get(get_service))
        .with_state(pool)
}

async fn health(State(pool): State<PgPool>) -> Result<Json<Health>, AppError> {
    db::ping(&pool).await?;

    Ok(Json(Health {
        status: "ok".to_string(),
        service: "front-desk".to_string(),
        database: "connected".to_string(),
    }))
}

async fn hello() -> &'static str {
    "Hello, thanks for calling!"
}

async fn get_service(Path(name): Path<String>) -> Result<Json<Service>, AppError> {
    let service = catalog::find_service(&name)?;
    Ok(Json(service))
}
