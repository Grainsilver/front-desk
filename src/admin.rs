use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    middleware,
    routing::{get, post},
    Extension, Json, Router,
};
use chrono::{Days, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgPool};

use crate::error::AppError;
use crate::schedule;
use crate::staff::{self, StaffMember};

// The owner's screens. The staff check runs first, then the admin check.
pub fn router(pool: PgPool) -> Router {
    Router::new()
        .route("/admin/overview", get(overview))
        .route("/admin/staff", get(list_staff).post(add_staff))
        .route("/admin/staff/{id}", post(change_staff))
        .route("/admin/staff/{id}/password", post(reset_password))
        .route_layer(middleware::from_fn(staff::require_admin))
        .route_layer(middleware::from_fn_with_state(pool.clone(), staff::require_staff))
        .with_state(pool)
}

// ---- Overview: is the receptionist earning its keep? ----

#[derive(Deserialize)]
struct OverviewQuery {
    days: Option<u64>,
}

#[derive(Serialize)]
struct Overview {
    days: u64,
    chats: i64,
    chats_while_closed: i64,
    visits_by_receptionist: i64,
    waiting_for_call: i64,
    by_day: Vec<DayCount>,
    services: Vec<ServiceCount>,
    leads: Vec<LeadCount>,
}

#[derive(Serialize, FromRow)]
struct DayCount {
    date: NaiveDate,
    chats: i64,
    visits: i64,
}

#[derive(Serialize, FromRow)]
struct ServiceCount {
    name: String,
    visits: i64,
    value_usd: i64,
}

#[derive(Serialize, FromRow)]
struct LeadCount {
    status: String,
    people: i64,
}

async fn overview(
    State(pool): State<PgPool>,
    Query(query): Query<OverviewQuery>,
) -> Result<Json<Overview>, AppError> {
    let days = if query.days == Some(30) { 30 } else { 7 };
    let timezone = schedule::load_timezone(&pool).await?;
    let today = Utc::now().with_timezone(&timezone).date_naive();
    let first = today
        .checked_sub_days(Days::new(days - 1))
        .ok_or_else(|| AppError::Internal("the calendar ran out".to_string()))?;

    // "Visits" are the ones booked in this period and not cancelled since.
    let by_day: Vec<DayCount> = sqlx::query_as(
        "SELECT day::date AS date,
                (SELECT count(*) FROM conversations c
                 WHERE (started_at AT TIME ZONE $3)::date = day::date
                   AND EXISTS (SELECT 1 FROM messages m WHERE m.conversation_id = c.id AND m.speaker = 'caller')) AS chats,
                (SELECT count(*) FROM appointments
                 WHERE status = 'booked' AND (created_at AT TIME ZONE $3)::date = day::date) AS visits
         FROM generate_series($1::timestamp, $2::timestamp, interval '1 day') AS day
         ORDER BY day",
    )
    .bind(first)
    .bind(today)
    .bind(timezone.name())
    .fetch_all(&pool)
    .await?;

    let chats_while_closed = sqlx::query_scalar(
        "SELECT count(*) FROM (
             SELECT started_at AT TIME ZONE $2 AS local FROM conversations
             WHERE EXISTS (SELECT 1 FROM messages m WHERE m.conversation_id = conversations.id
                             AND m.speaker = 'caller')
         ) c
         WHERE c.local::date >= $1 AND NOT EXISTS (
             SELECT 1 FROM opening_hours h
             WHERE h.weekday = extract(isodow FROM c.local)
               AND c.local::time >= h.opens AND c.local::time < h.closes
         )",
    )
    .bind(first)
    .bind(timezone.name())
    .fetch_one(&pool)
    .await?;

    let visits_by_receptionist = sqlx::query_scalar(
        "SELECT count(*) FROM appointments
         WHERE status = 'booked' AND booked_by IS NULL
           AND (created_at AT TIME ZONE $2)::date >= $1",
    )
    .bind(first)
    .bind(timezone.name())
    .fetch_one(&pool)
    .await?;

    let services = sqlx::query_as(
        "SELECT s.name, count(a.id) AS visits, coalesce(sum(a.price_usd), 0) AS value_usd
         FROM services s
         LEFT JOIN appointments a ON a.service_id = s.id AND a.status = 'booked'
              AND (a.created_at AT TIME ZONE $2)::date >= $1
         GROUP BY s.id HAVING s.active OR count(a.id) > 0
         ORDER BY visits DESC, s.name",
    )
    .bind(first)
    .bind(timezone.name())
    .fetch_all(&pool)
    .await?;

    let leads = sqlx::query_as(
        "SELECT status, count(*) AS people FROM leads
         WHERE (created_at AT TIME ZONE $2)::date >= $1 GROUP BY status",
    )
    .bind(first)
    .bind(timezone.name())
    .fetch_all(&pool)
    .await?;

    let waiting_for_call = sqlx::query_scalar("SELECT count(*) FROM handoffs WHERE status = 'open'")
        .fetch_one(&pool)
        .await?;

    Ok(Json(Overview {
        days,
        chats: by_day.iter().map(|day| day.chats).sum(),
        chats_while_closed,
        visits_by_receptionist,
        waiting_for_call,
        by_day,
        services,
        leads,
    }))
}

// ---- Team ----

#[derive(Serialize, FromRow)]
struct TeamMember {
    id: i64,
    full_name: String,
    email: String,
    role: String,
    active: bool,
}

#[derive(Deserialize)]
struct NewStaff {
    full_name: String,
    email: String,
    role: String,
    password: String,
}

#[derive(Deserialize)]
struct StaffChange {
    role: String,
    active: bool,
}

#[derive(Deserialize)]
struct NewPassword {
    password: String,
}

async fn list_staff(State(pool): State<PgPool>) -> Result<Json<Vec<TeamMember>>, AppError> {
    let team = sqlx::query_as(
        "SELECT id, full_name, email, role, active FROM staff ORDER BY active DESC, full_name",
    )
    .fetch_all(&pool)
    .await?;
    Ok(Json(team))
}

async fn add_staff(
    State(pool): State<PgPool>,
    Json(person): Json<NewStaff>,
) -> Result<StatusCode, AppError> {
    let full_name = person.full_name.trim();
    let email = person.email.trim().to_lowercase();

    if full_name.is_empty() || !email.contains('@') {
        return Err(AppError::BadRequest("a name and an email are needed".to_string()));
    }
    check_role(&person.role)?;
    let hash = staff::new_password_hash(person.password).await?;

    let added = sqlx::query(
        "INSERT INTO staff (full_name, email, password_hash, role) VALUES ($1, $2, $3, $4)
         ON CONFLICT (email) DO NOTHING",
    )
    .bind(full_name)
    .bind(&email)
    .bind(hash)
    .bind(&person.role)
    .execute(&pool)
    .await?;

    if added.rows_affected() == 0 {
        return Err(AppError::Conflict("someone already uses that email".to_string()));
    }
    Ok(StatusCode::CREATED)
}

async fn change_staff(
    State(pool): State<PgPool>,
    Extension(me): Extension<StaffMember>,
    Path(id): Path<i64>,
    Json(change): Json<StaffChange>,
) -> Result<StatusCode, AppError> {
    check_role(&change.role)?;

    // This also means there is always at least one admin left.
    if id == me.id {
        return Err(AppError::BadRequest("you can't change your own access".to_string()));
    }

    let saved = sqlx::query("UPDATE staff SET role = $2, active = $3 WHERE id = $1")
        .bind(id)
        .bind(&change.role)
        .bind(change.active)
        .execute(&pool)
        .await?;
    found(saved.rows_affected())?;

    if !change.active {
        log_out_everywhere(&pool, id).await?;
    }
    Ok(StatusCode::NO_CONTENT)
}

async fn reset_password(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
    Json(request): Json<NewPassword>,
) -> Result<StatusCode, AppError> {
    let hash = staff::new_password_hash(request.password).await?;

    let saved = sqlx::query(
        "UPDATE staff SET password_hash = $2, failed_logins = 0, locked_until = NULL WHERE id = $1",
    )
    .bind(id)
    .bind(hash)
    .execute(&pool)
    .await?;
    found(saved.rows_affected())?;

    log_out_everywhere(&pool, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn log_out_everywhere(pool: &PgPool, id: i64) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM staff_sessions WHERE staff_id = $1").bind(id).execute(pool).await?;
    Ok(())
}

fn check_role(role: &str) -> Result<(), AppError> {
    match role {
        "admin" | "staff" => Ok(()),
        _ => Err(AppError::BadRequest("the role must be admin or staff".to_string())),
    }
}

fn found(rows: u64) -> Result<(), AppError> {
    match rows {
        0 => Err(AppError::NotFound("we couldn't find that person".to_string())),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn made_up_roles_are_refused() {
        assert!(check_role("admin").is_ok());
        assert!(check_role("staff").is_ok());
        assert!(check_role("superuser").is_err());
    }
}
