use serde_json::{json, Value};
use sqlx::PgPool;

use crate::actions;
use crate::agent_db;
use crate::appointments;
use crate::db;
use crate::error::AppError;
use crate::gemini::Gemini;
use crate::library;
use crate::requests::{self, Job};
use crate::schedule;

const DAYS: [&str; 7] = [
    "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday",
];

const OTHER_JOB: &str = "Something else";

// Which conversation a tool is working for, and how far along it is.
pub struct Call<'a> {
    pub pool: &'a PgPool,
    pub gemini: &'a Gemini,
    pub conversation_id: &'a str,
    pub turn: i64,
}

// The menu of tools Gemini may ask for, with the clinic's own list of jobs filled in.
pub async fn menu(pool: &PgPool) -> Result<Value, AppError> {
    Ok(menu_for(&requests::jobs(pool).await?))
}

pub fn menu_for(jobs: &[Job]) -> Value {
    let mut menu = basic_menu();
    let request_human = menu
        .as_array_mut()
        .into_iter()
        .flatten()
        .find(|tool| tool["name"] == "request_human");

    if let Some(tool) = request_human.filter(|_| !jobs.is_empty()) {
        let mut names: Vec<&str> = jobs.iter().map(|job| job.name.as_str()).collect();
        names.push(OTHER_JOB);
        let meanings: Vec<String> =
            jobs.iter().map(|job| format!("{}: {}", job.name, job.description)).collect();

        let parameters = &mut tool["parameters"];
        parameters["properties"]["job"] = json!({
            "type": "string",
            "enum": names,
            "description": format!(
                "What kind of help they need. {}. Use {OTHER_JOB} if none of these fit.",
                meanings.join(". ")
            ),
        });
        parameters["required"] = json!(["customer_name", "phone", "reason", "job"]);
    }
    menu
}

fn basic_menu() -> Value {
    json!([
        {
            "type": "function",
            "name": "list_services",
            "description": "List every service the business offers, with its price in US dollars and how long it takes.",
            "parameters": { "type": "object", "properties": {} }
        },
        {
            "type": "function",
            "name": "get_opening_hours",
            "description": "Get the opening and closing time for each day of the week.",
            "parameters": { "type": "object", "properties": {} }
        },
        {
            "type": "function",
            "name": "search_documents",
            "description": "Search the clinic's own documents, for example its policies, aftercare or what to bring. Not for prices, services, opening hours or free times.",
            "parameters": {
                "type": "object",
                "properties": {
                    "question": { "type": "string", "description": "What the caller wants to know, as a full question." }
                },
                "required": ["question"]
            }
        },
        {
            "type": "function",
            "name": "check_availability",
            "description": "Get the free appointment start times for one service on one date. An empty list means nothing is free that day.",
            "parameters": {
                "type": "object",
                "properties": {
                    "service": {
                        "type": "string",
                        "description": "The service name, exactly as list_services gives it."
                    },
                    "date": {
                        "type": "string",
                        "description": "The date as YYYY-MM-DD, for example 2027-02-02."
                    }
                },
                "required": ["service", "date"]
            }
        },
        {
            "type": "function",
            "name": "prepare_booking",
            "description": "Check booking details before booking. This does NOT book anything. Never guess a detail: if the caller has not said the service, day, time, name or phone number, ask them first.",
            "parameters": {
                "type": "object",
                "properties": {
                    "service": {
                        "type": "string",
                        "description": "The service name, exactly as list_services gives it."
                    },
                    "customer_name": { "type": "string", "description": "The caller's full name." },
                    "phone": { "type": "string", "description": "The caller's phone number." },
                    "starts_at": {
                        "type": "string",
                        "description": "The start time, copied exactly from check_availability, for example 2027-02-02T10:00:00-05:00."
                    }
                },
                "required": ["service", "customer_name", "phone", "starts_at"]
            }
        },
        {
            "type": "function",
            "name": "find_appointments",
            "description": "Find a caller's upcoming appointments by phone number. Gives the appointment_id needed to move or cancel.",
            "parameters": {
                "type": "object",
                "properties": {
                    "phone": { "type": "string", "description": "The phone number the caller booked with." }
                },
                "required": ["phone"]
            }
        },
        {
            "type": "function",
            "name": "prepare_move",
            "description": "Check a new time for an existing appointment. This does NOT move anything.",
            "parameters": {
                "type": "object",
                "properties": {
                    "phone": { "type": "string", "description": "The phone number the caller booked with." },
                    "appointment_id": { "type": "integer", "description": "The id from find_appointments." },
                    "new_starts_at": {
                        "type": "string",
                        "description": "The new start time, copied exactly from check_availability."
                    }
                },
                "required": ["phone", "appointment_id", "new_starts_at"]
            }
        },
        {
            "type": "function",
            "name": "prepare_cancel",
            "description": "Check which appointment the caller wants to cancel. This does NOT cancel anything.",
            "parameters": {
                "type": "object",
                "properties": {
                    "phone": { "type": "string", "description": "The phone number the caller booked with." },
                    "appointment_id": { "type": "integer", "description": "The id from find_appointments." }
                },
                "required": ["phone", "appointment_id"]
            }
        },
        {
            "type": "function",
            "name": "confirm",
            "description": "Carry out the booking, move or cancellation that was just prepared. Only use this after the caller has heard the details and said yes.",
            "parameters": { "type": "object", "properties": {} }
        },
        {
            "type": "function",
            "name": "request_human",
            "description": "Ask a member of the team to call the caller back. Use it when the caller asks for a person, is upset, or needs something you cannot do.",
            "parameters": {
                "type": "object",
                "properties": {
                    "customer_name": { "type": "string", "description": "The caller's full name." },
                    "phone": { "type": "string", "description": "The number to call back." },
                    "reason": { "type": "string", "description": "What they need, in one short sentence." }
                },
                "required": ["customer_name", "phone", "reason"]
            }
        },
        {
            "type": "function",
            "name": "keep_in_touch",
            "description": "Save the details of a caller who is interested but not ready to book, so the team can follow up. Only use it after they agree to leave their name and number.",
            "parameters": {
                "type": "object",
                "properties": {
                    "customer_name": { "type": "string", "description": "The caller's full name." },
                    "phone": { "type": "string", "description": "The caller's phone number." },
                    "interest": { "type": "string", "description": "What they are interested in, in a few words." }
                },
                "required": ["customer_name", "phone", "interest"]
            }
        }
    ])
}

// Runs one tool. Problems come back as data, so Gemini can explain them to the caller.
pub async fn run(call: &Call<'_>, name: &str, input: &Value) -> Value {
    // Only the name is logged, because the input can hold a phone number.
    tracing::info!("tool: {name}");

    let result = match try_run(call, name, input).await {
        Ok(result) => result,
        Err(error) => {
            let (_, message) = error.explain();
            json!({ "error": message })
        }
    };

    // The full record goes in the database. A failed log must not stop the caller.
    let logged = agent_db::log_tool(call.pool, call.conversation_id, name, input, &result).await;
    if let Err(error) = logged {
        tracing::error!("could not log a tool call: {error}");
    }

    result
}

async fn try_run(call: &Call<'_>, name: &str, input: &Value) -> Result<Value, AppError> {
    let pool = call.pool;

    match name {
        "list_services" => Ok(json!(db::list_services(pool).await?)),
        "get_opening_hours" => opening_hours(pool).await,
        "search_documents" => {
            let question: String = text(input, "question")?.trim().chars().take(500).collect();
            library::search(pool, call.gemini, &question).await
        }
        "check_availability" => {
            let service = text(input, "service")?;
            let date = text(input, "date")?
                .parse()
                .map_err(|_| AppError::BadRequest("the date must be YYYY-MM-DD".to_string()))?;

            Ok(json!(schedule::free_slots(pool, service, date).await?))
        }
        "find_appointments" => {
            Ok(json!(appointments::upcoming(pool, text(input, "phone")?).await?))
        }
        "prepare_booking" => actions::prepare(call, "book", input).await,
        "prepare_move" => actions::prepare(call, "move", input).await,
        "prepare_cancel" => actions::prepare(call, "cancel", input).await,
        "confirm" => actions::confirm(call).await,
        "request_human" => actions::request_human(call, input).await,
        "keep_in_touch" => actions::keep_in_touch(call, input).await,
        _ => Err(AppError::BadRequest(format!("there is no tool called '{name}'"))),
    }
}

pub async fn opening_hours(pool: &PgPool) -> Result<Value, AppError> {
    let open_days = db::weekly_hours(pool).await?;

    let week: Vec<Value> = DAYS
        .iter()
        .zip(1..)
        .map(|(day, number)| match open_days.iter().find(|row| row.0 == number) {
            Some((_, opens, closes)) => json!({ "day": day, "opens": opens, "closes": closes }),
            None => json!({ "day": day, "closed": true }),
        })
        .collect();

    Ok(json!(week))
}

pub fn text<'a>(input: &'a Value, field: &str) -> Result<&'a str, AppError> {
    input[field]
        .as_str()
        .ok_or_else(|| AppError::BadRequest(format!("'{field}' is missing")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_receptionist_can_only_pick_real_jobs() {
        let job = Job { id: 1, name: "Billing".to_string(), description: "Refunds".to_string() };
        let find = |menu: Value| {
            let tools = menu.as_array().unwrap().clone();
            tools.into_iter().find(|tool| tool["name"] == "request_human").unwrap()
        };

        let tool = find(menu_for(&[job]));
        assert_eq!(tool["parameters"]["properties"]["job"]["enum"], json!(["Billing", OTHER_JOB]));

        let without = find(menu_for(&[]));
        assert!(without["parameters"]["properties"].get("job").is_none());
    }

    #[test]
    fn missing_details_are_refused() {
        assert!(text(&json!({}), "service").is_err());
    }
}
