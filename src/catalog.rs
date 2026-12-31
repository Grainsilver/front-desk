use sqlx::PgPool;

use crate::db;
use crate::error::AppError;
use crate::models::Service;

pub async fn find_service(pool: &PgPool, name: &str) -> Result<Service, AppError> {
    let name = clean_name(name)?;

    match db::find_service(pool, &name).await? {
        Some(service) => Ok(service),
        None => Err(AppError::NotFound(format!("we don't offer '{name}'"))),
    }
}

fn clean_name(name: &str) -> Result<String, AppError> {
    let name = name.trim().to_lowercase();

    if name.len() > 30 {
        return Err(AppError::BadRequest("service name is too long".to_string()));
    }

    Ok(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capitals_and_spaces_are_cleaned() {
        assert_eq!(clean_name("  CLEANING ").ok(), Some("cleaning".to_string()));
    }

    #[test]
    fn very_long_names_are_refused() {
        assert!(clean_name(&"a".repeat(31)).is_err());
    }
}
