use axum::{extract::Path, routing::get, Json, Router};
use error::AppError;
use serde::Serialize;

mod config;
mod error;

#[derive(Serialize)]
struct Health {
    status: String,
    service: String,
}

#[derive(Serialize)]
struct Service {
    name: String,
    price_usd: u32,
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
    let name = name.trim().to_lowercase();   // ← add this line

    if name.len() > 30 {
        return Err(AppError::BadRequest("service name is too long".to_string()));
    }

    let price_usd = match name.as_str() {
        "checkup" => 60,
        "cleaning" => 90,
        "whitening" => 250,
        _ => return Err(AppError::NotFound(format!("we don't offer '{name}'"))),
    };

    Ok(Json(Service { name, price_usd }))
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let config = config::Config::load();
    tracing::info!("starting front desk for {}", config.business_name);

    let app = Router::new()
    .route("/health", get(health))
    .route("/hello", get(hello))
    .route("/services/{name}", get(get_service));

    let listener = tokio::net::TcpListener::bind(("127.0.0.1", config.port))
        .await
        .expect("that port is already in use");

    tracing::info!("listening on http://127.0.0.1:{}", config.port);
    axum::serve(listener, app).await.expect("server stopped");
}