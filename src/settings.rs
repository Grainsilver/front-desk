use axum::{
    extract::{Path, State},
    http::StatusCode,
    middleware,
    routing::{get, post},
    Json, Router,
};
use chrono::{NaiveTime, Timelike};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgPool};

use crate::db;
use crate::error::AppError;
use crate::staff;

const MAX_FACTS: usize = 3000;

// What the clinic can change about itself. The receptionist reads all of this fresh
// for every message, so changes work straight away.
pub fn router(pool: PgPool) -> Router {
    Router::new()
        .route("/admin/settings", get(settings))
        .route("/admin/services", post(add_service))
        .route("/admin/services/{id}", post(change_service))
        .route("/admin/hours", post(change_hours))
        .route("/admin/facts", post(change_facts))
        .route_layer(middleware::from_fn(staff::require_admin))
        .route_layer(middleware::from_fn_with_state(pool.clone(), staff::require_staff))
        .with_state(pool)
}

#[derive(Serialize)]
struct Settings {
    services: Vec<ServiceRow>,
    hours: Vec<OpenDay>,
    facts: String,
}

#[derive(Serialize, FromRow)]
struct ServiceRow {
    id: i64,
    name: String,
    price_usd: i32,
    duration_minutes: i32,
    active: bool,
}

#[derive(Serialize, Deserialize)]
struct OpenDay {
    weekday: i32,
    opens: NaiveTime,
    closes: NaiveTime,
}

async fn settings(State(pool): State<PgPool>) -> Result<Json<Settings>, AppError> {
    let services = sqlx::query_as(
        "SELECT id, name, price_usd, duration_minutes, active
         FROM services ORDER BY active DESC, name",
    )
    .fetch_all(&pool)
    .await?;

    let hours = db::weekly_hours(&pool)
        .await?
        .into_iter()
        .map(|(weekday, opens, closes)| OpenDay { weekday, opens, closes })
        .collect();

    Ok(Json(Settings { services, hours, facts: db::facts(&pool).await? }))
}

// ---- Services ----

#[derive(Deserialize)]
struct ServiceDetails {
    name: String,
    price_usd: i32,
    duration_minutes: i32,
    #[serde(default = "yes")]
    active: bool,
}

fn yes() -> bool {
    true
}

async fn add_service(
    State(pool): State<PgPool>,
    Json(details): Json<ServiceDetails>,
) -> Result<StatusCode, AppError> {
    let name = check_service(&details)?;

    sqlx::query("INSERT INTO services (name, price_usd, duration_minutes) VALUES ($1, $2, $3)")
        .bind(name)
        .bind(details.price_usd)
        .bind(details.duration_minutes)
        .execute(&pool)
        .await
        .map_err(explain_name_clash)?;
    Ok(StatusCode::CREATED)
}

async fn change_service(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
    Json(details): Json<ServiceDetails>,
) -> Result<StatusCode, AppError> {
    let name = check_service(&details)?;

    if !details.active {
        let others: i64 =
            sqlx::query_scalar("SELECT count(*) FROM services WHERE active AND id <> $1")
                .bind(id)
                .fetch_one(&pool)
                .await?;
        if others == 0 {
            return Err(AppError::BadRequest("offer at least one service".to_string()));
        }
    }

    let saved = sqlx::query(
        "UPDATE services SET name = $2, price_usd = $3, duration_minutes = $4, active = $5
         WHERE id = $1",
    )
    .bind(id)
    .bind(name)
    .bind(details.price_usd)
    .bind(details.duration_minutes)
    .bind(details.active)
    .execute(&pool)
    .await
    .map_err(explain_name_clash)?;

    if saved.rows_affected() == 0 {
        return Err(AppError::NotFound("we couldn't find that service".to_string()));
    }
    Ok(StatusCode::NO_CONTENT)
}

// Names are kept in small letters, so "Cleaning" and "cleaning" are the same service.
fn check_service(details: &ServiceDetails) -> Result<String, AppError> {
    let name = details.name.trim().to_lowercase();

    if name.is_empty() || name.len() > 30 {
        return Err(AppError::BadRequest("the name must be 1 to 30 characters".to_string()));
    }
    if !(0..=100_000).contains(&details.price_usd) {
        return Err(AppError::BadRequest("the price must be $0 to $100,000".to_string()));
    }
    if !(5..=480).contains(&details.duration_minutes) {
        return Err(AppError::BadRequest("the length must be 5 to 480 minutes".to_string()));
    }
    Ok(name)
}

fn explain_name_clash(error: sqlx::Error) -> AppError {
    match error.as_database_error() {
        Some(problem) if problem.is_unique_violation() => {
            AppError::Conflict("there is already a service with that name".to_string())
        }
        _ => AppError::Database(error),
    }
}

// ---- Opening hours ----

#[derive(Deserialize)]
struct NewHours {
    days: Vec<OpenDay>,
}

#[derive(Serialize)]
struct HoursSaved {
    // Visits already booked for a time that is now closed. They are kept.
    visits_outside: i64,
}

async fn change_hours(
    State(pool): State<PgPool>,
    Json(request): Json<NewHours>,
) -> Result<Json<HoursSaved>, AppError> {
    check_hours(&request.days)?;

    // All seven days change together, or none do.
    let mut tx = pool.begin().await?;
    sqlx::query("DELETE FROM opening_hours").execute(&mut *tx).await?;
    for day in &request.days {
        sqlx::query("INSERT INTO opening_hours (weekday, opens, closes) VALUES ($1, $2, $3)")
            .bind(day.weekday)
            .bind(day.opens)
            .bind(day.closes)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;

    let visits_outside = sqlx::query_scalar(
        "SELECT count(*) FROM (
             SELECT starts_at AT TIME ZONE b.timezone AS starts, ends_at AT TIME ZONE b.timezone AS ends
             FROM appointments, business b
             WHERE status = 'booked' AND starts_at > now()
         ) v
         WHERE NOT EXISTS (
             SELECT 1 FROM opening_hours h
             WHERE h.weekday = extract(isodow FROM v.starts)
               AND v.starts::time >= h.opens AND v.ends::time <= h.closes
         )",
    )
    .fetch_one(&pool)
    .await?;

    Ok(Json(HoursSaved { visits_outside }))
}

fn check_hours(days: &[OpenDay]) -> Result<(), AppError> {
    let problem = |message: &str| Err(AppError::BadRequest(message.to_string()));

    for (index, day) in days.iter().enumerate() {
        if !(1..=7).contains(&day.weekday) {
            return problem("the days must be 1 to 7");
        }
        if days[..index].iter().any(|earlier| earlier.weekday == day.weekday) {
            return problem("each day can only be listed once");
        }
        if day.closes <= day.opens {
            return problem("closing time must be after opening time");
        }
        if [day.opens, day.closes].iter().any(|t| t.minute() % 30 != 0 || t.second() != 0) {
            return problem("use times on the hour or half hour");
        }
    }
    Ok(())
}

// ---- What the receptionist should know ----

#[derive(Deserialize)]
struct NewFacts {
    facts: String,
}

async fn change_facts(
    State(pool): State<PgPool>,
    Json(request): Json<NewFacts>,
) -> Result<StatusCode, AppError> {
    let facts = request.facts.trim();

    if facts.chars().count() > MAX_FACTS {
        return Err(AppError::BadRequest(format!("keep it under {MAX_FACTS} characters")));
    }

    sqlx::query("UPDATE business SET facts = $1").bind(facts).execute(&pool).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(weekday: i32, opens: &str, closes: &str) -> OpenDay {
        OpenDay { weekday, opens: opens.parse().unwrap(), closes: closes.parse().unwrap() }
    }

    #[test]
    fn sensible_hours_are_accepted() {
        assert!(check_hours(&[day(1, "09:00:00", "17:30:00"), day(6, "09:00:00", "13:00:00")]).is_ok());
        assert!(check_hours(&[]).is_ok());
    }

    #[test]
    fn impossible_hours_are_refused() {
        assert!(check_hours(&[day(1, "17:00:00", "09:00:00")]).is_err());
        assert!(check_hours(&[day(1, "09:10:00", "17:00:00")]).is_err());
        assert!(check_hours(&[day(8, "09:00:00", "17:00:00")]).is_err());
        assert!(check_hours(&[day(1, "09:00:00", "12:00:00"), day(1, "13:00:00", "17:00:00")]).is_err());
    }
}
