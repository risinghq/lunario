//! Compute a yearly astronomical calendar.
//!
//! Positions come from JPL's DE440 ephemeris, built into the crate for the years
//! 2000 to 2060, with the IAU 2006/2000A precession and nutation.
//!
//! ```
//! use lunario::{Clock, Year, sun};
//!
//! let year = Year::new(2026, Clock::Utc)?;
//! let equinox = year.clock().date_time(sun::seasons(&year).march_equinox);
//! assert_eq!((equinox.month, equinox.day, equinox.hour), (3, 20, 14));
//! # Ok::<(), lunario::YearOutOfRange>(())
//! ```

mod ephemeris;
pub mod moon;
mod position;
mod search;
pub mod sun;
mod time;
mod vector;

pub use position::{AU_KM, Body, Position, distance_km, position};
pub use time::{Clock, DateTime, Instant, Year, YearOutOfRange};
