use chrono::{Duration, Utc};
use sqlx::PgPool;

use crate::catalog;
use crate::db;
use crate::error::AppError;
use crate::models::{Appointment, BookingRequest};

pub async fn book(pool: &PgPool, request: BookingRequest) -> Result<Appointment, AppError> {
    let customer_name = request.customer_name.trim();
    if customer_name.is_empty() {
        return Err(AppError::BadRequest("we need the customer's name".to_string()));
    }

    let phone = clean_phone(&request.phone)?;

    if request.starts_at <= Utc::now() {
        return Err(AppError::BadRequest("that time has already passed".to_string()));
    }

    let service = catalog::find_service(pool, &request.service).await?;
    let ends_at = request.starts_at + Duration::minutes(service.duration_minutes.into());
    crate::schedule::check_open(pool, request.starts_at, ends_at).await?;

    db::book(pool, customer_name, &phone, service.id, request.starts_at, ends_at)
        .await
        .map_err(explain_booking_error)
}

fn explain_booking_error(error: sqlx::Error) -> AppError {
    let constraint = error.as_database_error().and_then(|e| e.constraint());

    if constraint == Some("no_double_booking") {
        AppError::Conflict("that time is already taken".to_string())
    } else {
        AppError::Database(error)
    }
}

fn clean_phone(phone: &str) -> Result<String, AppError> {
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