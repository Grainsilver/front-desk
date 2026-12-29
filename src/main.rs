mod catalog;
mod config;
mod error;
mod models;
mod routes;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let config = config::Config::load();
    tracing::info!("starting front desk for {}", config.business_name);

    let app = routes::router();

    let listener = tokio::net::TcpListener::bind(("127.0.0.1", config.port))
        .await
        .expect("that port is already in use");

    tracing::info!("listening on http://127.0.0.1:{}", config.port);
    axum::serve(listener, app).await.expect("server stopped");
}