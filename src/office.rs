use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    middleware,
    routing::{get, post},
    Json, Router,
};
use chrono::{DateTime, Datelike, NaiveDate, NaiveTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::{FromRow, PgPool};

use crate::db;
use crate::error::AppError;
use crate::schedule;
use crate::staff;

// The routes behind the clinic's own screens. All of them need a staff login.
pub fn router(pool: PgPool) -> Router {
    Router::new()
        .route("/office/day", get(day))
        .route("/office/conversations", get(conversations))
        .route("/office/conversations/{id}", get(conversation))
        .route("/office/handoffs/{id}/close", post(close_handoff))
        .route_layer(middleware::from_fn_with_state(pool.clone(), staff::require_staff))
        .with_state(pool)
}

// ---- One day at the clinic ----

#[derive(Deserialize)]
struct DayQuery {
    date: Option<NaiveDate>,
}

#[derive(Serialize)]
struct DayView {
    date: NaiveDate,
    today: NaiveDate,
    now: DateTime<Utc>,
    timezone: String,
    opens: Option<NaiveTime>,
    closes: Option<NaiveTime>,
    visits: Vec<Visit>,
    handoffs: Vec<Handoff>,
    activity: Vec<Step>,
}

#[derive(Serialize, FromRow)]
pub struct Visit {
    pub id: i64,
    pub customer_id: i64,
    pub customer: String,
    pub phone: String,
    pub service: String,
    pub starts_at: DateTime<Utc>,
    pub ends_at: DateTime<Utc>,
    pub booked_by: Option<String>,
}

#[derive(Serialize, FromRow)]
struct Handoff {
    id: i64,
    conversation_id: String,
    customer_name: String,
    phone: String,
    reason: String,
    created_at: DateTime<Utc>,
}

#[derive(Serialize, FromRow)]
struct Step {
    id: i64,
    conversation_id: String,
    name: String,
    input: Value,
    result: Value,
    succeeded: bool,
    created_at: DateTime<Utc>,
}

async fn day(
    State(pool): State<PgPool>,
    Query(query): Query<DayQuery>,
) -> Result<Json<DayView>, AppError> {
    let timezone = schedule::load_timezone(&pool).await?;
    let now = Utc::now();
    let today = now.with_timezone(&timezone).date_naive();
    let date = query.date.unwrap_or(today);

    let weekday = date.weekday().number_from_monday() as i32;
    let hours = db::opening_hours(&pool, weekday).await?;

    let visits = sqlx::query_as(
        "SELECT a.id, a.customer_id, c.full_name AS customer, c.phone, s.name AS service,
                a.starts_at, a.ends_at, b.full_name AS booked_by
         FROM appointments a
         JOIN customers c ON c.id = a.customer_id
         JOIN services s ON s.id = a.service_id
         LEFT JOIN staff b ON b.id = a.booked_by
         WHERE a.status = 'booked' AND (a.starts_at AT TIME ZONE $2)::date = $1
         ORDER BY a.starts_at",
    )
    .bind(date)
    .bind(timezone.name())
    .fetch_all(&pool)
    .await?;

    let handoffs = sqlx::query_as(
        "SELECT id, conversation_id, customer_name, phone, reason, created_at
         FROM handoffs WHERE status = 'open' ORDER BY created_at",
    )
    .fetch_all(&pool)
    .await?;

    // Only what an owner would care about: things done, people passed on, times turned down.
    let activity = sqlx::query_as(
        "SELECT id, conversation_id, name, input, result, succeeded, created_at
         FROM tool_calls t
         WHERE ((name IN ('confirm', 'request_human', 'keep_in_touch') AND succeeded)
                OR result->>'error' IN ('that time is not free', 'that time is already taken'))
           AND NOT EXISTS (
               SELECT 1 FROM tool_calls earlier
               WHERE earlier.conversation_id = t.conversation_id AND earlier.id < t.id
                 AND earlier.name = t.name AND earlier.result = t.result
                 AND earlier.succeeded
           )
         ORDER BY id DESC LIMIT 8",
    )
    .fetch_all(&pool)
    .await?;

    Ok(Json(DayView {
        date,
        today,
        now,
        timezone: timezone.name().to_string(),
        opens: hours.as_ref().map(|h| h.opens),
        closes: hours.as_ref().map(|h| h.closes),
        visits,
        handoffs,
        activity,
    }))
}

// ---- Conversations ----

const CONVERSATION_LIST: &str = "
    SELECT c.id, c.started_at, c.channel, last.created_at AS last_message_at, last.body AS preview,
           coalesce(h.customer_name, nullif(p.customer_name, ''), cu.full_name, l.full_name) AS customer,
           CASE WHEN h.status = 'open' THEN 'Call back'
                WHEN p.done AND p.kind = 'book' THEN 'Booked'
                WHEN p.done AND p.kind = 'move' THEN 'Moved'
                WHEN p.done AND p.kind = 'cancel' THEN 'Cancelled'
                WHEN p.kind IS NOT NULL THEN 'Not finished'
                WHEN l.id IS NOT NULL THEN 'Lead'
                ELSE 'Answered' END AS outcome
    FROM conversations c
    JOIN LATERAL (
        SELECT body, created_at FROM messages
        WHERE conversation_id = c.id AND speaker = 'caller' ORDER BY id DESC LIMIT 1
    ) last ON true
    LEFT JOIN LATERAL (
        SELECT customer_name, status FROM handoffs
        WHERE conversation_id = c.id ORDER BY id DESC LIMIT 1
    ) h ON true
    LEFT JOIN LATERAL (
        SELECT id, full_name FROM leads
        WHERE conversation_id = c.id ORDER BY id DESC LIMIT 1
    ) l ON true
    LEFT JOIN pending_actions p ON p.conversation_id = c.id
    LEFT JOIN customers cu ON cu.phone = p.phone
    WHERE $1::text IS NULL OR c.id = $1
    ORDER BY last.created_at DESC LIMIT 50";

#[derive(Serialize, FromRow)]
struct ConversationRow {
    id: String,
    channel: String,
    started_at: DateTime<Utc>,
    last_message_at: DateTime<Utc>,
    preview: String,
    customer: Option<String>,
    outcome: String,
}

#[derive(Serialize)]
struct ConversationList {
    timezone: String,
    conversations: Vec<ConversationRow>,
}

#[derive(Serialize, FromRow)]
struct MessageRow {
    id: i64,
    speaker: String,
    body: String,
    created_at: DateTime<Utc>,
}

#[derive(Serialize)]
struct ConversationView {
    timezone: String,
    conversation: ConversationRow,
    messages: Vec<MessageRow>,
    steps: Vec<Step>,
}

async fn conversations(State(pool): State<PgPool>) -> Result<Json<ConversationList>, AppError> {
    let conversations = sqlx::query_as(CONVERSATION_LIST)
        .bind(None::<String>)
        .fetch_all(&pool)
        .await?;

    Ok(Json(ConversationList { timezone: db::timezone(&pool).await?, conversations }))
}

async fn conversation(
    State(pool): State<PgPool>,
    Path(id): Path<String>,
) -> Result<Json<ConversationView>, AppError> {
    let conversation = sqlx::query_as(CONVERSATION_LIST)
        .bind(&id)
        .fetch_optional(&pool)
        .await?
        .ok_or_else(|| AppError::NotFound("we couldn't find that conversation".to_string()))?;

    let messages = sqlx::query_as(
        "SELECT id, speaker, body, created_at FROM messages WHERE conversation_id = $1 ORDER BY id",
    )
    .bind(&id)
    .fetch_all(&pool)
    .await?;

    let steps = sqlx::query_as(
        "SELECT id, conversation_id, name, input, result, succeeded, created_at
         FROM tool_calls WHERE conversation_id = $1 ORDER BY id",
    )
    .bind(&id)
    .fetch_all(&pool)
    .await?;

    Ok(Json(ConversationView {
        timezone: db::timezone(&pool).await?,
        conversation,
        messages,
        steps,
    }))
}

// ---- Call-backs ----

async fn close_handoff(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
) -> Result<StatusCode, AppError> {
    // Someone who has been called back is no longer a new lead.
    let closed = sqlx::query(
        "WITH called AS (
             UPDATE handoffs SET status = 'closed' WHERE id = $1 AND status = 'open'
             RETURNING phone
         ), moved_on AS (
             UPDATE leads SET status = 'contacted', updated_at = now()
             WHERE status = 'new' AND phone IN (SELECT phone FROM called)
         )
         SELECT phone FROM called",
    )
    .bind(id)
    .execute(&pool)
    .await?;

    if closed.rows_affected() == 0 {
        return Err(AppError::NotFound("that call-back is already done".to_string()));
    }
    Ok(StatusCode::NO_CONTENT)
}
