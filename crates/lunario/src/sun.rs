//! The Sun through the year: daily positions, seasons, Earth's apsides and the
//! days it passes overhead.

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use sofars::erst::gst06a;

use crate::position::{Body, Position, distance_km, position};
use crate::search::{angle_zeros, maxima, minima, wrap};
use crate::time::{Clock, DAY, Instant, J2000_JD, Year};

/// The Sun at 0h on one day.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Day {
    pub instant: Instant,
    pub position: Position,
    pub distance_km: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seasons {
    pub march_equinox: Instant,
    pub june_solstice: Instant,
    pub september_equinox: Instant,
    pub december_solstice: Instant,
}

/// The Earth at its nearest to the Sun or its farthest from it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Apsis {
    pub instant: Instant,
    pub distance_km: f64,
}

/// The Sun on the meridian of a place, within half a day of crossing its zenith
/// or nadir.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Passage {
    pub instant: Instant,
    /// Angle between the centre of the Sun and the vertical, in radians.
    pub offset: f64,
}

/// A place on the Earth, in radians. North and east are positive.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub latitude: f64,
    pub longitude: f64,
}

pub fn days(year: &Year) -> Vec<Day> {
    let clock = year.clock();
    let first = clock.seconds(year.start());
    let count = ((clock.seconds(year.end()) - first) / DAY).round() as u32;

    (0..count)
        .map(|day| {
            let instant = clock.instant(first + f64::from(day) * DAY);
            Day {
                instant,
                position: position(Body::Sun, instant),
                distance_km: distance_km(Body::Sun, instant),
            }
        })
        .collect()
}

/// When the Sun's apparent ecliptic longitude is 0°, 90°, 180° and 270°.
pub fn seasons(year: &Year) -> Seasons {
    let reaches = |longitude: f64| {
        angle_zeros(
            |t| position(Body::Sun, t).longitude - longitude,
            year.start(),
            year.end(),
            10.0 * DAY,
        )[0]
    };

    Seasons {
        march_equinox: reaches(0.0),
        june_solstice: reaches(FRAC_PI_2),
        september_equinox: reaches(PI),
        december_solstice: reaches(3.0 * FRAC_PI_2),
    }
}

pub fn perihelion(year: &Year) -> Apsis {
    let instant = minima(sun_distance, year.start(), year.end(), 10.0 * DAY)[0];

    Apsis {
        instant,
        distance_km: sun_distance(instant),
    }
}

pub fn aphelion(year: &Year) -> Apsis {
    let instant = maxima(sun_distance, year.start(), year.end(), 10.0 * DAY)[0];

    Apsis {
        instant,
        distance_km: sun_distance(instant),
    }
}

/// When the Sun passes closest to the zenith of a place. Empty outside the
/// tropics.
pub fn zenith_passages(year: &Year, place: Place) -> Vec<Passage> {
    passages(year, place.latitude, place.longitude)
}

/// When the Sun passes closest to the nadir of a place. Empty outside the
/// tropics.
pub fn nadir_passages(year: &Year, place: Place) -> Vec<Passage> {
    passages(year, -place.latitude, place.longitude + PI)
}

fn sun_distance(t: Instant) -> f64 {
    distance_km(Body::Sun, t)
}

/// Meridian passages nearest to the moments the Sun's declination equals the
/// latitude.
fn passages(year: &Year, latitude: f64, longitude: f64) -> Vec<Passage> {
    let from_latitude = |t| position(Body::Sun, t).declination - latitude;

    angle_zeros(from_latitude, year.start(), year.end(), 5.0 * DAY)
        .into_iter()
        .map(|overhead| {
            let instant = nearest_transit(overhead, longitude, year.clock());
            Passage {
                instant,
                offset: from_latitude(instant).abs(),
            }
        })
        .collect()
}

/// The Sun's meridian passage within half a day of `t`.
fn nearest_transit(mut t: Instant, longitude: f64, clock: Clock) -> Instant {
    for _ in 0..4 {
        let sidereal = gst06a(J2000_JD, clock.seconds(t) / DAY, J2000_JD, t.days());
        let hour_angle = wrap(sidereal + longitude - position(Body::Sun, t).right_ascension);
        t = t.plus(-hour_angle / TAU * DAY);
    }
    t
}
