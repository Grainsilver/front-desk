use chrono::{DateTime, Duration, Utc};
use sqlx::PgPool;

use crate::catalog;
use crate::db;
use crate::error::AppError;
use crate::models::{Appointment, BookingRequest, RescheduleRequest, UpcomingAppointment};
use crate::schedule;

pub async fn book(pool: &PgPool, request: BookingRequest) -> Result<Appointment, AppError> {
    let customer_name = request.customer_name.trim();
    if customer_name.is_empty() {
        return Err(AppError::BadRequest("we need the customer's name".to_string()));
    }

    let phone = clean_phone(&request.phone)?;
    check_future(request.starts_at)?;

    let service = catalog::find_service(pool, &request.service).await?;
    let ends_at = request.starts_at + Duration::minutes(service.duration_minutes.into());
    schedule::check_open(pool, request.starts_at, ends_at).await?;

    let new = db::NewVisit {
        service_id: service.id,
        price_usd: service.price_usd,
        starts_at: request.starts_at,
        ends_at,
        booked_by: request.booked_by,
    };
    db::book(pool, customer_name, &phone, new).await.map_err(explain_booking_error)
}

pub async fn upcoming(pool: &PgPool, phone: &str) -> Result<Vec<UpcomingAppointment>, AppError> {
    let phone = clean_phone(phone)?;
    let timezone = schedule::load_timezone(pool).await?;
    let rows = db::upcoming_appointments(pool, &phone).await?;

    Ok(rows
        .into_iter()
        .map(|row| UpcomingAppointment {
            id: row.id,
            service: row.service,
            starts_at: row.starts_at.with_timezone(&timezone),
        })
        .collect())
}

pub async fn cancel(pool: &PgPool, id: i64, phone: &str) -> Result<Appointment, AppError> {
    find_owned(pool, id, phone).await?;
    db::cancel(pool, id).await?.ok_or_else(not_found)
}

pub async fn reschedule(
    pool: &PgPool,
    id: i64,
    request: RescheduleRequest,
) -> Result<Appointment, AppError> {
    let current = find_owned(pool, id, &request.phone).await?;
    check_future(request.starts_at)?;

    let length = current.ends_at - current.starts_at;
    let ends_at = request.starts_at + length;
    schedule::check_open(pool, request.starts_at, ends_at).await?;

    db::reschedule(pool, id, request.starts_at, ends_at)
        .await
        .map_err(explain_booking_error)?
        .ok_or_else(not_found)
}

async fn find_owned(pool: &PgPool, id: i64, phone: &str) -> Result<Appointment, AppError> {
    let phone = clean_phone(phone)?;
    db::find_booked(pool, id, &phone).await?.ok_or_else(not_found)
}

fn not_found() -> AppError {
    AppError::NotFound("we couldn't find that appointment".to_string())
}

fn check_future(starts_at: DateTime<Utc>) -> Result<(), AppError> {
    if starts_at <= Utc::now() {
        return Err(AppError::BadRequest("that time has already passed".to_string()));
    }

    Ok(())
}

fn explain_booking_error(error: sqlx::Error) -> AppError {
    let constraint = error.as_database_error().and_then(|e| e.constraint());

    if constraint == Some("no_double_booking") {
        AppError::Conflict("that time is already taken".to_string())
    } else {
        AppError::Database(error)
    }
}

pub fn clean_phone(phone: &str) -> Result<String, AppError> {
    let digits: String = phone.chars().filter(|c| c.is_ascii_digit()).collect();

    if digits.len() < 7 || digits.len() > 15 {
        return Err(AppError::BadRequest("that phone number doesn't look right".to_string()));
    }

    Ok(digits)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phone_keeps_only_digits() {
        assert_eq!(clean_phone("(555) 555-0101").ok(), Some("5555550101".to_string()));
    }

    #[test]
    fn short_phone_is_refused() {
        assert!(clean_phone("123").is_err());
    }
}
