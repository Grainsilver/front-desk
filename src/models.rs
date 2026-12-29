use serde::Serialize;
use sqlx::FromRow;

#[derive(Serialize)]
pub struct Health {
    pub status: String,
    pub service: String,
    pub database: String,
}

#[derive(Serialize, FromRow)]
pub struct Service {
    pub name: String,
    pub price_usd: i32,
    pub duration_minutes: i32,
}