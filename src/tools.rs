use serde_json::{json, Value};
use sqlx::PgPool;

use crate::db;
use crate::error::AppError;
use crate::schedule;

const DAYS: [&str; 7] = [
    "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday",
];

// The menu of tools Gemini may ask for.
pub fn menu() -> Value {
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
        }
    ])
}

// Runs one tool. Problems come back as data, so Gemini can explain them to the caller.
pub async fn run(pool: &PgPool, name: &str, input: &Value) -> Value {
    tracing::info!("tool: {name} {input}");

    match try_run(pool, name, input).await {
        Ok(result) => result,
        Err(error) => {
            let (_, message) = error.explain();
            json!({ "error": message })
        }
    }
}

async fn try_run(pool: &PgPool, name: &str, input: &Value) -> Result<Value, AppError> {
    match name {
        "list_services" => Ok(json!(db::list_services(pool).await?)),
        "get_opening_hours" => opening_hours(pool).await,
        "check_availability" => {
            let service = text(input, "service")?;
            let date = text(input, "date")?
                .parse()
                .map_err(|_| AppError::BadRequest("the date must be YYYY-MM-DD".to_string()))?;

            Ok(json!(schedule::free_slots(pool, service, date).await?))
        }
        _ => Err(AppError::BadRequest(format!("there is no tool called '{name}'"))),
    }
}

async fn opening_hours(pool: &PgPool) -> Result<Value, AppError> {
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

fn text<'a>(input: &'a Value, field: &str) -> Result<&'a str, AppError> {
    input[field]
        .as_str()
        .ok_or_else(|| AppError::BadRequest(format!("'{field}' is missing")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_details_are_refused() {
        assert!(text(&json!({}), "service").is_err());
    }
}