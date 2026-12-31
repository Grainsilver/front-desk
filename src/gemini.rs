use std::time::Duration;

use reqwest::StatusCode;
use serde_json::{json, Value};

use crate::error::AppError;

const URL: &str = "https://generativelanguage.googleapis.com/v1beta/interactions";
const EMBED_URL: &str =
    "https://generativelanguage.googleapis.com/v1beta/models/gemini-embedding-2:batchEmbedContents";

// Must match the size of the "meaning" column in the database.
const EMBED_SIZE: usize = 768;

#[derive(Clone)]
pub struct Gemini {
    http: reqwest::Client,
    api_key: String,
    pub models: Vec<String>,
}

impl Gemini {
    pub fn new(api_key: String, models: Vec<String>) -> Gemini {
        let http = reqwest::Client::builder()
            .build()
            .expect("could not set up the web client");

        Gemini { http, api_key, models }
    }

    // Returns the model's steps, or Busy if this model can't answer right now.
    pub async fn next_steps(
        &self,
        model: &str,
        instructions: &str,
        tools: &Value,
        history: &[Value],
        patience: Duration,
    ) -> Result<Vec<Value>, AppError> {
        let body = json!({
            "model": model,
            "system_instruction": instructions,
            "tools": tools,
            "input": history,
            "store": false,
        });

        let (status, text) = self
            .send(URL, &body, patience)
            .await
            .map_err(|error| AppError::Busy(format!("{model} did not answer: {error}")))?;
        let reply = read_reply(model, status, &text)?;

        reply["steps"]
            .as_array()
            .cloned()
            .ok_or_else(|| AppError::Internal(format!("no steps in Gemini's reply: {text}")))
    }

    // Turns each text into numbers that stand for its meaning.
    pub async fn embed(&self, texts: &[String]) -> Result<Vec<Vec<f32>>, AppError> {
        let requests: Vec<Value> = texts
            .iter()
            .map(|text| {
                json!({
                    "model": "models/gemini-embedding-2",
                    "content": { "parts": [{ "text": text }] },
                    "outputDimensionality": EMBED_SIZE,
                })
            })
            .collect();

        let (status, text) = self
            .send(EMBED_URL, &json!({ "requests": requests }), Duration::from_secs(20))
            .await
            .map_err(|error| AppError::Busy(format!("the document reader did not answer: {error}")))?;
        let reply = read_reply("the document reader", status, &text)?;

        let meanings: Vec<Vec<f32>> = reply["embeddings"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|one| serde_json::from_value(one["values"].clone()).ok())
            .filter(|numbers: &Vec<f32>| numbers.len() == EMBED_SIZE)
            .collect();

        if meanings.len() != texts.len() {
            return Err(AppError::Internal("the document reader's answer was incomplete".to_string()));
        }
        Ok(meanings)
    }

    async fn send(
        &self,
        url: &str,
        body: &Value,
        patience: Duration,
    ) -> Result<(StatusCode, String), reqwest::Error> {
        let response = self
            .http
            .post(url)
            .timeout(patience)
            .header("x-goog-api-key", &self.api_key)
            .json(body)
            .send()
            .await?;

        let status = response.status();
        let text = response.text().await?;
        Ok((status, text))
    }
}

fn read_reply(who: &str, status: StatusCode, text: &str) -> Result<Value, AppError> {
    if status == StatusCode::TOO_MANY_REQUESTS || status.is_server_error() {
        return Err(AppError::Busy(format!("{who} is not available: {status}")));
    }
    if !status.is_success() {
        return Err(AppError::Internal(format!("Gemini said {status}: {text}")));
    }
    serde_json::from_str(text)
        .map_err(|error| AppError::Internal(format!("Gemini sent bad JSON: {error}")))
}

pub fn user_step(message: &str) -> Value {
    json!({ "type": "user_input", "content": [{ "type": "text", "text": message }] })
}

pub fn result_step(call: &Value, result: &Value) -> Value {
    json!({
        "type": "function_result",
        "name": call["name"],
        "call_id": call["id"],
        "result": [{ "type": "text", "text": result.to_string() }],
    })
}

pub fn read_text(steps: &[Value]) -> Option<String> {
    let last_answer = steps.iter().rev().find(|step| step["type"] == "model_output")?;

    let text: String = last_answer["content"]
        .as_array()?
        .iter()
        .filter_map(|part| part["text"].as_str())
        .collect();

    if text.is_empty() { None } else { Some(text) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_answer_after_the_thinking() {
        let steps = [
            json!({ "type": "thought" }),
            json!({ "type": "model_output", "content": [{ "type": "text", "text": "Hello!" }] }),
        ];
        assert_eq!(read_text(&steps), Some("Hello!".to_string()));
    }

    #[test]
    fn no_answer_gives_none() {
        assert_eq!(read_text(&[]), None);
    }
}
