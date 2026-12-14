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

pub mod advice;
pub mod calendar;
pub mod eclipses;
pub mod english;
mod ephemeris;
pub mod ical;
pub mod meteors;
pub mod moon;
mod nutation;
mod observer;
pub mod occultations;
pub mod peru;
pub mod planets;
mod position;
mod search;
mod shadow;
mod sighting;
pub mod spanish;
mod star;
pub mod sun;
mod time;
pub mod topic;
mod vector;

pub use observer::Place;
pub use position::{
    AU_KM, Body, Object, Position, distance_km, position, separation, vector_from_earth,
};
pub use sighting::Sighting;
pub use star::Star;
pub use time::{Clock, DateTime, Instant, Span, Year, YearOutOfRange};
