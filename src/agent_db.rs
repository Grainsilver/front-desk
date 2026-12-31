use chrono::{DateTime, Utc};
use serde_json::Value;
use sqlx::{FromRow, PgPool};

// Something the caller has been asked to agree to: a booking, a move or a cancellation.
#[derive(FromRow)]
pub struct PendingAction {
    pub kind: String,
    pub appointment_id: Option<i64>,
    pub service: String,
    pub customer_name: String,
    pub phone: String,
    pub starts_at: DateTime<Utc>,
    pub turn: i64,
    pub done: bool,
}

// How many messages are saved so far. It goes up each time the caller gets a reply.
pub async fn current_turn(pool: &PgPool, conversation_id: &str) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("SELECT count(*) FROM messages WHERE conversation_id = $1")
        .bind(conversation_id)
        .fetch_one(pool)
        .await
}

pub async fn load_pending(
    pool: &PgPool,
    conversation_id: &str,
) -> Result<Option<PendingAction>, sqlx::Error> {
    sqlx::query_as(
        "SELECT kind, appointment_id, service, customer_name, phone, starts_at, turn, done
         FROM pending_actions WHERE conversation_id = $1",
    )
    .bind(conversation_id)
    .fetch_optional(pool)
    .await
}

pub async fn save_pending(
    pool: &PgPool,
    conversation_id: &str,
    action: &PendingAction,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO pending_actions
             (conversation_id, kind, appointment_id, service, customer_name, phone,
              starts_at, turn, done)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
         ON CONFLICT (conversation_id) DO UPDATE SET
             kind = EXCLUDED.kind,
             appointment_id = EXCLUDED.appointment_id,
             service = EXCLUDED.service,
             customer_name = EXCLUDED.customer_name,
             phone = EXCLUDED.phone,
             starts_at = EXCLUDED.starts_at,
             turn = EXCLUDED.turn,
             done = EXCLUDED.done",
    )
    .bind(conversation_id)
    .bind(&action.kind)
    .bind(action.appointment_id)
    .bind(&action.service)
    .bind(&action.customer_name)
    .bind(&action.phone)
    .bind(action.starts_at)
    .bind(action.turn)
    .bind(action.done)
    .execute(pool)
    .await?;
    Ok(())
}

// Drops anything the caller hasn't agreed to yet.
pub async fn forget_pending(pool: &PgPool, conversation_id: &str) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM pending_actions WHERE conversation_id = $1 AND NOT done")
        .bind(conversation_id)
        .execute(pool)
        .await?;
    Ok(())
}

// Is this time free, ignoring the appointment that is being moved?
pub async fn is_free(
    pool: &PgPool,
    starts_at: DateTime<Utc>,
    ends_at: DateTime<Utc>,
    except_id: i64,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT NOT EXISTS (
             SELECT 1 FROM appointments
             WHERE status = 'booked' AND id <> $3 AND starts_at < $2 AND ends_at > $1
         )",
    )
    .bind(starts_at)
    .bind(ends_at)
    .bind(except_id)
    .fetch_one(pool)
    .await
}

pub async fn log_tool(
    pool: &PgPool,
    conversation_id: &str,
    name: &str,
    input: &Value,
    result: &Value,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO tool_calls (conversation_id, name, input, result, succeeded)
         VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(conversation_id)
    .bind(name)
    .bind(input)
    .bind(result)
    .bind(result.get("error").is_none())
    .execute(pool)
    .await?;
    Ok(())
}

// Each conversation has at most one open request. Asking again updates it.
pub async fn save_handoff(
    pool: &PgPool,
    conversation_id: &str,
    customer_name: &str,
    phone: &str,
    reason: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO handoffs (conversation_id, customer_name, phone, reason)
         VALUES ($1, $2, $3, $4)
         ON CONFLICT (conversation_id) WHERE status = 'open' DO UPDATE SET
             customer_name = EXCLUDED.customer_name,
             phone = EXCLUDED.phone,
             reason = EXCLUDED.reason",
    )
    .bind(conversation_id)
    .bind(customer_name)
    .bind(phone)
    .bind(reason)
    .execute(pool)
    .await?;
    Ok(())
}
