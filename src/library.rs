use serde::Serialize;
use serde_json::{json, Value};
use sqlx::{FromRow, PgPool};

use crate::error::AppError;
use crate::gemini::Gemini;
use crate::reader;

const PASSAGE_LENGTH: usize = 900;
const PASSAGES_AT_ONCE: usize = 50;

// ---- Learning an approved document ----

pub struct Passage {
    page: i32,
    body: String,
    meaning: Vec<f32>,
}

pub async fn learn(gemini: &Gemini, title: &str, pages: &[String]) -> Result<Vec<Passage>, AppError> {
    let parts: Vec<(i32, String)> = pages
        .iter()
        .zip(1..)
        .flat_map(|(text, page)| reader::cut(text, PASSAGE_LENGTH).into_iter().map(move |part| (page, part)))
        .collect();

    let mut passages = Vec::new();
    for group in parts.chunks(PASSAGES_AT_ONCE) {
        let texts: Vec<String> =
            group.iter().map(|(_, body)| format!("title: {title} | text: {body}")).collect();
        let meanings = gemini.embed(&texts).await?;

        passages.extend(group.iter().zip(meanings).map(|((page, body), meaning)| Passage {
            page: *page,
            body: body.clone(),
            meaning,
        }));
    }
    Ok(passages)
}

pub async fn save(
    tx: &mut sqlx::PgConnection,
    document_id: i64,
    passages: &[Passage],
) -> Result<(), sqlx::Error> {
    for passage in passages {
        sqlx::query(
            "INSERT INTO document_passages (document_id, page, body, meaning)
             VALUES ($1, $2, $3, $4::extensions.vector)",
        )
        .bind(document_id)
        .bind(passage.page)
        .bind(&passage.body)
        .bind(as_vector(&passage.meaning))
        .execute(&mut *tx)
        .await?;
    }
    Ok(())
}

// ---- Finding the passages that answer a question ----

#[derive(Serialize, FromRow)]
struct Found {
    document: String,
    page: i32,
    text: String,
}

pub async fn search(pool: &PgPool, gemini: &Gemini, question: &str) -> Result<Value, AppError> {
    let has_any: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM document_passages)")
        .fetch_one(pool)
        .await?;
    if !has_any {
        return Ok(json!({ "found": [], "note": "The clinic has no documents to search." }));
    }

    let query = format!("task: search result | query: {question}");
    let found: Vec<Found> = match gemini.embed(&[query]).await {
        Ok(meanings) => {
            sqlx::query_as(
                "SELECT d.title AS document, p.page, p.body AS text
                 FROM document_passages p JOIN documents d ON d.id = p.document_id
                 WHERE d.status = 'approved'
                 ORDER BY p.meaning OPERATOR(extensions.<=>) $1::extensions.vector LIMIT 4",
            )
            .bind(as_vector(meanings.first().map_or(&[][..], Vec::as_slice)))
            .fetch_all(pool)
            .await?
        }
        // If the AI can't compare meanings right now, matching words is better than nothing.
        Err(error) => {
            let (_, message) = error.explain();
            tracing::warn!("searching documents by word instead: {message}");
            sqlx::query_as(
                "SELECT d.title AS document, p.page, p.body AS text
                 FROM document_passages p JOIN documents d ON d.id = p.document_id,
                      CAST(replace(plainto_tsquery('english', $1)::text, '&', '|') AS tsquery) AS q
                 WHERE d.status = 'approved' AND to_tsvector('english', p.body) @@ q
                 ORDER BY ts_rank(to_tsvector('english', p.body), q) DESC LIMIT 4",
            )
            .bind(question)
            .fetch_all(pool)
            .await?
        }
    };

    Ok(json!({
        "found": found,
        "note": "Use this only if it really answers the question. If it doesn't, say you don't \
                 know. Prices, services and opening hours always come from your other tools.",
    }))
}

fn as_vector(numbers: &[f32]) -> String {
    let numbers: Vec<String> = numbers.iter().map(f32::to_string).collect();
    format!("[{}]", numbers.join(","))
}
