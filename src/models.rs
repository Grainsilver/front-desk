use serde::Serialize;

#[derive(Serialize)]
pub struct Health {
    pub status: String,
    pub service: String,
    pub database: String,
}

#[derive(Serialize)]
pub struct Service {
    pub name: String,
    pub price_usd: u32,
}