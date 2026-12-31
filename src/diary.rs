use axum::{
    extract::{Path, Query, State},
    middleware,
    routing::get,
    Json, Router,
};
use chrono::{DateTime, Datelike, Days, NaiveDate, NaiveTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgPool};

use crate::db;
use crate::error::AppError;
use crate::office::Visit;
use crate::schedule;
use crate::staff;

// The Calendar and Customers screens.
pub fn router(pool: PgPool) -> Router {
    Router::new()
        .route("/office/week", get(week))
        .route("/office/customers", get(customers))
        .route("/office/customers/{id}", get(customer))
        .route_layer(middleware::from_fn_with_state(pool.clone(), staff::require_staff))
        .with_state(pool)
}

// ---- Calendar ----

#[derive(Deserialize)]
struct WeekQuery {
    date: Option<NaiveDate>,
}

#[derive(Serialize)]
struct WeekView {
    today: NaiveDate,
    now: DateTime<Utc>,
    timezone: String,
    days: Vec<WeekDay>,
}

#[derive(Serialize)]
struct WeekDay {
    date: NaiveDate,
    opens: Option<NaiveTime>,
    closes: Option<NaiveTime>,
    visits: Vec<Visit>,
}

async fn week(
    State(pool): State<PgPool>,
    Query(query): Query<WeekQuery>,
) -> Result<Json<WeekView>, AppError> {
    let timezone = schedule::load_timezone(&pool).await?;
    let now = Utc::now();
    let today = now.with_timezone(&timezone).date_naive();

    let (monday, sunday) = week_of(query.date.unwrap_or(today))
        .ok_or_else(|| AppError::BadRequest("that date is too far away".to_string()))?;

    let hours = db::weekly_hours(&pool).await?;
    let visits: Vec<Visit> = sqlx::query_as(
        "SELECT a.id, a.customer_id, c.full_name AS customer, c.phone, s.name AS service,
                a.starts_at, a.ends_at, b.full_name AS booked_by
         FROM appointments a
         JOIN customers c ON c.id = a.customer_id
         JOIN services s ON s.id = a.service_id
         LEFT JOIN staff b ON b.id = a.booked_by
         WHERE a.status = 'booked' AND (a.starts_at AT TIME ZONE $3)::date BETWEEN $1 AND $2
         ORDER BY a.starts_at",
    )
    .bind(monday)
    .bind(sunday)
    .bind(timezone.name())
    .fetch_all(&pool)
    .await?;

    let mut days: Vec<WeekDay> = monday
        .iter_days()
        .take(7)
        .zip(1..)
        .map(|(date, number)| {
            let open = hours.iter().find(|row| row.0 == number);
            WeekDay {
                date,
                opens: open.map(|row| row.1),
                closes: open.map(|row| row.2),
                visits: Vec::new(),
            }
        })
        .collect();

    for visit in visits {
        let date = visit.starts_at.with_timezone(&timezone).date_naive();
        if let Some(day) = days.iter_mut().find(|day| day.date == date) {
            day.visits.push(visit);
        }
    }

    Ok(Json(WeekView { today, now, timezone: timezone.name().to_string(), days }))
}

// The Monday and Sunday around a date.
fn week_of(date: NaiveDate) -> Option<(NaiveDate, NaiveDate)> {
    let monday =
        date.checked_sub_days(Days::new(date.weekday().num_days_from_monday().into()))?;
    Some((monday, monday.checked_add_days(Days::new(6))?))
}

// ---- Customers ----

#[derive(Deserialize)]
struct CustomerQuery {
    search: Option<String>,
}

#[derive(Serialize, FromRow)]
struct CustomerRow {
    id: i64,
    full_name: String,
    phone: String,
    visits: i64,
    last_visit: Option<DateTime<Utc>>,
    next_visit: Option<DateTime<Utc>>,
}

#[derive(Serialize)]
struct CustomerList {
    timezone: String,
    customers: Vec<CustomerRow>,
}

#[derive(Serialize, FromRow)]
struct PastOrFutureVisit {
    id: i64,
    service: String,
    price_usd: i32,
    starts_at: DateTime<Utc>,
    status: String,
    is_upcoming: bool,
    booked_by: Option<String>,
}

#[derive(Serialize, FromRow)]
struct Chat {
    id: String,
    channel: String,
    started_at: DateTime<Utc>,
}

#[derive(Serialize)]
struct CustomerView {
    timezone: String,
    customer: CustomerRow,
    visits: Vec<PastOrFutureVisit>,
    chats: Vec<Chat>,
}

const CUSTOMER_ROWS: &str = "
    SELECT c.id, c.full_name, c.phone, count(a.id) AS visits,
           max(a.starts_at) FILTER (WHERE a.starts_at <= now()) AS last_visit,
           min(a.starts_at) FILTER (WHERE a.starts_at > now()) AS next_visit
    FROM customers c
    LEFT JOIN appointments a ON a.customer_id = c.id AND a.status = 'booked'
    WHERE ($1::bigint IS NULL OR c.id = $1)
      AND ($2 = '' OR strpos(lower(c.full_name), lower($2)) > 0
           OR ($3 <> '' AND strpos(c.phone, $3) > 0))
    GROUP BY c.id ORDER BY c.full_name, c.id LIMIT 200";

async fn customers(
    State(pool): State<PgPool>,
    Query(query): Query<CustomerQuery>,
) -> Result<Json<CustomerList>, AppError> {
    let search = query.search.unwrap_or_default().trim().to_string();
    let digits: String = search.chars().filter(|c| c.is_ascii_digit()).collect();

    let customers = sqlx::query_as(CUSTOMER_ROWS)
        .bind(None::<i64>)
        .bind(&search)
        .bind(&digits)
        .fetch_all(&pool)
        .await?;

    Ok(Json(CustomerList { timezone: db::timezone(&pool).await?, customers }))
}

async fn customer(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
) -> Result<Json<CustomerView>, AppError> {
    let customer: CustomerRow = sqlx::query_as(CUSTOMER_ROWS)
        .bind(id)
        .bind("")
        .bind("")
        .fetch_optional(&pool)
        .await?
        .ok_or_else(|| AppError::NotFound("we couldn't find that customer".to_string()))?;

    let visits = sqlx::query_as(
        "SELECT a.id, s.name AS service, a.price_usd, a.starts_at, a.status,
                a.starts_at > now() AS is_upcoming, b.full_name AS booked_by
         FROM appointments a
         JOIN services s ON s.id = a.service_id
         LEFT JOIN staff b ON b.id = a.booked_by
         WHERE a.customer_id = $1 ORDER BY a.starts_at DESC",
    )
    .bind(id)
    .fetch_all(&pool)
    .await?;

    let chats = sqlx::query_as(
        "SELECT id, started_at, channel FROM conversations
         WHERE id IN (SELECT conversation_id FROM pending_actions WHERE phone = $1
                      UNION SELECT conversation_id FROM leads WHERE phone = $1
                      UNION SELECT conversation_id FROM handoffs WHERE phone = $1)
         ORDER BY started_at DESC LIMIT 20",
    )
    .bind(&customer.phone)
    .fetch_all(&pool)
    .await?;

    Ok(Json(CustomerView { timezone: db::timezone(&pool).await?, customer, visits, chats }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_week_runs_monday_to_sunday() {
        let day = |d| NaiveDate::from_ymd_opt(2027, 1, d).unwrap();

        // 6 January 2027 is a Wednesday.
        assert_eq!(week_of(day(6)), Some((day(4), day(10))));
        assert_eq!(week_of(day(4)), Some((day(4), day(10))));
        assert_eq!(week_of(day(10)), Some((day(4), day(10))));
    }
}
