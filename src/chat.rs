use axum::{extract::State, routing::post, Json, Router};
use chrono::{DateTime, Days, Utc};
use chrono_tz::Tz;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

use crate::error::AppError;
use crate::gemini::{self, Gemini};
use crate::schedule;
use crate::tools;

const MAX_ROUNDS: usize = 5;

#[derive(Clone)]
pub struct Agent {
    pub pool: PgPool,
    pub gemini: Gemini,
    pub business_name: String,
}

#[derive(Deserialize)]
struct ChatRequest {
    message: String,
}

#[derive(Serialize)]
struct ChatReply {
    reply: String,
}

pub fn router(agent: Agent) -> Router {
    Router::new().route("/chat", post(chat)).with_state(agent)
}

async fn chat(
    State(agent): State<Agent>,
    Json(request): Json<ChatRequest>,
) -> Result<Json<ChatReply>, AppError> {
    let message = request.message.trim();

    if message.is_empty() || message.chars().count() > 1000 {
        return Err(AppError::BadRequest(
            "the message must be between 1 and 1000 characters".to_string(),
        ));
    }

    let reply = agent.answer(message).await?;
    Ok(Json(ChatReply { reply }))
}

impl Agent {
    // Tries each model in turn. If one is busy, the next starts from the beginning.
    async fn answer(&self, message: &str) -> Result<String, AppError> {
        let timezone = schedule::load_timezone(&self.pool).await?;
        let instructions = instructions(&self.business_name, Utc::now().with_timezone(&timezone));

        for model in &self.gemini.models {
            match self.answer_with(model, &instructions, message).await {
                Err(AppError::Busy(reason)) => tracing::warn!("{reason}, trying the next model"),
                result => return result,
            }
        }

        Err(AppError::Busy("we're very busy, please try again shortly".to_string()))
    }

    async fn answer_with(
        &self,
        model: &str,
        instructions: &str,
        message: &str,
    ) -> Result<String, AppError> {
        let menu = tools::menu();
        let mut history = vec![gemini::user_step(message)];

        for _ in 0..MAX_ROUNDS {
            let steps = self.gemini.next_steps(model, instructions, &menu, &history).await?;
            history.extend(steps.iter().cloned());

            let calls: Vec<_> = steps.iter().filter(|s| s["type"] == "function_call").collect();

            if calls.is_empty() {
                return gemini::read_text(&steps)
                    .ok_or_else(|| AppError::Internal("Gemini gave no answer".to_string()));
            }

            for call in calls {
                let name = call["name"].as_str().unwrap_or_default();
                let result = tools::run(&self.pool, name, &call["arguments"]).await;
                history.push(gemini::result_step(call, &result));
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
         Use your tools for every price, opening hour and free time. Never guess them. \
         If there are many free times, offer two or three. Say times like '10 AM'. \
         You cannot book, move or cancel appointments yet. Say so, and don't offer to. \
         Never give medical advice.",
        now.format("%A %Y-%m-%d, %H:%M"),
        calendar.join(", "),
    )
}