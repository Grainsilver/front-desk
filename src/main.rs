mod actions;
mod admin;
mod agent_db;
mod appointments;
mod catalog;
mod chat;
mod checks;
mod config;
mod db;
mod diary;
mod documents;
mod ears;
mod error;
mod gemini;
mod leads;
mod library;
mod live;
mod models;
mod office;
mod reader;
mod requests;
mod routes;
mod schedule;
mod settings;
mod staff;
mod tools;
mod voice;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let config = config::Config::load();
    tracing::info!("starting front desk for {}", config.business_name);

    let pool = db::connect(&config.database_url).await;
    tracing::info!("connected to the database");

    db::migrate(&pool).await;
    tracing::info!("database tables are up to date");

    // "cargo run -- add-staff" adds a login and stops, instead of starting the server.
    if std::env::args().nth(1).as_deref() == Some("add-staff") {
        staff::add_from_terminal(&pool).await;
        return;
    }

    documents::tidy_up(&pool).await.expect("could not tidy up the documents");

    let agent = chat::Agent {
        pool: pool.clone(),
        gemini: gemini::Gemini::new(
            config.gemini_api_key.clone(),
            vec![config.gemini_model, config.gemini_backup_model],
        ),
        business_name: config.business_name,
    };

    let phone = voice::Phone::new(
        agent.clone(),
        config.gemini_api_key,
        config.voice_model,
        config.web_origin,
    );

    let app = routes::router(pool.clone())
        .merge(voice::router(phone))
        .merge(documents::router(agent.clone()))
        .merge(chat::router(agent))
        .merge(staff::router(pool.clone()))
        .merge(office::router(pool.clone()))
        .merge(requests::router(pool.clone()))
        .merge(leads::router(pool.clone()))
        .merge(diary::router(pool.clone()))
        .merge(settings::router(pool.clone()))
        .merge(admin::router(pool));

    let listener = tokio::net::TcpListener::bind(("127.0.0.1", config.port))
        .await
        .expect("that port is already in use");

    tracing::info!("listening on http://127.0.0.1:{}", config.port);
    axum::serve(listener, app).await.expect("server stopped");
}
