//! Instants as the dates and hours the files print.

use lunario::{DateTime, Instant, Year, peru};

/// Cut to the second, rounded to the nearest one.
pub fn to_second(year: &Year, instant: Instant) -> DateTime {
    year.clock().date_time(instant.plus(0.5))
}

/// Cut to the minute, rounded to the nearest one.
pub fn to_minute(year: &Year, instant: Instant) -> DateTime {
    year.clock().date_time(instant.plus(30.0))
}

/// The same instant on the clocks of Peru, when it is formatted as if it were
/// UTC.
pub fn in_peru(instant: Instant) -> Instant {
    instant.plus(f64::from(peru::UTC_OFFSET_HOURS) * 3600.0)
}

pub fn iso_date(at: DateTime) -> String {
    format!("{}-{:02}-{:02}", at.year, at.month, at.day)
}

/// `2027-01-03T03:34:12Z`.
pub fn iso(year: &Year, instant: Instant) -> String {
    let at = to_second(year, instant);
    format!(
        "{}T{:02}:{:02}:{:02}Z",
        iso_date(at),
        at.hour,
        at.minute,
        at.second as u32
    )
}
