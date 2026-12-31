use base64::{engine::general_purpose::STANDARD, Engine};
use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use tokio::net::TcpStream;
use tokio_tungstenite::{connect_async, tungstenite::Message, MaybeTlsStream, WebSocketStream};

use crate::error::AppError;

const LIVE_URL: &str = "wss://generativelanguage.googleapis.com/ws/google.ai.generativelanguage.v1beta.GenerativeService.BidiGenerateContent";

// One live voice session with Gemini. Sound goes both ways at the same time.
pub struct LiveSession {
    socket: WebSocketStream<MaybeTlsStream<TcpStream>>,
}

// The things Gemini tells us during a call.
pub enum Event {
    Audio(Vec<u8>),
    CallerSaid(String),
    ReceptionistSaid(String),
    Interrupted,
    TurnOver,
    UseTools(Vec<ToolRequest>),
    CancelTools(Vec<String>),
}

pub struct ToolRequest {
    pub id: String,
    pub name: String,
    pub input: Value,
}

impl LiveSession {
    pub async fn open(
        api_key: &str,
        model: &str,
        instructions: &str,
        menu: &Value,
    ) -> Result<LiveSession, AppError> {
        // The address holds the key, so it must never be logged.
        let (socket, _) = connect_async(format!("{LIVE_URL}?key={api_key}"))
            .await
            .map_err(|_| AppError::Busy("could not reach the voice service".to_string()))?;
        let mut session = LiveSession { socket };

        session
            .send(json!({
                "setup": {
                    "model": format!("models/{model}"),
                    "generationConfig": { "responseModalities": ["AUDIO"] },
                    "systemInstruction": { "parts": [{ "text": instructions }] },
                    // We decide when the caller starts and stops speaking. See ears.rs.
                    "realtimeInputConfig": { "automaticActivityDetection": { "disabled": true } },
                    "tools": [{ "functionDeclarations": declare_tools(menu) }],
                    "inputAudioTranscription": {},
                    "outputAudioTranscription": {}
                }
            }))
            .await?;

        loop {
            let message = session.receive().await?;
            if message.get("setupComplete").is_some() {
                return Ok(session);
            }
        }
    }

    pub async fn send_audio(&mut self, sound: &[u8]) -> Result<(), AppError> {
        let audio = json!({ "data": STANDARD.encode(sound), "mimeType": "audio/pcm;rate=16000" });
        self.send(json!({ "realtimeInput": { "audio": audio } })).await
    }

    pub async fn caller_starts(&mut self) -> Result<(), AppError> {
        self.send(json!({ "realtimeInput": { "activityStart": {} } })).await
    }

    pub async fn caller_stops(&mut self) -> Result<(), AppError> {
        self.send(json!({ "realtimeInput": { "activityEnd": {} } })).await
    }

    // A note to the receptionist that asks for a reply, such as "say hello".
    pub async fn send_note(&mut self, text: &str) -> Result<(), AppError> {
        let turn = json!({ "role": "user", "parts": [{ "text": text }] });
        self.send(json!({ "clientContent": { "turns": [turn], "turnComplete": true } })).await
    }

    pub async fn send_result(&mut self, tool: &ToolRequest, result: Value) -> Result<(), AppError> {
        let response = match result.get("error") {
            Some(problem) => json!({ "error": problem }),
            None => json!({ "result": result }),
        };
        let answer = json!({ "id": tool.id, "name": tool.name, "response": response });
        self.send(json!({ "toolResponse": { "functionResponses": [answer] } })).await
    }

    pub async fn next(&mut self) -> Result<Vec<Event>, AppError> {
        Ok(read_events(&self.receive().await?))
    }

    async fn send(&mut self, message: Value) -> Result<(), AppError> {
        self.socket
            .send(Message::text(message.to_string()))
            .await
            .map_err(|error| AppError::Busy(format!("the voice service hung up: {error}")))
    }

    async fn receive(&mut self) -> Result<Value, AppError> {
        loop {
            let bytes = match self.socket.next().await {
                Some(Ok(Message::Text(text))) => text.as_bytes().to_vec(),
                Some(Ok(Message::Binary(bytes))) => bytes.to_vec(),
                Some(Ok(Message::Close(reason))) => {
                    let reason = reason.map(|r| format!("{} {}", r.code, r.reason));
                    return Err(AppError::Busy(format!(
                        "the voice service hung up: {}",
                        reason.unwrap_or_default()
                    )));
                }
                Some(Ok(_)) => continue,
                Some(Err(error)) => {
                    return Err(AppError::Busy(format!("the voice service failed: {error}")));
                }
                None => return Err(AppError::Busy("the voice service hung up".to_string())),
            };
            return serde_json::from_slice(&bytes)
                .map_err(|error| AppError::Internal(format!("unreadable voice message: {error}")));
        }
    }
}

// One message can hold several things at once, so all of them are read.
fn read_events(message: &Value) -> Vec<Event> {
    let mut events = Vec::new();
    let content = &message["serverContent"];

    // An interruption comes first, so old sound is dropped before anything new plays.
    if content["interrupted"] == true {
        events.push(Event::Interrupted);
    }
    if let Some(text) = content["inputTranscription"]["text"].as_str() {
        events.push(Event::CallerSaid(text.to_string()));
    }
    for part in content["modelTurn"]["parts"].as_array().into_iter().flatten() {
        let sound = part["inlineData"]["data"].as_str().and_then(|data| STANDARD.decode(data).ok());
        if let Some(sound) = sound {
            events.push(Event::Audio(sound));
        }
    }
    if let Some(text) = content["outputTranscription"]["text"].as_str() {
        events.push(Event::ReceptionistSaid(text.to_string()));
    }
    if let Some(calls) = message["toolCall"]["functionCalls"].as_array() {
        let tools = calls.iter().map(|call| ToolRequest {
            id: call["id"].as_str().unwrap_or_default().to_string(),
            name: call["name"].as_str().unwrap_or_default().to_string(),
            input: call["args"].clone(),
        });
        events.push(Event::UseTools(tools.collect()));
    }
    if let Some(ids) = message["toolCallCancellation"]["ids"].as_array() {
        let ids = ids.iter().filter_map(|id| id.as_str().map(str::to_string));
        events.push(Event::CancelTools(ids.collect()));
    }
    if content["turnComplete"] == true {
        events.push(Event::TurnOver);
    }
    events
}

// The same menu as the chat, in the shape the voice service wants. BLOCKING makes the
// receptionist wait for the real answer instead of talking while it is looked up.
fn declare_tools(menu: &Value) -> Vec<Value> {
    menu.as_array()
        .into_iter()
        .flatten()
        .map(|tool| {
            let mut declaration = json!({
                "name": tool["name"],
                "description": tool["description"],
                "behavior": "BLOCKING"
            });
            let parameters = &tool["parameters"];
            if parameters["properties"].as_object().is_some_and(|fields| !fields.is_empty()) {
                declaration["parameters"] = capital_types(parameters);
            }
            declaration
        })
        .collect()
}

fn capital_types(schema: &Value) -> Value {
    let mut schema = schema.clone();
    if let Some(kind) = schema["type"].as_str() {
        schema["type"] = json!(kind.to_uppercase());
    }
    if let Some(fields) = schema.get_mut("properties").and_then(Value::as_object_mut) {
        for field in fields.values_mut() {
            *field = capital_types(field);
        }
    }
    schema
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_tool_waits_for_its_answer() {
        let menu = crate::tools::menu_for(&[]);
        let tools = declare_tools(&menu);

        assert_eq!(tools.len(), menu.as_array().unwrap().len());
        assert!(tools.iter().all(|tool| tool["behavior"] == "BLOCKING"));

        // A tool with no details must leave the empty list out.
        assert!(tools[0].get("parameters").is_none());

        let booking = tools.iter().find(|tool| tool["name"] == "prepare_booking").unwrap();
        assert_eq!(booking["parameters"]["type"], "OBJECT");
        assert_eq!(booking["parameters"]["properties"]["phone"]["type"], "STRING");
    }

    #[test]
    fn one_message_can_hold_several_things() {
        let events = read_events(&json!({ "serverContent": {
            "modelTurn": { "parts": [
                { "inlineData": { "data": "AAE=" } }, { "inlineData": { "data": "AgM=" } }
            ] },
            "outputTranscription": { "text": "Hello" },
            "turnComplete": true
        } }));

        assert!(matches!(&events[0], Event::Audio(sound) if sound == &[0, 1]));
        assert!(matches!(&events[1], Event::Audio(sound) if sound == &[2, 3]));
        assert!(matches!(&events[2], Event::ReceptionistSaid(text) if text == "Hello"));
        assert!(matches!(&events[3], Event::TurnOver));
    }
}
