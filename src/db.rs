use std::time::Duration;

use sqlx::{postgres::PgPoolOptions, PgPool};

use crate::models::Service;

pub async fn connect(database_url: &str) -> PgPool {
    PgPoolOptions::new()
        .max_connections(5)
        .acquire_timeout(Duration::from_secs(10))
        .connect(database_url)
        .await
        .expect("could not connect to the database")
}

pub async fn migrate(pool: &PgPool) {
    sqlx::migrate!()
        .run(pool)
        .await
        .expect("could not update the database tables");
}

pub async fn ping(pool: &PgPool) -> Result<(), sqlx::Error> {
    sqlx::query("SELECT 1").execute(pool).await?;
    Ok(())
}

pub async fn list_services(pool: &PgPool) -> Result<Vec<Service>, sqlx::Error> {
    sqlx::query_as("SELECT name, price_usd, duration_minutes FROM services ORDER BY name")
        .fetch_all(pool)
        .await
}

pub async fn find_service(pool: &PgPool, name: &str) -> Result<Option<Service>, sqlx::Error> {
    sqlx::query_as("SELECT name, price_usd, duration_minutes FROM services WHERE name = $1")
        .bind(name)
        .fetch_optional(pool)
        .await
}