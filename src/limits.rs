use axum::http::HeaderMap;
use sha2::{Digest, Sha256};
use sqlx::PgPool;

use crate::error::AppError;

// What one visitor may do in an hour, and what everyone together may do in a day.
struct Allowance {
    kind: &'static str,
    each_per_hour: i64,
    all_per_day: i64,
}

const CHAT: Allowance = Allowance { kind: "chat", each_per_hour: 40, all_per_day: 400 };
const CALLS: Allowance = Allowance { kind: "call", each_per_hour: 6, all_per_day: 40 };

#[derive(Clone)]
pub struct Limits {
    pool: PgPool,
    // Mixed into every address, so a saved one can't be turned back.
    secret: String,
    enabled: bool,
}

impl Limits {
    // On your own computer there is nobody to limit.
    pub fn new(pool: PgPool, secret: String, enabled: bool) -> Limits {
        Limits { pool, secret, enabled }
    }

    // Chats arrive through our website, which passes on who is asking.
    pub async fn chat(&self, headers: &HeaderMap) -> Result<(), AppError> {
        self.check(CHAT, headers, "x-visitor").await
    }

    // Calls arrive straight from the browser. The host sets this header itself.
    pub async fn call(&self, headers: &HeaderMap) -> Result<(), AppError> {
        self.check(CALLS, headers, "x-forwarded-for").await
    }

    async fn check(&self, allowed: Allowance, headers: &HeaderMap, name: &str) -> Result<(), AppError> {
        if !self.enabled {
            return Ok(());
        }
        let visitor = self.scramble(address(headers, name));

        sqlx::query("DELETE FROM usage_log WHERE created_at < now() - interval '1 day'")
            .execute(&self.pool)
            .await?;
        // Counted first, so many messages sent together can't all slip through.
        sqlx::query("INSERT INTO usage_log (kind, visitor) VALUES ($1, $2)")
            .bind(allowed.kind)
            .bind(&visitor)
            .execute(&self.pool)
            .await?;
        let (theirs, everyone): (i64, i64) = sqlx::query_as(
            "SELECT count(*) FILTER (WHERE visitor = $2 AND created_at > now() - interval '1 hour'),
                    count(*)
             FROM usage_log WHERE kind = $1",
        )
        .bind(allowed.kind)
        .bind(&visitor)
        .fetch_one(&self.pool)
        .await?;

        if theirs > allowed.each_per_hour {
            return Err(AppError::Busy(
                "you've sent a lot of messages. Please try again in an hour".to_string(),
            ));
        }
        if everyone > allowed.all_per_day {
            tracing::warn!("today's {} limit is used up", allowed.kind);
            return Err(AppError::Busy(
                "the front desk has had a very busy day. Please try again tomorrow".to_string(),
            ));
        }
        Ok(())
    }

    fn scramble(&self, address: &str) -> String {
        let hash = Sha256::digest(format!("{}|{address}", self.secret).as_bytes());
        hash.iter().take(12).map(|byte| format!("{byte:02x}")).collect()
    }
}

// The first address is the visitor. Any others are the machines it passed through.
fn address<'a>(headers: &'a HeaderMap, name: &str) -> &'a str {
    headers
        .get(name)
        .and_then(|value| value.to_str().ok())
        .and_then(|list| list.split(',').next())
        .map(str::trim)
        .filter(|address| !address.is_empty())
        .unwrap_or("unknown")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_visitor_is_the_first_address() {
        let mut headers = HeaderMap::new();
        assert_eq!(address(&headers, "x-visitor"), "unknown");
        headers.insert("x-visitor", "203.0.113.9, 10.0.0.1".parse().unwrap());
        assert_eq!(address(&headers, "x-visitor"), "203.0.113.9");
    }
}
