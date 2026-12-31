use std::time::Duration;

use axum::{extract::State, http::HeaderMap, routing::post, Json, Router};
use chrono::{DateTime, Days, Utc};
use chrono_tz::Tz;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sqlx::PgPool;

use crate::actions;
use crate::agent_db;
use crate::db;
use crate::error::AppError;
use crate::gemini::{self, Gemini};
use crate::limits::Limits;
use crate::schedule;
use crate::tools;

const MAX_ROUNDS: usize = 6;
const PATIENCE: Duration = Duration::from_secs(12);

#[derive(Clone)]
pub struct Agent {
    pub pool: PgPool,
    pub gemini: Gemini,
    pub business_name: String,
    pub limits: Limits,
}

#[derive(Deserialize)]
struct ChatRequest {
    conversation_id: Option<String>,
    message: String,
}

#[derive(Serialize)]
struct ChatReply {
    conversation_id: String,
    reply: String,
}

pub fn router(agent: Agent) -> Router {
    Router::new().route("/chat", post(chat)).with_state(agent)
}

async fn chat(
    State(agent): State<Agent>,
    headers: HeaderMap,
    Json(request): Json<ChatRequest>,
) -> Result<Json<ChatReply>, AppError> {
    let message = request.message.trim();

    if message.is_empty() || message.chars().count() > 1000 {
        return Err(AppError::BadRequest(
            "the message must be between 1 and 1000 characters".to_string(),
        ));
    }

    agent.limits.chat(&headers).await?;

    let conversation_id = match request.conversation_id {
        None => db::start_conversation(&agent.pool).await?,
        Some(id) if db::conversation_exists(&agent.pool, &id).await? => id,
        Some(_) => {
            return Err(AppError::NotFound("we couldn't find that conversation".to_string()));
        }
    };

    let mut history = load_history(&agent.pool, &conversation_id).await?;
    history.push(gemini::user_step(message));

    let call = tools::Call {
        pool: &agent.pool,
        gemini: &agent.gemini,
        conversation_id: &conversation_id,
        turn: agent_db::current_turn(&agent.pool, &conversation_id).await?,
    };

    let reply = agent.answer(&call, &history).await?;
    db::save_exchange(&agent.pool, &conversation_id, message, &reply).await?;

    Ok(Json(ChatReply { conversation_id, reply }))
}

async fn load_history(pool: &PgPool, conversation_id: &str) -> Result<Vec<Value>, AppError> {
    let messages = db::recent_messages(pool, conversation_id).await?;

    Ok(messages
        .iter()
        .map(|(speaker, body)| match speaker.as_str() {
            "caller" => gemini::user_step(body),
            _ => json!({ "type": "model_output", "content": [{ "type": "text", "text": body }] }),
        })
        .collect())
}

impl Agent {
    // Everything the receptionist needs to know before it answers. Chat and voice share it.
    pub async fn briefing(&self, call: &tools::Call<'_>) -> Result<String, AppError> {
        let timezone = schedule::load_timezone(&self.pool).await?;
        let mut instructions =
            instructions(&self.business_name, Utc::now().with_timezone(&timezone));

        let facts = db::facts(&self.pool).await?;
        if !facts.is_empty() {
            instructions.push_str(&format!(
                " The clinic also wants you to know: <facts>{facts}</facts> \
                 Use these facts when they answer the caller's question. \
                 If neither they nor your tools have the answer, say you don't know."
            ));
        }
        instructions.push_str(&actions::note(call).await?);
        Ok(instructions)
    }

    // Tries each model in turn. If one is busy, the next starts from the beginning.
    async fn answer(&self, call: &tools::Call<'_>, history: &[Value]) -> Result<String, AppError> {
        let instructions = self.briefing(call).await?;

        for model in &self.gemini.models {
            match self.answer_with(call, model, &instructions, history).await {
                Err(AppError::Busy(reason)) => tracing::warn!("{reason}, trying the next model"),
                result => return result,
            }
        }

        Err(AppError::Busy("we're very busy, please try again shortly".to_string()))
    }

    async fn answer_with(
        &self,
        call: &tools::Call<'_>,
        model: &str,
        instructions: &str,
        history: &[Value],
    ) -> Result<String, AppError> {
        let menu = tools::menu(call.pool).await?;
        let mut history = history.to_vec();

        for _ in 0..MAX_ROUNDS {
            let steps = self.gemini.next_steps(model, instructions, &menu, &history, PATIENCE).await?;
            history.extend(steps.iter().cloned());

            let requests: Vec<_> = steps.iter().filter(|s| s["type"] == "function_call").collect();

            if requests.is_empty() {
                return gemini::read_text(&steps)
                    .ok_or_else(|| AppError::Internal("Gemini gave no answer".to_string()));
            }

            for request in requests {
                let name = request["name"].as_str().unwrap_or_default();
                let result = tools::run(call, name, &request["arguments"]).await;
                history.push(gemini::result_step(request, &result));
            }
        }

        Err(AppError::Internal("Gemini kept asking for tools".to_string()))
    }
}

fn instructions(business_name: &str, now: DateTime<Tz>) -> String {
    let today = now.date_naive();
    let calendar: Vec<String> = (0..14)
        .filter_map(|days| today.checked_add_days(Days::new(days)))
        .map(|date| date.format("%A %Y-%m-%d").to_string())
        .collect();

    format!(
        "You are the receptionist at {business_name}. \
         Be warm and brief: one or two short sentences, as if speaking on the phone. \
         It is now {} at the business. The next two weeks are: {}. \
         Use your tools for every price, opening hour, free time and appointment. Never guess. \
         If there are many free times, offer two or three. Say times like '10 AM'. \
         To book, you need the service, day, time, full name and phone number. \
         To move or cancel, ask for the phone number they booked with, then find the appointment. \
         If the caller hasn't told you something you need, ask. Never assume it. \
         Prepare the booking, move or cancellation, read it back, and ask if it is right. \
         Use confirm only after they say yes, and only say it is done if confirm returned done: true. \
         If your tools and notes don't answer a question about the clinic, such as its policies \
         or what to expect, use search_documents before you say you don't know. \
         If they want a person, or you can't help, get their name and number and use request_human \
         with the job that fits best. Tell them who will call, such as the billing team. \
         If they are interested but not ready to book, offer once to take their name and number \
         so the team can follow up. If they agree, use keep_in_touch. If not, don't ask again. \
         If it sounds like a medical emergency, tell them to call 911 now. \
         Never give medical advice.",
        now.format("%A %Y-%m-%d, %H:%M"),
        calendar.join(", "),
    )
}
