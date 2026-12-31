use chrono_tz::Tz;
use serde_json::{json, Value};
use sqlx::PgPool;

use crate::appointments;
use crate::db::{self, PendingBooking};
use crate::error::AppError;
use crate::models::BookingRequest;
use crate::schedule;

const DAYS: [&str; 7] = [
    "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday",
];

// Which conversation a tool is working for, and how far along it is.
pub struct Call<'a> {
    pub pool: &'a PgPool,
    pub conversation_id: &'a str,
    pub turn: i64,
}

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
            "name": "confirm_booking",
            "description": "Book the appointment from prepare_booking. Only use this after the caller has heard the details and said yes.",
            "parameters": { "type": "object", "properties": {} }
        }
    ])
}

// Runs one tool. Problems come back as data, so Gemini can explain them to the caller.
pub async fn run(call: &Call<'_>, name: &str, input: &Value) -> Value {
    // Only the name is logged, because the input can hold a phone number.
    tracing::info!("tool: {name}");

    match try_run(call, name, input).await {
        Ok(result) => result,
        Err(error) => {
            let (_, message) = error.explain();
            json!({ "error": message })
        }
    }
}

async fn try_run(call: &Call<'_>, name: &str, input: &Value) -> Result<Value, AppError> {
    let pool = call.pool;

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
        "prepare_booking" => prepare(call, input).await,
        "confirm_booking" => confirm(call).await,
        _ => Err(AppError::BadRequest(format!("there is no tool called '{name}'"))),
    }
}


// Step one: check the details and remember them. Nothing is booked yet.
async fn prepare(call: &Call<'_>, input: &Value) -> Result<Value, AppError> {
    let request: BookingRequest = serde_json::from_value(input.clone()).map_err(|_| {
        AppError::BadRequest(
            "this needs service, customer_name, phone, and starts_at copied from check_availability"
                .to_string(),
        )
    })?;

    if request.customer_name.trim().is_empty() {
        return Err(AppError::BadRequest("we need the customer's name".to_string()));
    }
    let phone = appointments::clean_phone(&request.phone)?;

    let timezone = schedule::load_timezone(call.pool).await?;

    if db::already_booked(call.pool, &phone, &request.service, request.starts_at).await? {
        return Ok(json!({ "booked": true, "note": "This caller already has this appointment." }));
    }

    let local = request.starts_at.with_timezone(&timezone);
    let day = schedule::free_slots(call.pool, &request.service, local.date_naive()).await?;

    if !day.slots.contains(&local) {
        return Err(AppError::Conflict("that time is not free".to_string()));
    }

    let mut booking = PendingBooking {
        service: day.service,
        customer_name: request.customer_name.trim().to_string(),
        phone,
        starts_at: request.starts_at,
        turn: call.turn,
    };

    // If the caller has already heard these same details, don't start the wait again.
    if let Some(earlier) = db::load_pending(call.pool, call.conversation_id).await? {
        let same = earlier.service == booking.service
            && earlier.phone == booking.phone
            && earlier.starts_at == booking.starts_at
            && earlier.customer_name.to_lowercase() == booking.customer_name.to_lowercase();

        if same {
            booking.turn = earlier.turn;
        }
    }
    db::save_pending(call.pool, call.conversation_id, &booking).await?;

    let next = if booking.turn < call.turn {
        "The caller has already heard these details. If they just said yes, use confirm_booking now."
    } else {
        "Read these details to the caller, ask if they are right, and wait for the answer."
    };

    Ok(json!({ "booked": false, "read_back": describe(&booking, timezone), "next": next }))
}

// Reminds the AI where a booking has got to, because it can't see its earlier tool use.
pub async fn booking_note(call: &Call<'_>) -> Result<String, AppError> {
    let Some(booking) = db::load_pending(call.pool, call.conversation_id).await? else {
        return Ok(String::new());
    };

    let timezone = schedule::load_timezone(call.pool).await?;
    let details = describe(&booking, timezone);
    let done =
        db::already_booked(call.pool, &booking.phone, &booking.service, booking.starts_at).await?;

    Ok(if done {
        format!(" Already booked in this conversation: {details}. Don't book it again.")
    } else {
        format!(
            " Waiting for the caller to agree to: {details}. \
             If they say yes, use confirm_booking straight away. \
             If they change something, use prepare_booking with the new details."
        )
    })
}
   
// Step two: book it, but only if the caller has replied since hearing the details.
async fn confirm(call: &Call<'_>) -> Result<Value, AppError> {
    let booking = db::load_pending(call.pool, call.conversation_id)
        .await?
        .ok_or_else(|| AppError::BadRequest("use prepare_booking first".to_string()))?;

    if booking.turn >= call.turn {
        return Err(AppError::BadRequest(
            "not booked: read the details to the caller and wait for them to say yes".to_string(),
        ));
    }

    let request = BookingRequest {
        service: booking.service.clone(),
        customer_name: booking.customer_name.clone(),
        phone: booking.phone.clone(),
        starts_at: booking.starts_at,
    };

    match appointments::book(call.pool, request).await {
        Ok(_) => {}
        // If this same caller already has this exact slot, an earlier try worked.
        Err(AppError::Conflict(message)) => {
            let ours = db::already_booked(
                call.pool,
                &booking.phone,
                &booking.service,
                booking.starts_at,
            )
            .await?;

            if !ours {
                return Err(AppError::Conflict(message));
            }
        }
        Err(error) => return Err(error),
    }

    let timezone = schedule::load_timezone(call.pool).await?;
    Ok(json!({ "booked": true, "details": describe(&booking, timezone) }))
}

fn describe(booking: &PendingBooking, timezone: Tz) -> String {
    let when = booking.starts_at.with_timezone(&timezone);

    format!(
        "{} for {}, {}, phone {}",
        booking.service,
        booking.customer_name,
        when.format("%A %-d %B at %-I:%M %p"),
        booking.phone,
    )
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