use std::time::Duration;

use chrono::{DateTime, Utc};
use sqlx::{postgres::PgPoolOptions, PgPool};

use crate::models::{Appointment, Service};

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
    sqlx::query_as("SELECT id, name, price_usd, duration_minutes FROM services ORDER BY name")
        .fetch_all(pool)
        .await
}

pub async fn find_service(pool: &PgPool, name: &str) -> Result<Option<Service>, sqlx::Error> {
    sqlx::query_as("SELECT id, name, price_usd, duration_minutes FROM services WHERE name = $1")
        .bind(name)
        .fetch_optional(pool)
        .await
}

pub async fn book(
    pool: &PgPool,
    customer_name: &str,
    phone: &str,
    service_id: i64,
    starts_at: DateTime<Utc>,
    ends_at: DateTime<Utc>,
) -> Result<Appointment, sqlx::Error> {
    let mut tx = pool.begin().await?;

    let customer_id: i64 = sqlx::query_scalar(
        "INSERT INTO customers (full_name, phone) VALUES ($1, $2)
         ON CONFLICT (phone) DO UPDATE SET phone = EXCLUDED.phone
         RETURNING id",
    )
    .bind(customer_name)
    .bind(phone)
    .fetch_one(&mut *tx)
    .await?;

    let appointment = sqlx::query_as(
        "INSERT INTO appointments (customer_id, service_id, starts_at, ends_at)
         VALUES ($1, $2, $3, $4)
         RETURNING id, starts_at, ends_at, status",
    )
    .bind(customer_id)
    .bind(service_id)
    .bind(starts_at)
    .bind(ends_at)
    .fetch_one(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(appointment)
}

pub async fn timezone(pool: &PgPool) -> Result<String, sqlx::Error> {
    sqlx::query_scalar("SELECT timezone FROM business")
        .fetch_one(pool)
        .await
}

pub async fn opening_hours(
    pool: &PgPool,
    weekday: i32,
) -> Result<Option<crate::models::OpeningHours>, sqlx::Error> {
    sqlx::query_as("SELECT opens, closes FROM opening_hours WHERE weekday = $1")
        .bind(weekday)
        .fetch_optional(pool)
        .await
}

pub async fn busy_times(
    pool: &PgPool,
    after: DateTime<Utc>,
) -> Result<Vec<crate::models::BusyTime>, sqlx::Error> {
    sqlx::query_as(
        "SELECT starts_at, ends_at FROM appointments
         WHERE status = 'booked' AND ends_at > $1",
    )
    .bind(after)
    .fetch_all(pool)
    .await
}