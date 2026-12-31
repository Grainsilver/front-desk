use std::env;

pub struct Config {
    pub port: u16,
    pub business_name: String,
    pub database_url: String,
    pub gemini_api_key: String,
    pub gemini_model: String,
    pub gemini_backup_model: String,
}

impl Config {
    pub fn load() -> Config {
        dotenvy::dotenv().ok();

        Config {
            port: setting("PORT").parse().expect("PORT must be a number"),
            business_name: setting("BUSINESS_NAME"),
            database_url: setting("DATABASE_URL"),
            gemini_api_key: setting("GEMINI_API_KEY"),
            gemini_model: setting("GEMINI_MODEL"),
            gemini_backup_model: setting("GEMINI_BACKUP_MODEL"),
        }
    }
}

fn setting(name: &str) -> String {
    env::var(name).unwrap_or_else(|_| panic!("{name} is missing from .env"))
}