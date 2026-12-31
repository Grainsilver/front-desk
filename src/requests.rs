use axum::{
    extract::{Path, State},
    http::StatusCode,
    middleware,
    routing::{get, post},
    Extension, Json, Router,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgPool};

use crate::db;
use crate::error::AppError;
use crate::staff::{self, StaffMember};

// Customers who need a person, and who on the team looks after each one.
pub fn router(pool: PgPool) -> Router {
    let admin = Router::new()
        .route("/admin/jobs", get(list_jobs).post(add_job))
        .route("/admin/jobs/{id}", post(change_job).delete(remove_job))
        .route("/admin/requests/{id}/assign", post(assign))
        .route_layer(middleware::from_fn(staff::require_admin));

    Router::new()
        .route("/office/requests", get(list))
        .route("/office/requests/{id}/close", post(close))
        .merge(admin)
        .route_layer(middleware::from_fn_with_state(pool.clone(), staff::require_staff))
        .with_state(pool)
}

// ---- Giving each request to someone ----

// The AI only picks the job. This picks the person: someone who does that job, is not away,
// and has the fewest open requests. If two are equal, it's whoever has waited longest for one.
const PICK_SOMEONE: &str = "
    UPDATE handoffs SET assigned_at = now(), assigned_to = (
        SELECT s.id FROM staff s JOIN staff_jobs j ON j.staff_id = s.id
        WHERE j.job_id = handoffs.job_id AND s.active AND NOT s.away
        ORDER BY (SELECT count(*) FROM handoffs h WHERE h.assigned_to = s.id AND h.status = 'open'),
                 (SELECT max(h.assigned_at) FROM handoffs h WHERE h.assigned_to = s.id) NULLS FIRST,
                 s.id
        LIMIT 1
    )
    WHERE id = $1";

// Makes sure no open request sits with someone who can't do it, then gives out what is waiting.
// Runs after every new request, and whenever the team or its jobs change.
pub async fn hand_out(pool: &PgPool) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;

    // One at a time, or two requests arriving together could both go to the same person.
    sqlx::query("SELECT pg_advisory_xact_lock(1713)").execute(&mut *tx).await?;

    sqlx::query(
        "UPDATE handoffs SET assigned_to = NULL FROM staff s
         WHERE s.id = assigned_to AND status = 'open' AND (s.away OR NOT s.active)",
    )
    .execute(&mut *tx)
    .await?;

    let waiting: Vec<i64> = sqlx::query_scalar(
        "SELECT id FROM handoffs
         WHERE status = 'open' AND assigned_to IS NULL AND job_id IS NOT NULL ORDER BY id",
    )
    .fetch_all(&mut *tx)
    .await?;

    for id in waiting {
        sqlx::query(PICK_SOMEONE).bind(id).execute(&mut *tx).await?;
    }
    tx.commit().await
}

// Each conversation has at most one open request. Asking again updates it, and it only
// moves to another person if the customer now needs a different job.
pub async fn save(
    pool: &PgPool,
    conversation_id: &str,
    customer_name: &str,
    phone: &str,
    reason: &str,
    job_id: Option<i64>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO handoffs (conversation_id, customer_name, phone, reason, job_id)
         VALUES ($1, $2, $3, $4, $5)
         ON CONFLICT (conversation_id) WHERE status = 'open' DO UPDATE SET
             customer_name = EXCLUDED.customer_name,
             phone = EXCLUDED.phone,
             reason = EXCLUDED.reason,
             job_id = coalesce(EXCLUDED.job_id, handoffs.job_id),
             assigned_to = CASE
                 WHEN coalesce(EXCLUDED.job_id, handoffs.job_id) IS NOT DISTINCT FROM handoffs.job_id
                 THEN handoffs.assigned_to END",
    )
    .bind(conversation_id)
    .bind(customer_name)
    .bind(phone)
    .bind(reason)
    .bind(job_id)
    .execute(pool)
    .await?;

    // The request is safe now. If nobody can be picked, the admins still see it.
    if let Err(error) = hand_out(pool).await {
        tracing::error!("could not give a request to someone: {error}");
    }
    Ok(())
}

// ---- What each person sees ----

#[derive(Serialize, FromRow)]
pub struct Request {
    id: i64,
    conversation_id: String,
    customer_name: String,
    phone: String,
    reason: String,
    created_at: DateTime<Utc>,
    job: Option<String>,
    assigned_to: Option<i64>,
    assigned_name: Option<String>,
}

#[derive(Serialize, FromRow)]
struct Colleague {
    id: i64,
    full_name: String,
}

#[derive(Serialize)]
struct RequestList {
    timezone: String,
    sees_everything: bool,
    requests: Vec<Request>,
    // Who an admin can give a request to. Empty for everyone else.
    people: Vec<Colleague>,
}

// Admins see every open request, with the ones that need someone first.
// Everyone else sees only their own.
pub async fn open_for(pool: &PgPool, me: &StaffMember) -> Result<Vec<Request>, sqlx::Error> {
    sqlx::query_as(
        "SELECT h.id, h.conversation_id, h.customer_name, h.phone, h.reason, h.created_at,
                j.name AS job, h.assigned_to, s.full_name AS assigned_name
         FROM handoffs h
         LEFT JOIN jobs j ON j.id = h.job_id
         LEFT JOIN staff s ON s.id = h.assigned_to
         WHERE h.status = 'open' AND ($1 OR h.assigned_to = $2)
         ORDER BY h.assigned_to IS NOT NULL, h.created_at",
    )
    .bind(me.is_admin())
    .bind(me.id)
    .fetch_all(pool)
    .await
}

async fn list(
    State(pool): State<PgPool>,
    Extension(me): Extension<StaffMember>,
) -> Result<Json<RequestList>, AppError> {
    let people = if me.is_admin() {
        sqlx::query_as("SELECT id, full_name FROM staff WHERE active AND NOT away ORDER BY full_name")
            .fetch_all(&pool)
            .await?
    } else {
        Vec::new()
    };

    Ok(Json(RequestList {
        timezone: db::timezone(&pool).await?,
        sees_everything: me.is_admin(),
        requests: open_for(&pool, &me).await?,
        people,
    }))
}

async fn close(
    State(pool): State<PgPool>,
    Extension(me): Extension<StaffMember>,
    Path(id): Path<i64>,
) -> Result<StatusCode, AppError> {
    // Someone who has been called back is no longer a new lead.
    let closed = sqlx::query(
        "WITH called AS (
             UPDATE handoffs SET status = 'closed'
             WHERE id = $1 AND status = 'open' AND ($2 OR assigned_to = $3)
             RETURNING phone
         ), moved_on AS (
             UPDATE leads SET status = 'contacted', updated_at = now()
             WHERE status = 'new' AND phone IN (SELECT phone FROM called)
         )
         SELECT phone FROM called",
    )
    .bind(id)
    .bind(me.is_admin())
    .bind(me.id)
    .execute(&pool)
    .await?;

    if closed.rows_affected() == 0 {
        return Err(AppError::NotFound("that request is already done, or isn't yours".to_string()));
    }
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
struct Assignment {
    staff_id: i64,
}

async fn assign(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
    Json(to): Json<Assignment>,
) -> Result<StatusCode, AppError> {
    let saved = sqlx::query(
        "UPDATE handoffs SET assigned_to = s.id, assigned_at = now() FROM staff s
         WHERE handoffs.id = $1 AND status = 'open' AND s.id = $2 AND s.active AND NOT s.away",
    )
    .bind(id)
    .bind(to.staff_id)
    .execute(&pool)
    .await?;

    if saved.rows_affected() == 0 {
        return Err(AppError::Conflict(
            "that request is already done, or that person isn't available".to_string(),
        ));
    }
    Ok(StatusCode::NO_CONTENT)
}

// ---- Jobs ----

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct Job {
    pub id: i64,
    pub name: String,
    pub description: String,
}

#[derive(Deserialize)]
struct JobDetails {
    name: String,
    description: String,
}

pub async fn jobs(pool: &PgPool) -> Result<Vec<Job>, sqlx::Error> {
    sqlx::query_as("SELECT id, name, description FROM jobs ORDER BY name").fetch_all(pool).await
}

async fn list_jobs(State(pool): State<PgPool>) -> Result<Json<Vec<Job>>, AppError> {
    Ok(Json(jobs(&pool).await?))
}

async fn add_job(
    State(pool): State<PgPool>,
    Json(job): Json<JobDetails>,
) -> Result<StatusCode, AppError> {
    let (name, description) = check_job(&job)?;
    let added = sqlx::query(
        "INSERT INTO jobs (name, description) VALUES ($1, $2) ON CONFLICT DO NOTHING",
    )
    .bind(name)
    .bind(description)
    .execute(&pool)
    .await?;

    if added.rows_affected() == 0 {
        return Err(taken());
    }
    Ok(StatusCode::CREATED)
}

async fn change_job(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
    Json(job): Json<JobDetails>,
) -> Result<StatusCode, AppError> {
    let (name, description) = check_job(&job)?;
    let saved = sqlx::query("UPDATE jobs SET name = $2, description = $3 WHERE id = $1")
        .bind(id)
        .bind(name)
        .bind(description)
        .execute(&pool)
        .await
        .map_err(|error| match error.as_database_error() {
            Some(problem) if problem.is_unique_violation() => taken(),
            _ => AppError::Database(error),
        })?;
    found(saved.rows_affected())
}

// Open requests for this job stay with whoever has them.
async fn remove_job(State(pool): State<PgPool>, Path(id): Path<i64>) -> Result<StatusCode, AppError> {
    let removed = sqlx::query("DELETE FROM jobs WHERE id = $1").bind(id).execute(&pool).await?;
    found(removed.rows_affected())
}

fn found(rows: u64) -> Result<StatusCode, AppError> {
    match rows {
        0 => Err(AppError::NotFound("we couldn't find that job".to_string())),
        _ => Ok(StatusCode::NO_CONTENT),
    }
}

fn taken() -> AppError {
    AppError::Conflict("there is already a job with that name".to_string())
}

fn check_job(job: &JobDetails) -> Result<(&str, &str), AppError> {
    let (name, description) = (job.name.trim(), job.description.trim());

    if name.is_empty() || name.chars().count() > 40 {
        return Err(AppError::BadRequest("give the job a name of 1 to 40 characters".to_string()));
    }
    if description.is_empty() || description.chars().count() > 200 {
        return Err(AppError::BadRequest(
            "say what the job covers, in 1 to 200 characters".to_string(),
        ));
    }
    Ok((name, description))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_job_needs_a_name_and_a_description() {
        let job = |name: &str, description: &str| {
            check_job(&JobDetails { name: name.to_string(), description: description.to_string() })
                .map(|(name, _)| name.to_string())
        };
        assert_eq!(job(" Billing ", "Refunds").ok(), Some("Billing".to_string()));
        assert!(job("  ", "Refunds").is_err());
        assert!(job("Billing", "").is_err());
        assert!(job(&"x".repeat(41), "Refunds").is_err());
    }
}
