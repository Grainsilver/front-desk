use std::env;

pub struct Config {
    // 127.0.0.1 means only this computer can reach the server.
    pub host: String,
    pub port: u16,
    pub business_name: String,
    pub database_url: String,
    pub gemini_api_key: String,
    pub gemini_model: String,
    pub gemini_backup_model: String,
    pub voice_model: String,
    pub web_origin: String,
}

impl Config {
    pub fn load() -> Config {
        dotenvy::dotenv().ok();

        Config {
            host: setting_or("HOST", "127.0.0.1"),
            port: setting("PORT").parse().expect("PORT must be a number"),
            business_name: setting("BUSINESS_NAME"),
            database_url: setting("DATABASE_URL"),
            gemini_api_key: setting("GEMINI_API_KEY"),
            gemini_model: setting("GEMINI_MODEL"),
            gemini_backup_model: setting("GEMINI_BACKUP_MODEL"),
            voice_model: setting_or("VOICE_MODEL", "gemini-4-live"),
            web_origin: setting_or("WEB_ORIGIN", "http://localhost:3000"),
        }
    }
}

fn setting(name: &str) -> String {
    env::var(name).unwrap_or_else(|_| panic!("{name} is missing from the settings"))
}

fn setting_or(name: &str, usual: &str) -> String {
    env::var(name).unwrap_or_else(|_| usual.to_string())
}
