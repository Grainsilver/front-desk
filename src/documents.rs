use std::time::Duration;

use axum::{
    extract::{DefaultBodyLimit, Multipart, Path, State},
    http::StatusCode,
    middleware,
    routing::{get, post},
    Extension, Json, Router,
};
use chrono::{DateTime, Datelike, Utc};
use serde::Serialize;
use sqlx::{FromRow, PgPool};

use crate::chat::Agent;
use crate::checks::{self, Flag};
use crate::db;
use crate::error::AppError;
use crate::gemini;
use crate::library;
use crate::reader;
use crate::staff::{self, StaffMember};
use crate::tools;

const LARGEST_FILE: usize = 4 * 1024 * 1024;
const PIECE_LENGTH: usize = 8_000;

pub fn router(agent: Agent) -> Router {
    Router::new()
        .route("/admin/documents", get(list).post(upload))
        .route("/admin/documents/{id}", get(show).delete(remove))
        .route("/admin/documents/{id}/check", post(start_over))
        .route("/admin/documents/{id}/run-check", post(run_check))
        .route("/admin/documents/{id}/approve", post(approve))
        .route_layer(middleware::from_fn(staff::require_admin))
        .route_layer(middleware::from_fn_with_state(agent.pool.clone(), staff::require_staff))
        .layer(DefaultBodyLimit::max(LARGEST_FILE + 64 * 1024))
        .with_state(agent)
}

// A check has this long. If the server stops in the middle, the document stays "checking",
// so any that are older than that are marked as not fully checked.
const LONGEST_CHECK: Duration = Duration::from_secs(4 * 60);

async fn tidy_up(pool: &PgPool) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE documents SET status = 'ready'
         WHERE status = 'checking' AND check_started_at < now() - interval '5 minutes'",
    )
    .execute(pool)
    .await?;
    Ok(())
}

// ---- Looking at documents ----

const DOCUMENT_ROWS: &str = "
    SELECT d.id, d.title, d.status, d.ai_checked, d.created_at, d.approved_at,
           a.full_name AS approved_by, cardinality(d.pages) AS page_count,
           (SELECT count(*) FROM document_flags f WHERE f.document_id = d.id) AS flags,
           (SELECT count(*) FROM document_flags f
            WHERE f.document_id = d.id AND f.severity = 'high') AS serious_flags
    FROM documents d LEFT JOIN staff a ON a.id = d.approved_by
    WHERE $1::bigint IS NULL OR d.id = $1
    ORDER BY d.created_at DESC, d.id DESC";

#[derive(Serialize, FromRow)]
struct DocumentRow {
    id: i64,
    title: String,
    status: String,
    ai_checked: bool,
    page_count: i32,
    flags: i64,
    serious_flags: i64,
    approved_by: Option<String>,
    created_at: DateTime<Utc>,
    approved_at: Option<DateTime<Utc>>,
}

#[derive(Serialize)]
struct DocumentList {
    timezone: String,
    documents: Vec<DocumentRow>,
}

#[derive(Serialize)]
struct DocumentView {
    timezone: String,
    document: DocumentRow,
    pages: Vec<String>,
    flags: Vec<Flag>,
}

async fn list(State(agent): State<Agent>) -> Result<Json<DocumentList>, AppError> {
    tidy_up(&agent.pool).await?;
    let documents =
        sqlx::query_as(DOCUMENT_ROWS).bind(None::<i64>).fetch_all(&agent.pool).await?;
    Ok(Json(DocumentList { timezone: db::timezone(&agent.pool).await?, documents }))
}

async fn show(
    State(agent): State<Agent>,
    Path(id): Path<i64>,
) -> Result<Json<DocumentView>, AppError> {
    tidy_up(&agent.pool).await?;
    let document = sqlx::query_as(DOCUMENT_ROWS)
        .bind(id)
        .fetch_optional(&agent.pool)
        .await?
        .ok_or_else(not_found)?;
    let (_, pages) = load(&agent.pool, id).await?;
    let flags = sqlx::query_as(
        "SELECT severity, category, page, quote, problem, suggestion, found_by_ai
         FROM document_flags WHERE document_id = $1
         ORDER BY array_position(ARRAY['high', 'medium', 'low'], severity), page, id",
    )
    .bind(id)
    .fetch_all(&agent.pool)
    .await?;

    Ok(Json(DocumentView { timezone: db::timezone(&agent.pool).await?, document, pages, flags }))
}

async fn load(pool: &PgPool, id: i64) -> Result<(String, Vec<String>), AppError> {
    sqlx::query_as("SELECT title, pages FROM documents WHERE id = $1")
        .bind(id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(not_found)
}

fn not_found() -> AppError {
    AppError::NotFound("we couldn't find that document".to_string())
}

// ---- Uploading ----

#[derive(Serialize)]
struct Uploaded {
    id: i64,
}

async fn upload(
    State(agent): State<Agent>,
    Extension(staff): Extension<StaffMember>,
    mut form: Multipart,
) -> Result<(StatusCode, Json<Uploaded>), AppError> {
    let bad = |_| AppError::BadRequest("the file didn't arrive. Use a PDF under 4 MB".to_string());
    let (mut title, mut file) = (String::new(), None);

    while let Some(field) = form.next_field().await.map_err(bad)? {
        match field.name() {
            Some("title") => title = field.text().await.map_err(bad)?.trim().to_string(),
            Some("file") => file = Some(field.bytes().await.map_err(bad)?.to_vec()),
            _ => {}
        }
    }

    let file = file
        .filter(|file| !file.is_empty())
        .ok_or_else(|| AppError::BadRequest("choose a PDF first".to_string()))?;
    if file.len() > LARGEST_FILE {
        return Err(AppError::BadRequest("use a PDF under 4 MB".to_string()));
    }
    if title.is_empty() || title.chars().count() > 120 {
        return Err(AppError::BadRequest("give it a name of 1 to 120 characters".to_string()));
    }

    // Reading a PDF is heavy work, so it gets its own thread and a time limit.
    let reading = tokio::task::spawn_blocking(move || reader::read_pdf(file));
    let pages = tokio::time::timeout(Duration::from_secs(30), reading)
        .await
        .map_err(|_| AppError::BadRequest("that PDF took too long to read".to_string()))?
        .map_err(|_| AppError::BadRequest("we couldn't read that PDF".to_string()))??;

    let id = sqlx::query_scalar(
        "INSERT INTO documents (title, pages, uploaded_by) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(title)
    .bind(pages)
    .bind(staff.id)
    .fetch_one(&agent.pool)
    .await?;

    Ok((StatusCode::CREATED, Json(Uploaded { id })))
}

// ---- Checking ----

// Marks the document as being checked. The website then asks for the check itself.
async fn start_over(
    State(agent): State<Agent>,
    Path(id): Path<i64>,
) -> Result<StatusCode, AppError> {
    let changed = sqlx::query(
        "UPDATE documents SET status = 'checking', ai_checked = false, check_started_at = now()
         WHERE id = $1 AND status = 'ready'",
    )
    .bind(id)
    .execute(&agent.pool)
    .await?;
    if changed.rows_affected() == 0 {
        return Err(AppError::Conflict("this document can't be checked right now".to_string()));
    }
    Ok(StatusCode::NO_CONTENT)
}

// Answers only when the check is over, because a server online may be paused once it has
// answered. Nobody has to wait: the website asks for this after showing the page.
async fn run_check(
    State(agent): State<Agent>,
    Path(id): Path<i64>,
) -> Result<StatusCode, AppError> {
    let waiting: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM documents WHERE id = $1 AND status = 'checking')",
    )
    .bind(id)
    .fetch_one(&agent.pool)
    .await?;
    if !waiting {
        return Err(AppError::Conflict("this document isn't waiting for a check".to_string()));
    }

    let result = match tokio::time::timeout(LONGEST_CHECK, check(&agent, id)).await {
        Ok(result) => result,
        Err(_) => Err(AppError::Busy("the check took too long".to_string())),
    };
    if let Err(error) = result {
        let (_, message) = error.explain();
        tracing::error!("a document check stopped: {message}");
        // Leaves ai_checked as false, so the screen says it wasn't checked.
        sqlx::query("UPDATE documents SET status = 'ready' WHERE id = $1 AND status = 'checking'")
            .bind(id)
            .execute(&agent.pool)
            .await?;
    }
    Ok(StatusCode::NO_CONTENT)
}

async fn check(agent: &Agent, id: i64) -> Result<(), AppError> {
    let pool = &agent.pool;
    let (_, pages) = load(pool, id).await?;
    let services = db::list_services(pool).await?;
    let hours = tools::opening_hours(pool).await?;

    let mut flags = checks::plain_checks(&pages, &services, Utc::now().year());
    let ai = ask_ai(agent, &checks::ai_instructions(&services, &hours), &pages).await;
    let ai_checked = ai.is_ok();
    match ai {
        Ok(found) => flags = checks::merge(flags, found),
        Err(error) => {
            let (_, message) = error.explain();
            tracing::warn!("the AI could not check a document: {message}");
        }
    }

    let mut tx = pool.begin().await?;
    sqlx::query("DELETE FROM document_flags WHERE document_id = $1").bind(id).execute(&mut *tx).await?;
    for flag in &flags {
        sqlx::query(
            "INSERT INTO document_flags
                 (document_id, severity, category, page, quote, problem, suggestion, found_by_ai)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
        )
        .bind(id)
        .bind(&flag.severity)
        .bind(&flag.category)
        .bind(flag.page)
        .bind(&flag.quote)
        .bind(&flag.problem)
        .bind(&flag.suggestion)
        .bind(flag.found_by_ai)
        .execute(&mut *tx)
        .await?;
    }
    sqlx::query("UPDATE documents SET status = 'ready', ai_checked = $2 WHERE id = $1 AND status = 'checking'")
        .bind(id)
        .bind(ai_checked)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(())
}

// Every piece of the document is checked. If one piece fails, the whole check has failed.
async fn ask_ai(agent: &Agent, instructions: &str, pages: &[String]) -> Result<Vec<Flag>, AppError> {
    let mut flags = Vec::new();
    for parts in reader::bundle(pages, PIECE_LENGTH) {
        let texts: Vec<&str> = parts.iter().map(|(_, text)| text.as_str()).collect();
        let report = ask_about(agent, instructions, &texts.join("\n\n")).await?;
        flags.extend(checks::read_report(&report, &parts)?);
    }
    Ok(flags)
}

async fn ask_about(
    agent: &Agent,
    instructions: &str,
    piece: &str,
) -> Result<serde_json::Value, AppError> {
    let tool = checks::report_tool();
    let question = [gemini::user_step(&format!("Check this text:\n<document>\n{piece}\n</document>"))];

    // Each model gets a turn, then both get one more after a rest,
    // because the free plan only allows a few questions a minute.
    for attempt in 0..2 {
        if attempt > 0 {
            tokio::time::sleep(Duration::from_secs(30)).await;
        }
        for model in &agent.gemini.models {
            let patience = Duration::from_secs(60);
            let steps =
                agent.gemini.next_steps(model, instructions, &tool, &question, patience).await;
            match steps {
                Ok(steps) => {
                    let report = steps.iter().find(|step| step["type"] == "function_call");
                    if let Some(report) = report {
                        return Ok(report["arguments"].clone());
                    }
                    tracing::warn!("{model} answered without a report");
                }
                Err(AppError::Busy(reason)) => tracing::warn!("{reason}"),
                Err(error) => return Err(error),
            }
        }
    }
    Err(AppError::Busy("no model could check this document".to_string()))
}

// ---- Deciding ----

async fn approve(
    State(agent): State<Agent>,
    Extension(staff): Extension<StaffMember>,
    Path(id): Path<i64>,
) -> Result<StatusCode, AppError> {
    let (title, pages) = load(&agent.pool, id).await?;
    let passages = match library::learn(&agent.gemini, &title, &pages).await {
        Err(AppError::Busy(reason)) => {
            tracing::warn!("{reason}");
            let message = "the AI is busy, so nothing changed. Try again in a minute";
            return Err(AppError::Busy(message.to_string()));
        }
        learned => learned?,
    };

    // The passages and the approval are saved together, or not at all.
    let mut tx = agent.pool.begin().await?;
    let approved = sqlx::query(
        "UPDATE documents SET status = 'approved', approved_by = $2, approved_at = now()
         WHERE id = $1 AND status = 'ready'",
    )
    .bind(id)
    .bind(staff.id)
    .execute(&mut *tx)
    .await?;
    if approved.rows_affected() == 0 {
        return Err(AppError::Conflict("this document can't be approved right now".to_string()));
    }
    library::save(&mut tx, id, &passages).await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn remove(State(agent): State<Agent>, Path(id): Path<i64>) -> Result<StatusCode, AppError> {
    let removed = sqlx::query("DELETE FROM documents WHERE id = $1").bind(id).execute(&agent.pool).await?;
    if removed.rows_affected() == 0 {
        return Err(not_found());
    }
    Ok(StatusCode::NO_CONTENT)
}
