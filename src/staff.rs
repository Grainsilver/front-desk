use argon2::{
    password_hash::{phc::PasswordHash, PasswordHasher, PasswordVerifier},
    Argon2,
};
use axum::{
    extract::{Request, State},
    http::{header, HeaderMap, StatusCode},
    middleware::{self, Next},
    response::Response,
    routing::{get, post},
    Extension, Json, Router,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::{FromRow, PgPool};

use crate::error::AppError;

const MIN_PASSWORD_LENGTH: usize = 10;

#[derive(Clone, Serialize, FromRow)]
pub struct StaffMember {
    pub id: i64,
    pub full_name: String,
    pub email: String,
    pub role: String,
}

impl StaffMember {
    pub fn is_admin(&self) -> bool {
        self.role == "admin"
    }
}

#[derive(FromRow)]
struct LoginRow {
    id: i64,
    full_name: String,
    password_hash: String,
    role: String,
    is_locked: bool,
}

#[derive(Deserialize)]
struct LoginRequest {
    email: String,
    password: String,
}

#[derive(Serialize)]
struct LoginReply {
    token: String,
    full_name: String,
    role: String,
}

pub fn router(pool: PgPool) -> Router {
    // Everything in here needs a logged-in member of staff.
    let private = Router::new()
        .route("/staff/me", get(me))
        .route("/staff/logout", post(logout))
        .route_layer(middleware::from_fn_with_state(pool.clone(), require_staff));

    Router::new()
        .route("/staff/login", post(login))
        .merge(private)
        .with_state(pool)
}

// ---- Logging in and out ----

async fn login(
    State(pool): State<PgPool>,
    Json(request): Json<LoginRequest>,
) -> Result<Json<LoginReply>, AppError> {
    let email = request.email.trim().to_lowercase();
    let found: Option<LoginRow> = sqlx::query_as(
        "SELECT id, full_name, password_hash, role,
                coalesce(locked_until > now(), false) AS is_locked
         FROM staff WHERE email = $1 AND active",
    )
    .bind(&email)
    .fetch_optional(&pool)
    .await?;

    let Some(staff) = found else {
        // Do the same slow work, so the timing doesn't reveal which emails exist.
        hash_password(request.password).await?;
        return Err(wrong_details());
    };

    let correct = check_password(request.password, staff.password_hash).await?;

    if staff.is_locked {
        return Err(AppError::Busy(
            "too many wrong attempts, please try again in 15 minutes".to_string(),
        ));
    }

    if !correct {
        // The fifth wrong password in a row locks the account for 15 minutes.
        sqlx::query(
            "UPDATE staff SET
                 locked_until = CASE WHEN failed_logins >= 4
                     THEN now() + interval '15 minutes' ELSE locked_until END,
                 failed_logins = CASE WHEN failed_logins >= 4 THEN 0 ELSE failed_logins + 1 END
             WHERE id = $1",
        )
        .bind(staff.id)
        .execute(&pool)
        .await?;
        return Err(wrong_details());
    }

    sqlx::query("UPDATE staff SET failed_logins = 0, locked_until = NULL WHERE id = $1")
        .bind(staff.id)
        .execute(&pool)
        .await?;
    sqlx::query("DELETE FROM staff_sessions WHERE expires_at < now()")
        .execute(&pool)
        .await?;

    // The token is a long random number. Only its fingerprint is saved.
    let token: String = rand::random::<[u8; 32]>().iter().map(|b| format!("{b:02x}")).collect();
    sqlx::query(
        "INSERT INTO staff_sessions (token_hash, staff_id, expires_at)
         VALUES ($1, $2, now() + interval '12 hours')",
    )
    .bind(fingerprint(&token))
    .bind(staff.id)
    .execute(&pool)
    .await?;

    Ok(Json(LoginReply { token, full_name: staff.full_name, role: staff.role }))
}

async fn logout(State(pool): State<PgPool>, headers: HeaderMap) -> Result<StatusCode, AppError> {
    if let Some(token) = read_token(&headers) {
        sqlx::query("DELETE FROM staff_sessions WHERE token_hash = $1")
            .bind(fingerprint(token))
            .execute(&pool)
            .await?;
    }
    Ok(StatusCode::NO_CONTENT)
}

async fn me(Extension(staff): Extension<StaffMember>) -> Json<StaffMember> {
    Json(staff)
}

// ---- The guard in front of every private route ----

pub async fn require_staff(
    State(pool): State<PgPool>,
    mut request: Request,
    next: Next,
) -> Result<Response, AppError> {
    let token = read_token(request.headers()).ok_or_else(please_log_in)?;

    let staff: StaffMember = sqlx::query_as(
        "SELECT s.id, s.full_name, s.email, s.role
         FROM staff_sessions t JOIN staff s ON s.id = t.staff_id
         WHERE t.token_hash = $1 AND t.expires_at > now() AND s.active",
    )
    .bind(fingerprint(token))
    .fetch_optional(&pool)
    .await?
    .ok_or_else(please_log_in)?;

    request.extensions_mut().insert(staff);
    Ok(next.run(request).await)
}

// Goes after require_staff, on routes that only an admin may use.
pub async fn require_admin(
    Extension(staff): Extension<StaffMember>,
    request: Request,
    next: Next,
) -> Result<Response, AppError> {
    if !staff.is_admin() {
        return Err(AppError::Forbidden("only an admin can do this".to_string()));
    }
    Ok(next.run(request).await)
}

fn read_token(headers: &HeaderMap) -> Option<&str> {
    headers.get(header::AUTHORIZATION)?.to_str().ok()?.strip_prefix("Bearer ")
}

fn fingerprint(token: &str) -> Vec<u8> {
    Sha256::digest(token.as_bytes()).to_vec()
}

fn wrong_details() -> AppError {
    AppError::Unauthorized("that email and password don't match".to_string())
}

fn please_log_in() -> AppError {
    AppError::Unauthorized("please log in".to_string())
}

// ---- Passwords ----
// Hashing is slow on purpose, so it runs on its own thread and doesn't hold up callers.

pub async fn new_password_hash(password: String) -> Result<String, AppError> {
    if password.chars().count() < MIN_PASSWORD_LENGTH {
        return Err(AppError::BadRequest(format!(
            "the password needs at least {MIN_PASSWORD_LENGTH} characters"
        )));
    }
    hash_password(password).await
}

async fn hash_password(password: String) -> Result<String, AppError> {
    tokio::task::spawn_blocking(move || {
        Argon2::default()
            .hash_password(password.as_bytes())
            .map(|hash| hash.to_string())
            .map_err(|error| AppError::Internal(format!("could not hash a password: {error}")))
    })
    .await
    .map_err(|error| AppError::Internal(format!("hashing stopped: {error}")))?
}

async fn check_password(password: String, hash: String) -> Result<bool, AppError> {
    tokio::task::spawn_blocking(move || {
        let hash = PasswordHash::new(&hash)
            .map_err(|error| AppError::Internal(format!("a saved password is damaged: {error}")))?;
        Ok(Argon2::default().verify_password(password.as_bytes(), &hash).is_ok())
    })
    .await
    .map_err(|error| AppError::Internal(format!("checking stopped: {error}")))?
}

// ---- Adding an admin from the terminal. Admins add everyone else on the Team screen. ----

pub async fn add_from_terminal(pool: &PgPool) {
    let full_name = ask("Full name: ");
    let email = ask("Email: ").to_lowercase();
    let password = rpassword::prompt_password("Password (nothing shows as you type): ")
        .expect("could not read the password");
    let again = rpassword::prompt_password("Password again: ").expect("could not read the password");

    if full_name.is_empty() || !email.contains('@') {
        println!("Not added: a name and an email are needed.");
        return;
    }
    if password.chars().count() < MIN_PASSWORD_LENGTH {
        println!("Not added: use at least {MIN_PASSWORD_LENGTH} characters.");
        return;
    }
    if password != again {
        println!("Not added: the two passwords are different.");
        return;
    }

    let Ok(hash) = hash_password(password).await else {
        println!("Not added: the password could not be hashed.");
        return;
    };

    // Using the same email again changes the password and logs that person out everywhere.
    let saved: Result<i64, sqlx::Error> = sqlx::query_scalar(
        "INSERT INTO staff (full_name, email, password_hash, role) VALUES ($1, $2, $3, 'admin')
         ON CONFLICT (email) DO UPDATE SET
             full_name = EXCLUDED.full_name, password_hash = EXCLUDED.password_hash,
             role = 'admin', active = true,
             failed_logins = 0, locked_until = NULL
         RETURNING id",
    )
    .bind(&full_name)
    .bind(&email)
    .bind(&hash)
    .fetch_one(pool)
    .await;

    match saved {
        Ok(id) => {
            sqlx::query("DELETE FROM staff_sessions WHERE staff_id = $1")
                .bind(id)
                .execute(pool)
                .await
                .expect("could not clear old logins");
            println!("Saved. {full_name} can now log in as {email}, as an admin.");
        }
        Err(error) => println!("Not added: {error}"),
    }
}

fn ask(question: &str) -> String {
    use std::io::Write;

    print!("{question}");
    std::io::stdout().flush().expect("could not write to the terminal");
    let mut answer = String::new();
    std::io::stdin().read_line(&mut answer).expect("could not read from the terminal");
    answer.trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn only_the_right_password_works() {
        let hash = hash_password("a long test phrase".to_string()).await.ok().unwrap();

        assert!(!hash.contains("a long test phrase"));
        assert!(check_password("a long test phrase".to_string(), hash.clone()).await.ok().unwrap());
        assert!(!check_password("a wrong guess".to_string(), hash).await.ok().unwrap());
    }
}
