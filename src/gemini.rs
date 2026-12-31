use std::time::Duration;

use reqwest::StatusCode;
use serde_json::{json, Value};

use crate::error::AppError;

const URL: &str = "https://generativelanguage.googleapis.com/v1beta/interactions";

#[derive(Clone)]
pub struct Gemini {
    http: reqwest::Client,
    api_key: String,
    models: Vec<String>,
}

impl Gemini {
    pub fn new(api_key: String, models: Vec<String>) -> Gemini {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(12))
            .build()
            .expect("could not set up the web client");

        Gemini { http, api_key, models }
    }

    pub async fn ask(&self, instructions: &str, message: &str) -> Result<String, AppError> {
        for model in &self.models {
            let body = json!({
                "model": model,
                "system_instruction": instructions,
                "input": message,
                "store": false,
            });

            let (status, text) = match self.send(&body).await {
                Ok(answer) => answer,
                Err(error) => {
                    tracing::warn!("{model} did not answer ({error}), trying the next model");
                    continue;
                }
            };

            if status.is_success() {
                let reply: Value = serde_json::from_str(&text)
                    .map_err(|error| AppError::Internal(format!("Gemini sent bad JSON: {error}")))?;

                return read_text(&reply).ok_or_else(|| {
                    AppError::Internal(format!("no text in Gemini's reply: {text}"))
                });
            }

            if !is_overloaded(status) {
                return Err(AppError::Internal(format!("Gemini said {status}: {text}")));
            }

            tracing::warn!("{model} is not available ({status}), trying the next model");
        }

        Err(AppError::Busy("we're very busy, please try again shortly".to_string()))
    }

    async fn send(&self, body: &Value) -> Result<(StatusCode, String), reqwest::Error> {
        let response = self
            .http
            .post(URL)
            .header("x-goog-api-key", &self.api_key)
            .json(body)
            .send()
            .await?;

        let status = response.status();
        let text = response.text().await?;
        Ok((status, text))
    }
}

fn is_overloaded(status: StatusCode) -> bool {
    status == StatusCode::TOO_MANY_REQUESTS || status.is_server_error()
}

fn read_text(reply: &Value) -> Option<String> {
    let last_answer = reply["steps"]
        .as_array()?
        .iter()
        .rev()
        .find(|step| step["type"] == "model_output")?;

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
        let reply = json!({
            "steps": [
                { "type": "thought" },
                { "type": "model_output", "content": [{ "type": "text", "text": "Hello!" }] }
            ]
        });
        assert_eq!(read_text(&reply), Some("Hello!".to_string()));
    }

    #[test]
    fn no_answer_gives_none() {
        assert_eq!(read_text(&json!({ "steps": [] })), None);
    }
}