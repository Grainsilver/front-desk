use axum::{
    extract::{Path, State},
    http::StatusCode,
    middleware,
    routing::{get, post},
    Json, Router,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgPool};

use crate::db;
use crate::error::AppError;
use crate::staff;

const STATUSES: [&str; 4] = ["new", "contacted", "booked", "lost"];

pub fn router(pool: PgPool) -> Router {
    Router::new()
        .route("/office/leads", get(list))
        .route("/office/leads/{id}", post(update))
        .route_layer(middleware::from_fn_with_state(pool.clone(), staff::require_staff))
        .with_state(pool)
}

// ---- Saving leads while the AI talks to someone ----

// Saves who they are and what they want. A person who is already an open lead is updated,
// and someone who booked in this same conversation isn't turned back into a lead.
pub async fn save(
    pool: &PgPool,
    conversation_id: &str,
    full_name: &str,
    phone: &str,
    interest: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO leads (conversation_id, full_name, phone, interest)
         SELECT $1, $2, $3, $4
         WHERE NOT EXISTS (
             SELECT 1 FROM leads WHERE conversation_id = $1 AND phone = $3 AND status = 'booked'
         )
         ON CONFLICT (phone) WHERE status IN ('new', 'contacted') DO UPDATE SET
             conversation_id = EXCLUDED.conversation_id,
             full_name = EXCLUDED.full_name,
             interest = EXCLUDED.interest,
             updated_at = now()",
    )
    .bind(conversation_id)
    .bind(full_name)
    .bind(phone)
    .bind(interest)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn mark_booked(pool: &PgPool, phone: &str) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE leads SET status = 'booked', updated_at = now()
         WHERE phone = $1 AND status IN ('new', 'contacted')",
    )
    .bind(phone)
    .execute(pool)
    .await?;
    Ok(())
}

// ---- The Leads screen ----

#[derive(Serialize, FromRow)]
struct Lead {
    id: i64,
    conversation_id: String,
    full_name: String,
    phone: String,
    interest: String,
    status: String,
    notes: String,
    created_at: DateTime<Utc>,
}

#[derive(Serialize)]
struct LeadList {
    timezone: String,
    leads: Vec<Lead>,
}

#[derive(Deserialize)]
struct LeadChange {
    status: String,
    notes: String,
}

async fn list(State(pool): State<PgPool>) -> Result<Json<LeadList>, AppError> {
    let leads = sqlx::query_as(
        "SELECT id, conversation_id, full_name, phone, interest, status, notes, created_at
         FROM leads ORDER BY created_at DESC, id DESC LIMIT 200",
    )
    .fetch_all(&pool)
    .await?;

    Ok(Json(LeadList { timezone: db::timezone(&pool).await?, leads }))
}

async fn update(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
    Json(change): Json<LeadChange>,
) -> Result<StatusCode, AppError> {
    let notes = change.notes.trim();

    if !STATUSES.contains(&change.status.as_str()) {
        return Err(AppError::BadRequest("that isn't a lead status".to_string()));
    }
    if notes.chars().count() > 1000 {
        return Err(AppError::BadRequest("keep the note under 1000 characters".to_string()));
    }

    let saved = sqlx::query(
        "UPDATE leads SET status = $2, notes = $3, updated_at = now() WHERE id = $1",
    )
    .bind(id)
    .bind(&change.status)
    .bind(notes)
    .execute(&pool)
    .await
    .map_err(|error| match error.as_database_error() {
        Some(problem) if problem.is_unique_violation() => {
            AppError::Conflict("this person already has a newer open lead".to_string())
        }
        _ => AppError::Database(error),
    })?;

    if saved.rows_affected() == 0 {
        return Err(AppError::NotFound("we couldn't find that lead".to_string()));
    }
    Ok(StatusCode::NO_CONTENT)
}
