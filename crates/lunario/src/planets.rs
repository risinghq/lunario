//! The Moon, the planets and the bright stars near the ecliptic as they meet
//! each other and the Sun: conjunctions, oppositions, greatest elongations and
//! closest approaches.

use std::f64::consts::PI;

use crate::position::{Body, Object, distance_km, position, separation};
use crate::search::{angle_zeros, maxima, minima, turning_angle_zeros, wrap};
use crate::time::{DAY, Instant, Year};

/// Every planet but the Earth, outward from the Sun.
pub const ALL: [Body; 7] = [
    Body::Mercury,
    Body::Venus,
    Body::Mars,
    Body::Jupiter,
    Body::Saturn,
    Body::Uranus,
    Body::Neptune,
];

/// Farther apart than this, in radians, two objects are not an approach.
const APPROACH_LIMIT: f64 = 10.0 * PI / 180.0;
/// Mercury and Venus can be at their closest twice in 5 days, as in November
/// 2001.
const STEP: f64 = DAY;

/// Two objects at the same apparent right ascension.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Conjunction {
    pub instant: Instant,
    /// Of both objects, in radians.
    pub right_ascension: f64,
    /// Angle from the first object to the second, in radians. Positive when the
    /// second is to the north.
    pub offset: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    /// The planet passes between the Earth and the Sun.
    Inferior,
    /// The planet passes behind the Sun, as an outer planet always does.
    Superior,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SolarConjunction {
    /// The offset goes from the Sun to the planet.
    pub conjunction: Conjunction,
    pub side: Side,
}

/// A planet 12 hours of right ascension away from the Sun.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Opposition {
    pub instant: Instant,
    /// Of the planet, in radians.
    pub right_ascension: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    /// The planet sets after the Sun.
    East,
    /// The planet rises before the Sun.
    West,
}

/// Mercury or Venus at its farthest from the Sun in the sky.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Elongation {
    pub instant: Instant,
    pub direction: Direction,
    /// In radians.
    pub separation: f64,
}

/// Two objects at their least angle apart.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Approach {
    pub instant: Instant,
    /// In radians.
    pub separation: f64,
}

/// When `second` has the same right ascension as `first`.
pub fn conjunctions(
    year: &Year,
    first: impl Into<Object>,
    second: impl Into<Object>,
) -> Vec<Conjunction> {
    let (first, second) = (first.into(), second.into());

    turning_angle_zeros(
        |t| position(second, t).right_ascension - position(first, t).right_ascension,
        year.start(),
        year.end(),
        STEP,
    )
    .into_iter()
    .map(|instant| conjunction_at(instant, first, second))
    .collect()
}

/// When a planet has the same right ascension as the Sun.
pub fn solar_conjunctions(year: &Year, planet: Body) -> Vec<SolarConjunction> {
    conjunctions(year, Body::Sun, planet)
        .into_iter()
        .map(|conjunction| {
            let t = conjunction.instant;
            let side = if distance_km(planet, t) < distance_km(Body::Sun, t) {
                Side::Inferior
            } else {
                Side::Superior
            };
            SolarConjunction { conjunction, side }
        })
        .collect()
}

/// When a planet is opposite the Sun. Empty for Mercury and Venus.
pub fn oppositions(year: &Year, planet: Body) -> Vec<Opposition> {
    angle_zeros(
        |t| position(planet, t).right_ascension - position(Body::Sun, t).right_ascension - PI,
        year.start(),
        year.end(),
        STEP,
    )
    .into_iter()
    .map(|instant| Opposition {
        instant,
        right_ascension: position(planet, instant).right_ascension,
    })
    .collect()
}

/// When Mercury or Venus is farthest from the Sun in the sky, on either side.
/// Empty for any other body.
pub fn greatest_elongations(year: &Year, planet: Body) -> Vec<Elongation> {
    if !matches!(planet, Body::Mercury | Body::Venus) {
        return Vec::new();
    }
    let from_sun = |t| separation(Body::Sun, planet, t);

    maxima(from_sun, year.start(), year.end(), STEP)
        .into_iter()
        .map(|instant| Elongation {
            instant,
            direction: direction_from_sun(planet, instant),
            separation: from_sun(instant),
        })
        .collect()
}

/// When two objects are closest to each other in the sky, if that is within 10°.
pub fn closest_approaches(
    year: &Year,
    first: impl Into<Object>,
    second: impl Into<Object>,
) -> Vec<Approach> {
    let (first, second) = (first.into(), second.into());
    let apart = |t| separation(first, second, t);

    minima(apart, year.start(), year.end(), STEP)
        .into_iter()
        .map(|instant| Approach {
            instant,
            separation: apart(instant),
        })
        .filter(|approach| approach.separation <= APPROACH_LIMIT)
        .collect()
}

fn conjunction_at(instant: Instant, first: Object, second: Object) -> Conjunction {
    let (from, to) = (position(first, instant), position(second, instant));
    let north = (to.declination - from.declination).signum();

    Conjunction {
        instant,
        right_ascension: to.right_ascension,
        offset: north * separation(first, second, instant),
    }
}

fn direction_from_sun(planet: Body, t: Instant) -> Direction {
    if wrap(position(planet, t).longitude - position(Body::Sun, t).longitude) > 0.0 {
        Direction::East
    } else {
        Direction::West
    }
}
