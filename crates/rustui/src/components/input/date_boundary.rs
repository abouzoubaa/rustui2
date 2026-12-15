//! The Kit picker exchanges civil values. Its API carries no time zone or offset.
use chrono::{Datelike, NaiveDate};
use jiff::civil::Date;

pub(super) fn kit_date(date: NaiveDate) -> Option<Date> {
    Date::new(
        date.year().try_into().ok()?,
        date.month() as i8,
        date.day() as i8,
    )
    .ok()
}

pub(super) fn chrono_date(date: Date) -> NaiveDate {
    NaiveDate::from_ymd_opt(
        i32::from(date.year()),
        date.month() as u32,
        date.day() as u32,
    )
    .expect("every jiff civil date is representable by chrono")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_civil_dates_including_kit_limits() {
        for date in [
            Date::MIN,
            Date::constant(0, 2, 29),
            Date::constant(2024, 2, 29),
            Date::MAX,
        ] {
            assert_eq!(kit_date(chrono_date(date)), Some(date));
        }
        for outside in [NaiveDate::MIN, NaiveDate::MAX] {
            assert_eq!(kit_date(outside), None);
        }
    }
}
