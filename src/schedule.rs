use chrono::{DateTime, Datelike, Duration, NaiveDate, TimeZone, Utc};
use chrono_tz::Tz;
use sqlx::PgPool;

use crate::catalog;
use crate::db;
use crate::error::AppError;
use crate::models::{Availability, BusyTime, OpeningHours};

const MINUTES_BETWEEN_SLOTS: i64 = 30;

pub async fn free_slots(
    pool: &PgPool,
    service_name: &str,
    date: NaiveDate,
) -> Result<Availability, AppError> {
    let service = catalog::find_service(pool, service_name).await?;
    let timezone = load_timezone(pool).await?;

    let slots = match db::opening_hours(pool, weekday_number(date)).await? {
        None => Vec::new(),
        Some(hours) => {
            let busy = db::busy_times(pool, Utc::now()).await?;
            let length = Duration::minutes(service.duration_minutes.into());
            find_gaps(date, &hours, timezone, length, &busy, Utc::now())
        }
    };

    Ok(Availability { service: service.name, date, slots })
}

pub async fn check_open(
    pool: &PgPool,
    starts_at: DateTime<Utc>,
    ends_at: DateTime<Utc>,
) -> Result<(), AppError> {
    let timezone = load_timezone(pool).await?;
    let start = starts_at.with_timezone(&timezone);
    let end = ends_at.with_timezone(&timezone);

    let hours = db::opening_hours(pool, weekday_number(start.date_naive())).await?;

    let is_open = hours.is_some_and(|hours| {
        start.date_naive() == end.date_naive()
            && start.time() >= hours.opens
            && end.time() <= hours.closes
    });

    if is_open {
        Ok(())
    } else {
        Err(AppError::BadRequest("we're closed at that time".to_string()))
    }
}

pub async fn load_timezone(pool: &PgPool) -> Result<Tz, AppError> {
    let name = db::timezone(pool).await?;
    name.parse()
        .map_err(|_| AppError::Internal(format!("'{name}' is not a real time zone")))
}

fn weekday_number(date: NaiveDate) -> i32 {
    date.weekday().number_from_monday() as i32
}

fn find_gaps(
    date: NaiveDate,
    hours: &OpeningHours,
    timezone: Tz,
    length: Duration,
    busy: &[BusyTime],
    now: DateTime<Utc>,
) -> Vec<DateTime<Tz>> {
    let mut slots = Vec::new();
    let closes = date.and_time(hours.closes);
    let mut start = date.and_time(hours.opens);

    while start + length <= closes {
        if let Some(local) = timezone.from_local_datetime(&start).single() {
            let begins = local.with_timezone(&Utc);
            let ends = begins + length;
            let is_taken = busy.iter().any(|b| begins < b.ends_at && ends > b.starts_at);

            if begins > now && !is_taken {
                slots.push(local);
            }
        }
        start += Duration::minutes(MINUTES_BETWEEN_SLOTS);
    }

    slots
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveTime;

    fn slots_with(busy: &[BusyTime]) -> Vec<String> {
        let hours = OpeningHours {
            opens: NaiveTime::from_hms_opt(9, 0, 0).unwrap(),
            closes: NaiveTime::from_hms_opt(11, 0, 0).unwrap(),
        };
        let date = NaiveDate::from_ymd_opt(2027, 2, 2).unwrap();
        let now = Utc.with_ymd_and_hms(2027, 1, 1, 0, 0, 0).unwrap();
        let length = Duration::minutes(45);

        find_gaps(date, &hours, chrono_tz::America::New_York, length, busy, now)
            .iter()
            .map(|slot| slot.format("%H:%M").to_string())
            .collect()
    }

    #[test]
    fn slots_must_finish_before_closing() {
        assert_eq!(slots_with(&[]), ["09:00", "09:30", "10:00"]);
    }

    #[test]
    fn busy_times_are_left_out() {
        // 14:00 to 14:45 UTC is 9:00 to 9:45 in New York
        let busy = BusyTime {
            starts_at: Utc.with_ymd_and_hms(2027, 2, 2, 14, 0, 0).unwrap(),
            ends_at: Utc.with_ymd_and_hms(2027, 2, 2, 14, 45, 0).unwrap(),
        };
        assert_eq!(slots_with(&[busy]), ["10:00"]);
    }
}
