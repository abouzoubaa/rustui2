use chrono::{Datelike as _, Months, NaiveDate, TimeDelta};
use jiff::civil;

/// A day in the calendar grid. Jiff handles ordinary civil dates. RustUI's
/// date-only picker can continue into the rest of chrono's civil range.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum CalendarDay {
    Kit(civil::Date),
    Wide(NaiveDate),
}

impl CalendarDay {
    pub(super) fn new(year: i32, month: u32, day: u32, extended: bool) -> Option<Self> {
        let kit = i16::try_from(year)
            .ok()
            .zip(i8::try_from(month).ok())
            .zip(i8::try_from(day).ok())
            .and_then(|((year, month), day)| civil::Date::new(year, month, day).ok());
        if let Some(kit) = kit {
            Some(Self::Kit(kit))
        } else if extended {
            NaiveDate::from_ymd_opt(year, month, day).map(Self::Wide)
        } else {
            None
        }
    }

    pub(super) fn year(self) -> i32 {
        match self {
            Self::Kit(day) => day.year().into(),
            Self::Wide(day) => day.year(),
        }
    }

    pub(super) fn month(self) -> u32 {
        match self {
            Self::Kit(day) => day.month() as u32,
            Self::Wide(day) => day.month(),
        }
    }

    pub(super) fn day(self) -> u32 {
        match self {
            Self::Kit(day) => day.day() as u32,
            Self::Wide(day) => day.day(),
        }
    }

    pub(super) fn weekday_index(self) -> i64 {
        match self {
            Self::Kit(day) => day.weekday().to_sunday_zero_offset() as i64,
            Self::Wide(day) => day.weekday().num_days_from_sunday().into(),
        }
    }

    pub(super) fn days_in_month(self) -> usize {
        match self {
            Self::Kit(day) => day.days_in_month() as usize,
            Self::Wide(day) => day.num_days_in_month().into(),
        }
    }

    pub(super) fn kit(self) -> Option<civil::Date> {
        match self {
            Self::Kit(day) => Some(day),
            Self::Wide(_) => None,
        }
    }

    fn checked_add(
        self,
        extended: bool,
        kit: impl FnOnce(civil::Date) -> Result<civil::Date, jiff::Error>,
        chrono: impl FnOnce(NaiveDate) -> Option<NaiveDate>,
    ) -> Option<Self> {
        if let Self::Kit(day) = self
            && let Ok(next) = kit(day)
        {
            return Some(Self::Kit(next));
        }
        if extended {
            let next = chrono(self.into())?;
            Self::new(next.year(), next.month(), next.day(), true)
        } else {
            None
        }
    }

    pub(super) fn add_days(self, days: i64, extended: bool) -> Option<Self> {
        self.checked_add(
            extended,
            |date| date.checked_add(jiff::Span::new().days(days)),
            |date| date.checked_add_signed(TimeDelta::try_days(days)?),
        )
    }

    pub(super) fn add_months(self, months: i32, extended: bool) -> Option<Self> {
        self.checked_add(
            extended,
            |date| date.checked_add(jiff::Span::new().months(months)),
            |date| {
                let distance = Months::new(months.unsigned_abs());
                if months < 0 {
                    date.checked_sub_months(distance)
                } else {
                    date.checked_add_months(distance)
                }
            },
        )
    }
}

impl From<CalendarDay> for NaiveDate {
    fn from(day: CalendarDay) -> Self {
        match day {
            CalendarDay::Kit(day) => {
                NaiveDate::from_ymd_opt(day.year().into(), day.month() as u32, day.day() as u32)
                    .expect("every Kit calendar day fits chrono")
            }
            CalendarDay::Wide(day) => day,
        }
    }
}

impl std::fmt::Display for CalendarDay {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Kit(day) => day.fmt(f),
            Self::Wide(day) => day.fmt(f),
        }
    }
}
