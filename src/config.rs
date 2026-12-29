use std::env;

pub struct Config {
    pub port: u16,
    pub business_name: String,
    pub database_url: String,
}

impl Config {
    pub fn load() -> Config {
        dotenvy::dotenv().ok();

        let port = env::var("PORT")
            .expect("PORT is missing from .env")
            .parse()
            .expect("PORT must be a number");

        let business_name =
            env::var("BUSINESS_NAME").expect("BUSINESS_NAME is missing from .env");

        let database_url =
            env::var("DATABASE_URL").expect("DATABASE_URL is missing from .env");

        Config { port, business_name, database_url }
    }
}