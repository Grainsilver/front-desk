use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Serialize)]
pub struct Health {
    pub status: String,
    pub service: String,
    pub database: String,
}

#[derive(Serialize, FromRow)]
pub struct Service {
    pub id: i64,
    pub name: String,
    pub price_usd: i32,
    pub duration_minutes: i32,
}

#[derive(Deserialize)]
pub struct BookingRequest {
    pub service: String,
    pub customer_name: String,
    pub phone: String,
    pub starts_at: DateTime<Utc>,
    // Set by the server when staff book. It can't be sent in a request.
    #[serde(skip)]
    pub booked_by: Option<i64>,
}

#[derive(Serialize, FromRow)]
pub struct Appointment {
    pub id: i64,
    pub starts_at: DateTime<Utc>,
    pub ends_at: DateTime<Utc>,
    pub status: String,
}

#[derive(FromRow)]
pub struct OpeningHours {
    pub opens: chrono::NaiveTime,
    pub closes: chrono::NaiveTime,
}

#[derive(FromRow)]
pub struct BusyTime {
    pub starts_at: DateTime<Utc>,
    pub ends_at: DateTime<Utc>,
}

#[derive(Deserialize)]
pub struct AvailabilityQuery {
    pub service: String,
    pub date: chrono::NaiveDate,
}

#[derive(Serialize)]
pub struct Availability {
    pub service: String,
    pub date: chrono::NaiveDate,
    pub slots: Vec<DateTime<chrono_tz::Tz>>,
}

#[derive(Deserialize)]
pub struct CallerRequest {
    pub phone: String,
}

#[derive(Deserialize)]
pub struct RescheduleRequest {
    pub phone: String,
    pub starts_at: DateTime<Utc>,
}

#[derive(FromRow)]
pub struct UpcomingRow {
    pub id: i64,
    pub service: String,
    pub starts_at: DateTime<Utc>,
}

#[derive(Serialize)]
pub struct UpcomingAppointment {
    pub id: i64,
    pub service: String,
    pub starts_at: DateTime<chrono_tz::Tz>,
}
