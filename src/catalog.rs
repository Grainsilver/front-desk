use crate::error::AppError;
use crate::models::Service;

pub fn find_service(name: &str) -> Result<Service, AppError> {
    let name = name.trim().to_lowercase();

    if name.len() > 30 {
        return Err(AppError::BadRequest("service name is too long".to_string()));
    }

    let price_usd = match name.as_str() {
        "checkup" => 60,
        "cleaning" => 90,
        "whitening" => 250,
        _ => return Err(AppError::NotFound(format!("we don't offer '{name}'"))),
    };

    Ok(Service { name, price_usd })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capital_letters_still_work() {
        assert!(find_service("CLEANING").is_ok());
    }

    #[test]
    fn unknown_service_is_refused() {
        assert!(find_service("haircut").is_err());
    }
}