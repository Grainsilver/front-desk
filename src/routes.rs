use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    middleware,
    routing::{get, post},
    Extension, Json, Router,
};
use sqlx::PgPool;

use crate::appointments;
use crate::catalog;
use crate::db;
use crate::error::AppError;
use crate::leads;
use crate::models::{
    Appointment, Availability, AvailabilityQuery, BookingRequest, CallerRequest, Health,
    RescheduleRequest, Service, UpcomingAppointment,
};
use crate::schedule;
use crate::staff::{self, StaffMember};

pub fn router(pool: PgPool) -> Router {
    // Customers book by talking to the receptionist. These are for staff only.
    let private = Router::new()
        .route("/appointments", post(book_appointment))
        .route("/appointments/find", post(find_appointments))
        .route("/appointments/{id}/cancel", post(cancel_appointment))
        .route("/appointments/{id}/reschedule", post(reschedule_appointment))
        .route_layer(middleware::from_fn_with_state(pool.clone(), staff::require_staff));

    Router::new()
        .route("/health", get(health))
        .route("/hello", get(hello))
        .route("/services", get(list_services))
        .route("/services/{name}", get(get_service))
        .route("/hours", get(list_hours))
        .route("/availability", get(get_availability))
        .merge(private)
        .with_state(pool)
}

async fn health(State(pool): State<PgPool>) -> Result<Json<Health>, AppError> {
    db::ping(&pool).await?;

    Ok(Json(Health {
        status: "ok".to_string(),
        service: "front-desk".to_string(),
        database: "connected".to_string(),
    }))
}

async fn hello() -> &'static str {
    "Hello, thanks for calling!"
}

async fn list_services(State(pool): State<PgPool>) -> Result<Json<Vec<Service>>, AppError> {
    let services = db::list_services(&pool).await?;
    Ok(Json(services))
}

async fn get_service(
    State(pool): State<PgPool>,
    Path(name): Path<String>,
) -> Result<Json<Service>, AppError> {
    let service = catalog::find_service(&pool, &name).await?;
    Ok(Json(service))
}

async fn get_availability(
    State(pool): State<PgPool>,
    Query(query): Query<AvailabilityQuery>,
) -> Result<Json<Availability>, AppError> {
    let availability = schedule::free_slots(&pool, &query.service, query.date).await?;
    Ok(Json(availability))
}

async fn book_appointment(
    State(pool): State<PgPool>,
    Extension(staff): Extension<StaffMember>,
    Json(mut request): Json<BookingRequest>,
) -> Result<(StatusCode, Json<Appointment>), AppError> {
    request.booked_by = Some(staff.id);
    let phone = appointments::clean_phone(&request.phone)?;
    let appointment = appointments::book(&pool, request).await?;
    if let Err(error) = leads::mark_booked(&pool, &phone).await {
        tracing::error!("could not mark a lead as booked: {error}");
    }
    Ok((StatusCode::CREATED, Json(appointment)))
}

async fn find_appointments(
    State(pool): State<PgPool>,
    Json(request): Json<CallerRequest>,
) -> Result<Json<Vec<UpcomingAppointment>>, AppError> {
    let appointments = appointments::upcoming(&pool, &request.phone).await?;
    Ok(Json(appointments))
}

async fn cancel_appointment(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
    Json(request): Json<CallerRequest>,
) -> Result<Json<Appointment>, AppError> {
    let appointment = appointments::cancel(&pool, id, &request.phone).await?;
    Ok(Json(appointment))
}

async fn reschedule_appointment(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
    Json(request): Json<RescheduleRequest>,
) -> Result<Json<Appointment>, AppError> {
    let appointment = appointments::reschedule(&pool, id, request).await?;
    Ok(Json(appointment))
}

async fn list_hours(State(pool): State<PgPool>) -> Result<Json<serde_json::Value>, AppError> {
    let week = crate::tools::opening_hours(&pool).await?;
    Ok(Json(week))
}
