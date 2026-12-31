use axum::{extract::State, routing::post, Json, Router};
use serde::{Deserialize, Serialize};

use crate::error::AppError;
use crate::gemini::Gemini;

#[derive(Clone)]
pub struct Agent {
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

    let reply = agent.gemini.ask(&instructions(&agent.business_name), message).await?;
    Ok(Json(ChatReply { reply }))
}

fn instructions(business_name: &str) -> String {
    format!(
        "You are the receptionist at {business_name}. \
         Be warm and brief: one or two short sentences, as if speaking on the phone. \
         You cannot see prices, opening hours or appointments yet. \
         If asked about them, say you can't check that right now. Never guess. \
         Never give medical advice."
    )
}