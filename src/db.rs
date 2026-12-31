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

pub async fn upcoming_appointments(
    pool: &PgPool,
    phone: &str,
) -> Result<Vec<crate::models::UpcomingRow>, sqlx::Error> {
    sqlx::query_as(
        "SELECT a.id, s.name AS service, a.starts_at
         FROM appointments a
         JOIN customers c ON c.id = a.customer_id
         JOIN services s ON s.id = a.service_id
         WHERE c.phone = $1 AND a.status = 'booked' AND a.starts_at > now()
         ORDER BY a.starts_at",
    )
    .bind(phone)
    .fetch_all(pool)
    .await
}

pub async fn find_booked(
    pool: &PgPool,
    id: i64,
    phone: &str,
) -> Result<Option<Appointment>, sqlx::Error> {
    sqlx::query_as(
        "SELECT a.id, a.starts_at, a.ends_at, a.status
         FROM appointments a
         JOIN customers c ON c.id = a.customer_id
         WHERE a.id = $1 AND c.phone = $2
           AND a.status = 'booked' AND a.starts_at > now()",
    )
    .bind(id)
    .bind(phone)
    .fetch_optional(pool)
    .await
}

pub async fn cancel(
    pool: &PgPool,
    id: i64,
) -> Result<Option<Appointment>, sqlx::Error> {
    sqlx::query_as(
        "UPDATE appointments SET status = 'cancelled'
         WHERE id = $1 AND status = 'booked'
         RETURNING id, starts_at, ends_at, status",
    )
    .bind(id)
    .fetch_optional(pool)
    .await
}

pub async fn reschedule(
    pool: &PgPool,
    id: i64,
    starts_at: DateTime<Utc>,
    ends_at: DateTime<Utc>,
) -> Result<Option<Appointment>, sqlx::Error> {
    sqlx::query_as(
        "UPDATE appointments SET starts_at = $2, ends_at = $3
         WHERE id = $1 AND status = 'booked'
         RETURNING id, starts_at, ends_at, status",
    )
    .bind(id)
    .bind(starts_at)
    .bind(ends_at)
    .fetch_optional(pool)
    .await
}

pub async fn weekly_hours(
    pool: &PgPool,
) -> Result<Vec<(i32, chrono::NaiveTime, chrono::NaiveTime)>, sqlx::Error> {
    sqlx::query_as("SELECT weekday, opens, closes FROM opening_hours ORDER BY weekday")
        .fetch_all(pool)
        .await
}

pub async fn start_conversation(pool: &PgPool) -> Result<String, sqlx::Error> {
    sqlx::query_scalar("INSERT INTO conversations DEFAULT VALUES RETURNING id")
        .fetch_one(pool)
        .await
}

pub async fn conversation_exists(pool: &PgPool, id: &str) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM conversations WHERE id = $1)")
        .bind(id)
        .fetch_one(pool)
        .await
}

pub async fn recent_messages(
    pool: &PgPool,
    conversation_id: &str,
) -> Result<Vec<(String, String)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT speaker, body FROM (
             SELECT id, speaker, body FROM messages
             WHERE conversation_id = $1 ORDER BY id DESC LIMIT 20
         ) AS latest ORDER BY id",
    )
    .bind(conversation_id)
    .fetch_all(pool)
    .await
}

pub async fn save_exchange(
    pool: &PgPool,
    conversation_id: &str,
    message: &str,
    reply: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO messages (conversation_id, speaker, body)
         VALUES ($1, 'caller', $2), ($1, 'receptionist', $3)",
    )
    .bind(conversation_id)
    .bind(message)
    .bind(reply)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn already_booked(
    pool: &PgPool,
    phone: &str,
    service: &str,
    starts_at: DateTime<Utc>,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS (
             SELECT 1 FROM appointments a
             JOIN customers c ON c.id = a.customer_id
             JOIN services s ON s.id = a.service_id
             WHERE c.phone = regexp_replace($1, '[^0-9]', '', 'g')
               AND s.name = lower(trim($2))
               AND a.starts_at = $3 AND a.status = 'booked'
         )",
    )
    .bind(phone)
    .bind(service)
    .bind(starts_at)
    .fetch_one(pool)
    .await
}

#[derive(sqlx::FromRow)]
pub struct PendingBooking {
    pub service: String,
    pub customer_name: String,
    pub phone: String,
    pub starts_at: DateTime<Utc>,
    pub turn: i64,
}

// How many messages are saved so far. It goes up each time the caller gets a reply.
pub async fn current_turn(pool: &PgPool, conversation_id: &str) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("SELECT count(*) FROM messages WHERE conversation_id = $1")
        .bind(conversation_id)
        .fetch_one(pool)
        .await
}

pub async fn save_pending(
    pool: &PgPool,
    conversation_id: &str,
    booking: &PendingBooking,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO pending_bookings
             (conversation_id, service, customer_name, phone, starts_at, turn)
         VALUES ($1, $2, $3, $4, $5, $6)
         ON CONFLICT (conversation_id) DO UPDATE SET
             service = EXCLUDED.service,
             customer_name = EXCLUDED.customer_name,
             phone = EXCLUDED.phone,
             starts_at = EXCLUDED.starts_at,
             turn = EXCLUDED.turn",
    )
    .bind(conversation_id)
    .bind(&booking.service)
    .bind(&booking.customer_name)
    .bind(&booking.phone)
    .bind(booking.starts_at)
    .bind(booking.turn)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn load_pending(
    pool: &PgPool,
    conversation_id: &str,
) -> Result<Option<PendingBooking>, sqlx::Error> {
    sqlx::query_as(
        "SELECT service, customer_name, phone, starts_at, turn
         FROM pending_bookings WHERE conversation_id = $1",
    )
    .bind(conversation_id)
    .fetch_optional(pool)
    .await
}