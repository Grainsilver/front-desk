use chrono::{DateTime, Timelike, Utc};
use chrono_tz::Tz;
use serde_json::{json, Value};

use crate::agent_db::{self, PendingAction};
use crate::appointments;
use crate::db;
use crate::error::AppError;
use crate::leads;
use crate::models::{BookingRequest, RescheduleRequest, UpcomingAppointment};
use crate::requests;
use crate::schedule;
use crate::tools::{text, Call};

// ---- Step one: check the details and remember them. Nothing changes yet. ----

pub async fn prepare(call: &Call<'_>, kind: &str, input: &Value) -> Result<Value, AppError> {
    let result = match kind {
        "move" => prepare_move(call, input).await,
        "cancel" => prepare_cancel(call, input).await,
        _ => prepare_booking(call, input).await,
    };

    // If the new request fails, a later "yes" must not carry out an older one.
    if result.is_err() {
        agent_db::forget_pending(call.pool, call.conversation_id).await?;
    }

    result
}

async fn prepare_booking(call: &Call<'_>, input: &Value) -> Result<Value, AppError> {
    let service = text(input, "service")?;
    let customer_name = text(input, "customer_name")?.trim();
    let phone = appointments::clean_phone(text(input, "phone")?)?;
    let starts_at = time(input, "starts_at")?;

    if customer_name.is_empty() {
        return Err(AppError::BadRequest("we need the customer's name".to_string()));
    }

    if db::already_booked(call.pool, &phone, service, starts_at).await? {
        return Ok(json!({ "done": true, "note": "This caller already has this appointment." }));
    }

    // Saved before the time is checked, so nobody is lost because a slot was taken.
    save_lead(call, customer_name, &phone, service).await;

    let timezone = schedule::load_timezone(call.pool).await?;
    let local = starts_at.with_timezone(&timezone);
    let day = schedule::free_slots(call.pool, service, local.date_naive()).await?;

    if !day.slots.contains(&local) {
        return Err(AppError::Conflict("that time is not free".to_string()));
    }

    remember(
        call,
        timezone,
        PendingAction {
            kind: "book".to_string(),
            appointment_id: None,
            service: day.service,
            customer_name: customer_name.to_string(),
            phone,
            starts_at,
            turn: call.turn,
            done: false,
        },
    )
    .await
}

async fn prepare_cancel(call: &Call<'_>, input: &Value) -> Result<Value, AppError> {
    let phone = appointments::clean_phone(text(input, "phone")?)?;
    let appointment = find_own(call, &phone, input).await?;

    remember(
        call,
        appointment.starts_at.timezone(),
        PendingAction {
            kind: "cancel".to_string(),
            appointment_id: Some(appointment.id),
            service: appointment.service,
            customer_name: String::new(),
            phone,
            starts_at: appointment.starts_at.with_timezone(&Utc),
            turn: call.turn,
            done: false,
        },
    )
    .await
}

async fn prepare_move(call: &Call<'_>, input: &Value) -> Result<Value, AppError> {
    let phone = appointments::clean_phone(text(input, "phone")?)?;
    let appointment = find_own(call, &phone, input).await?;
    let starts_at = time(input, "new_starts_at")?;

    let current = db::find_booked(call.pool, appointment.id, &phone)
        .await?
        .ok_or_else(not_found)?;
    let ends_at = starts_at + (current.ends_at - current.starts_at);

    if starts_at <= Utc::now() {
        return Err(AppError::BadRequest("that time has already passed".to_string()));
    }
    if starts_at.minute() % 30 != 0 || starts_at.second() != 0 {
        return Err(AppError::BadRequest("appointments start on the hour or half hour".to_string()));
    }
    schedule::check_open(call.pool, starts_at, ends_at).await?;

    if !agent_db::is_free(call.pool, starts_at, ends_at, appointment.id).await? {
        return Err(AppError::Conflict("that time is not free".to_string()));
    }

    remember(
        call,
        appointment.starts_at.timezone(),
        PendingAction {
            kind: "move".to_string(),
            appointment_id: Some(appointment.id),
            service: appointment.service,
            customer_name: String::new(),
            phone,
            starts_at,
            turn: call.turn,
            done: false,
        },
    )
    .await
}

async fn remember(
    call: &Call<'_>,
    timezone: Tz,
    mut action: PendingAction,
) -> Result<Value, AppError> {
    // If the caller has already heard these same details, don't start the wait again.
    if let Some(earlier) = agent_db::load_pending(call.pool, call.conversation_id).await? {
        if !earlier.done && is_same(&earlier, &action) {
            action.turn = earlier.turn;
        }
    }
    agent_db::save_pending(call.pool, call.conversation_id, &action).await?;

    let next = if action.turn < call.turn {
        "The caller has already heard this. If they just said yes, use confirm now."
    } else {
        "Read this to the caller, ask if it is right, and wait for the answer."
    };

    Ok(json!({ "done": false, "read_back": describe(&action, timezone), "next": next }))
}

// ---- Step two: do it, but only if the caller has replied since hearing the details. ----

pub async fn confirm(call: &Call<'_>) -> Result<Value, AppError> {
    let mut action = agent_db::load_pending(call.pool, call.conversation_id)
        .await?
        .ok_or_else(|| AppError::BadRequest("there is nothing to confirm yet".to_string()))?;

    let timezone = schedule::load_timezone(call.pool).await?;
    let finished = json!({ "done": true, "details": describe(&action, timezone) });

    // Safe to repeat: a second "confirm" doesn't do the work twice.
    if action.done {
        return Ok(finished);
    }

    if action.turn >= call.turn {
        return Err(AppError::BadRequest(
            "not done: read the details to the caller and wait for them to say yes".to_string(),
        ));
    }

    match (action.kind.as_str(), action.appointment_id) {
        ("cancel", Some(id)) => {
            appointments::cancel(call.pool, id, &action.phone).await?;
        }
        ("move", Some(id)) => {
            let request = RescheduleRequest {
                phone: action.phone.clone(),
                starts_at: action.starts_at,
            };
            appointments::reschedule(call.pool, id, request).await?;
        }
        _ => {
            let request = BookingRequest {
                service: action.service.clone(),
                customer_name: action.customer_name.clone(),
                phone: action.phone.clone(),
                starts_at: action.starts_at,
                booked_by: None,
            };
            appointments::book(call.pool, request).await?;
            if let Err(error) = leads::mark_booked(call.pool, &action.phone).await {
                tracing::error!("could not mark a lead as booked: {error}");
            }
        }
    }

    action.done = true;
    agent_db::save_pending(call.pool, call.conversation_id, &action).await?;
    Ok(finished)
}

// ---- Asking for a person ----

pub async fn request_human(call: &Call<'_>, input: &Value) -> Result<Value, AppError> {
    let customer_name = text(input, "customer_name")?.trim();
    let phone = appointments::clean_phone(text(input, "phone")?)?;
    let reason: String = text(input, "reason")?.trim().chars().take(500).collect();

    if customer_name.is_empty() || reason.is_empty() {
        return Err(AppError::BadRequest("we need a name and a reason".to_string()));
    }

    // A job we don't know must not lose the request. An admin decides who takes it.
    let wanted = input["job"].as_str().unwrap_or_default().trim().to_lowercase();
    let job = requests::jobs(call.pool)
        .await?
        .into_iter()
        .find(|job| job.name.to_lowercase() == wanted);
    let job_id = job.as_ref().map(|job| job.id);

    requests::save(call.pool, call.conversation_id, customer_name, &phone, &reason, job_id).await?;
    save_lead(call, customer_name, &phone, &reason).await;

    Ok(json!({
        "done": true,
        "job": job.map(|job| job.name),
        "note": "Someone who looks after this will call them back. Don't promise a time.",
    }))
}

// ---- Interested, but not ready to book ----

pub async fn keep_in_touch(call: &Call<'_>, input: &Value) -> Result<Value, AppError> {
    let customer_name = text(input, "customer_name")?.trim();
    let phone = appointments::clean_phone(text(input, "phone")?)?;
    let interest = text(input, "interest")?.trim();

    if customer_name.is_empty() || interest.is_empty() {
        return Err(AppError::BadRequest("we need a name and what they want".to_string()));
    }

    save_lead(call, customer_name, &phone, interest).await;
    Ok(json!({ "done": true, "note": "The team has their details. Don't promise a time." }))
}

// A lead that can't be saved must never stop the caller from booking.
async fn save_lead(call: &Call<'_>, name: &str, phone: &str, interest: &str) {
    let interest: String = interest.trim().chars().take(200).collect();
    let saved = leads::save(call.pool, call.conversation_id, name, phone, &interest).await;
    if let Err(error) = saved {
        tracing::error!("could not save a lead: {error}");
    }
}

// Reminds the AI where things have got to, because it can't see its earlier tool use.
pub async fn note(call: &Call<'_>) -> Result<String, AppError> {
    let Some(action) = agent_db::load_pending(call.pool, call.conversation_id).await? else {
        return Ok(String::new());
    };

    let timezone = schedule::load_timezone(call.pool).await?;
    let details = describe(&action, timezone);

    Ok(if action.done {
        format!(" Already done in this conversation: {details}. Don't do it again.")
    } else {
        format!(
            " Waiting for the caller to agree to this: {details}. \
             If they say yes, use confirm straight away. \
             If they change something, prepare it again with the new details."
        )
    })
}

// ---- Helpers ----

async fn find_own(
    call: &Call<'_>,
    phone: &str,
    input: &Value,
) -> Result<UpcomingAppointment, AppError> {
    let id = input["appointment_id"].as_i64().ok_or_else(|| {
        AppError::BadRequest("appointment_id must come from find_appointments".to_string())
    })?;

    appointments::upcoming(call.pool, phone)
        .await?
        .into_iter()
        .find(|appointment| appointment.id == id)
        .ok_or_else(not_found)
}

fn not_found() -> AppError {
    AppError::NotFound("we couldn't find that appointment for this phone number".to_string())
}

fn time(input: &Value, field: &str) -> Result<DateTime<Utc>, AppError> {
    text(input, field)?.parse().map_err(|_| {
        AppError::BadRequest(format!("'{field}' must be copied exactly from check_availability"))
    })
}

fn is_same(a: &PendingAction, b: &PendingAction) -> bool {
    a.kind == b.kind
        && a.appointment_id == b.appointment_id
        && a.service == b.service
        && a.phone == b.phone
        && a.starts_at == b.starts_at
        && a.customer_name.to_lowercase() == b.customer_name.to_lowercase()
}

fn describe(action: &PendingAction, timezone: Tz) -> String {
    let when = action.starts_at.with_timezone(&timezone).format("%A %-d %B at %-I:%M %p");
    let service = &action.service;

    match action.kind.as_str() {
        "cancel" => format!("cancel the {service} on {when}"),
        "move" => format!("move the {service} to {when}"),
        _ => format!(
            "book a {service} for {}, {when}, phone {}",
            action.customer_name, action.phone
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn action(kind: &str, name: &str) -> PendingAction {
        PendingAction {
            kind: kind.to_string(),
            appointment_id: None,
            service: "cleaning".to_string(),
            customer_name: name.to_string(),
            phone: "5555550111".to_string(),
            starts_at: "2027-02-02T14:00:00Z".parse().unwrap(),
            turn: 0,
            done: false,
        }
    }

    #[test]
    fn capitals_in_a_name_are_the_same_booking() {
        assert!(is_same(&action("book", "Ada Cole"), &action("book", "ada cole")));
    }

    #[test]
    fn agreeing_to_book_is_not_agreeing_to_cancel() {
        assert!(!is_same(&action("book", "Ada Cole"), &action("cancel", "Ada Cole")));
    }
}
