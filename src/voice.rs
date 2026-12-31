use std::{collections::VecDeque, sync::Arc, time::Duration};

use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        State,
    },
    http::{HeaderMap, HeaderValue},
    response::Response,
    routing::get,
    Router,
};
use serde_json::{json, Value};
use tokio::{sync::Semaphore, time::Instant};

use crate::chat::Agent;
use crate::db;
use crate::ears::{Ears, Heard};
use crate::error::AppError;
use crate::live::{Event, LiveSession, ToolRequest};
use crate::tools;

// These two limits keep a stranger from running up the bill.
const CALLS_AT_ONCE: usize = 3;
const LONGEST_CALL: Duration = Duration::from_secs(4 * 60);

// How long to wait for the words of a "yes" that we can hear but can't read yet.
const WAIT_FOR_WORDS: Duration = Duration::from_secs(2);

const SPOKEN_RULES: &str = " This is a voice call, so speak naturally and never read out symbols or lists. \
    Ask for one thing at a time. When you read back a phone number, say it digit by digit. \
    If you didn't hear something clearly, ask them to say it again.";

const GREET: &str = "A caller has just connected. Say hello, say which business this is, \
    mention that you are an AI receptionist, and ask how you can help.";

#[derive(Clone)]
pub struct Phone {
    pub agent: Agent,
    pub api_key: String,
    pub model: String,
    pub web_origin: String,
    lines: Arc<Semaphore>,
}

impl Phone {
    pub fn new(agent: Agent, api_key: String, model: String, web_origin: String) -> Phone {
        Phone { agent, api_key, model, web_origin, lines: Arc::new(Semaphore::new(CALLS_AT_ONCE)) }
    }
}

pub fn router(phone: Phone) -> Router {
    Router::new().route("/voice", get(answer)).with_state(phone)
}

async fn answer(
    State(phone): State<Phone>,
    headers: HeaderMap,
    upgrade: WebSocketUpgrade,
) -> Result<Response, AppError> {
    if !is_our_website(&headers, &phone.web_origin) {
        return Err(AppError::Forbidden("calls must come from our website".to_string()));
    }
    phone.agent.limits.call(&headers).await?;
    Ok(upgrade.max_message_size(64 * 1024).on_upgrade(|browser| take_call(phone, browser)))
}

// Only our own website may start a call from someone's browser. Online, the website and this
// server share one address. On your computer they don't, so that address is a setting.
fn is_our_website(headers: &HeaderMap, web_origin: &str) -> bool {
    let read = |name| headers.get(name).and_then(|value: &HeaderValue| value.to_str().ok());
    let Some(origin) = read("origin") else { return false };
    let same_address = ["x-forwarded-host", "host"]
        .into_iter()
        .filter_map(read)
        .any(|host| origin.strip_prefix("https://") == Some(host));

    origin == web_origin || same_address
}

async fn take_call(phone: Phone, mut browser: WebSocket) {
    let reason = match phone.lines.clone().try_acquire_owned() {
        Err(_) => "busy",
        Ok(_line) => match hold_call(&phone, &mut browser).await {
            Ok(reason) => reason,
            Err(error) => {
                let (_, message) = error.explain();
                tracing::warn!("a voice call ended early: {message}");
                "problem"
            }
        },
    };
    // If the caller has already gone, there is nobody to tell.
    let _ = tell(&mut browser, json!({ "type": "ended", "reason": reason })).await;
    let _ = browser.send(Message::Close(None)).await;
}

// Keeps track of who has said what.
#[derive(Default)]
struct Talk {
    caller: String,
    receptionist: String,
    // Goes up when the caller speaks after the receptionist has finished.
    turn: i64,
    waiting_for_caller: bool,
    // We heard a voice ourselves since the receptionist finished.
    voice_heard: bool,
}

impl Talk {
    fn caller_said(&mut self, words: &str) {
        self.caller.push_str(words);
        // Both are needed: a voice we heard, and words in it. Words that arrive while the
        // receptionist is still talking belong to what the caller said before.
        if self.waiting_for_caller && self.voice_heard && words.chars().any(char::is_alphanumeric) {
            self.turn += 1;
            self.waiting_for_caller = false;
        }
    }

    fn receptionist_finished(&mut self, caller_is_speaking: bool) {
        self.waiting_for_caller = true;
        self.voice_heard = caller_is_speaking;
    }

    // A "yes" can be acted on before its words arrive. Everything else is ready at once.
    fn is_ready_for(&self, tool: &ToolRequest) -> bool {
        tool.name != "confirm" || !self.waiting_for_caller
    }
}

async fn hold_call(phone: &Phone, browser: &mut WebSocket) -> Result<&'static str, AppError> {
    let pool = &phone.agent.pool;
    let conversation_id = db::start_call(pool).await?;

    let briefing = phone
        .agent
        .briefing(&tools::Call {
            pool,
            gemini: &phone.agent.gemini,
            conversation_id: &conversation_id,
            turn: 0,
        })
        .await?;
    let instructions = format!("{briefing}{SPOKEN_RULES}");

    let menu = tools::menu(pool).await?;
    let opening = LiveSession::open(&phone.api_key, &phone.model, &instructions, &menu);
    let mut gemini = tokio::time::timeout(Duration::from_secs(12), opening)
        .await
        .map_err(|_| AppError::Busy("the voice service took too long".to_string()))??;

    tell(browser, json!({ "type": "ready" })).await?;
    gemini.send_note(GREET).await?;

    let mut talk = Talk::default();
    let mut ears = Ears::default();
    let ended =
        converse(phone, browser, &mut gemini, &conversation_id, &mut talk, &mut ears).await;

    // No words are logged, only enough to tell a quiet microphone from a deaf receptionist.
    tracing::info!(
        "voice call over: listened for {:.0?}, heard the caller speak {} times, understood {} \
         answers, loudest sound {:.3}",
        ears.listened_for(),
        ears.times_spoken,
        talk.turn,
        ears.loudest
    );

    // However the call ended, keep the last words.
    save(phone, &conversation_id, &mut talk).await;
    ended
}

async fn converse(
    phone: &Phone,
    browser: &mut WebSocket,
    gemini: &mut LiveSession,
    conversation_id: &str,
    talk: &mut Talk,
    ears: &mut Ears,
) -> Result<&'static str, AppError> {
    let pool = &phone.agent.pool;
    let hang_up_at = Instant::now() + LONGEST_CALL;
    let mut tools_waiting: VecDeque<ToolRequest> = VecDeque::new();
    let mut words_due = Instant::now();
    // When the sound we have sent so far will finish playing.
    let mut talking_until = Instant::now();

    loop {
        // Use every tool that is ready, in the order Gemini asked.
        while let Some(tool) = tools_waiting.front() {
            if !talk.is_ready_for(tool) && Instant::now() < words_due {
                break;
            }
            let call = tools::Call {
                pool,
                gemini: &phone.agent.gemini,
                conversation_id,
                turn: talk.turn,
            };
            let result = tools::run(&call, &tool.name, &tool.input).await;
            gemini.send_result(tool, result).await?;
            tools_waiting.pop_front();
        }

        tokio::select! {
            heard = browser.recv() => match heard {
                Some(Ok(Message::Binary(sound))) => {
                    match ears.listen(&sound, Instant::now() < talking_until) {
                        Heard::Nothing => {}
                        Heard::Started(sound) => {
                            // The browser stops playing when it hears this, too.
                            talking_until = Instant::now();
                            talk.voice_heard = true;
                            gemini.caller_starts().await?;
                            gemini.send_audio(&sound).await?;
                            tell(browser, json!({ "type": "hearing" })).await?;
                        }
                        Heard::Speech => gemini.send_audio(&sound).await?,
                        Heard::Stopped => {
                            gemini.caller_stops().await?;
                            tell(browser, json!({ "type": "thinking" })).await?;
                        }
                    }
                }
                Some(Ok(Message::Close(_))) | Some(Err(_)) | None => return Ok("hung up"),
                Some(Ok(_)) => {}
            },
            events = gemini.next() => {
                for event in events? {
                    match event {
                        Event::Audio(sound) => {
                            // 24,000 samples a second, two bytes each.
                            let length = Duration::from_millis(sound.len() as u64 / 48);
                            talking_until = talking_until.max(Instant::now()) + length;
                            // If this fails, the next look at the browser ends the call.
                            let _ = browser.send(Message::Binary(sound.into())).await;
                        }
                        Event::CallerSaid(words) => {
                            talk.caller_said(&words);
                            tell(browser, json!({ "type": "caller", "text": words })).await?;
                        }
                        Event::ReceptionistSaid(words) => {
                            talk.receptionist.push_str(&words);
                            tell(browser, json!({ "type": "receptionist", "text": words })).await?;
                        }
                        Event::Interrupted => {
                            talking_until = Instant::now();
                            talk.receptionist_finished(ears.is_speaking());
                            save(phone, conversation_id, talk).await;
                            tell(browser, json!({ "type": "interrupted" })).await?;
                        }
                        Event::TurnOver => {
                            talk.receptionist_finished(ears.is_speaking());
                            save(phone, conversation_id, talk).await;
                            tell(browser, json!({ "type": "turn" })).await?;
                        }
                        Event::UseTools(requests) => {
                            words_due = Instant::now() + WAIT_FOR_WORDS;
                            tools_waiting.extend(requests);
                        }
                        Event::CancelTools(ids) => {
                            tools_waiting.retain(|tool| !ids.contains(&tool.id));
                        }
                    }
                }
            }
            _ = tokio::time::sleep_until(words_due), if !tools_waiting.is_empty() => {}
            _ = tokio::time::sleep_until(hang_up_at) => return Ok("time"),
        }
    }
}

// Saves the words so far, so the call shows up in Conversations like any chat.
async fn save(phone: &Phone, conversation_id: &str, talk: &mut Talk) {
    let words = [
        ("caller", std::mem::take(&mut talk.caller)),
        ("receptionist", std::mem::take(&mut talk.receptionist)),
    ];
    for (speaker, body) in words {
        let body = body.trim();
        if body.is_empty() {
            continue;
        }
        // A call should carry on even if one line of it can't be saved.
        let saved = db::save_message(&phone.agent.pool, conversation_id, speaker, body).await;
        if let Err(error) = saved {
            tracing::error!("could not save part of a call: {error}");
        }
    }
}

async fn tell(browser: &mut WebSocket, event: Value) -> Result<(), AppError> {
    browser
        .send(Message::Text(event.to_string().into()))
        .await
        .map_err(|_| AppError::BadRequest("the caller has gone".to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_our_website_can_call() {
        let ours = "http://localhost:3000";
        let headers = |origin: &str, host: &str| {
            let mut headers = HeaderMap::new();
            headers.insert("origin", origin.parse().unwrap());
            headers.insert("host", host.parse().unwrap());
            headers
        };
        assert!(is_our_website(&headers(ours, "127.0.0.1:8080"), ours));
        assert!(is_our_website(&headers("https://bsd.example", "bsd.example"), ours));
        assert!(!is_our_website(&headers("https://other.example", "bsd.example"), ours));
        assert!(!is_our_website(&headers("https://bsd.example.other.example", "bsd.example"), ours));
        assert!(!is_our_website(&HeaderMap::new(), ours));
    }

    #[test]
    fn only_words_after_the_read_back_count_as_an_answer() {
        let mut talk = Talk::default();

        // Late words from before, while the receptionist is still reading the details.
        talk.caller_said(" at ten please");
        assert_eq!(talk.turn, 0);

        // Words we never heard anyone say.
        talk.receptionist_finished(false);
        talk.caller_said("yes");
        assert_eq!(talk.turn, 0);

        talk.voice_heard = true;
        talk.caller_said(" ... ");
        assert_eq!(talk.turn, 0);

        talk.caller_said("yes");
        talk.caller_said(" please");
        assert_eq!(talk.turn, 1);
    }

    #[test]
    fn only_a_confirm_waits_for_the_words() {
        let tool = |name: &str| ToolRequest {
            id: String::new(),
            name: name.to_string(),
            input: Value::Null,
        };
        let talk = Talk { waiting_for_caller: true, ..Talk::default() };

        assert!(talk.is_ready_for(&tool("list_services")));
        assert!(!talk.is_ready_for(&tool("confirm")));
    }
}
