//! The Moon's shadow in the light of one object, and where it meets the Earth.

use crate::observer::{EARTH_FLATTENING, EARTH_RADIUS_KM};
use crate::position::{Body, Object, apparent_vector};
use crate::search::crossing;
use crate::time::{HOUR, Instant, Span};
use crate::vector::{Vector, add, dot, length, scale, subtract, unit};

/// The Moon's radius over the Earth's, as the IAU sets it for the penumbra. It
/// averages the peaks and valleys of the limb.
pub const MOON_RADIUS: f64 = 0.272_507_6;
/// No shadow touches its target this long before or after the maximum.
pub const HALF_WINDOW: f64 = 4.0 * HOUR;

/// The line from an object's centre through the Moon's.
pub struct ShadowAxis {
    /// Unit vector away from the object.
    pub direction: Vector,
    pub source_to_moon_km: f64,
    /// Along the axis from the Moon to its point closest to the Earth's centre.
    /// Negative when the Moon is on the far side of the Earth.
    pub moon_distance: f64,
    /// From the Earth's centre to that point.
    pub closest: Vector,
}

impl ShadowAxis {
    pub fn cast_by(source: impl Into<Object>, t: Instant) -> Self {
        let moon = apparent_vector(Body::Moon, t);
        let path = subtract(moon, apparent_vector(source, t));
        let direction = unit(path);
        let moon_distance = -dot(moon, direction);

        Self {
            direction,
            source_to_moon_km: length(path),
            moon_distance,
            closest: add(moon, scale(direction, moon_distance)),
        }
    }

    /// From the Earth's outline to the axis, negative when the axis meets the
    /// Earth.
    pub fn past_earth(&self) -> f64 {
        length(self.closest) - earth_outline(self.closest)
    }
}

/// How far the Earth's outline, seen along a shadow's axis, extends from its
/// centre towards a point beside that axis. The flattening shortens it near the
/// poles.
pub fn earth_outline(offset: Vector) -> f64 {
    let northward = unit(offset)[2];
    let squared_eccentricity = EARTH_FLATTENING * (2.0 - EARTH_FLATTENING);

    EARTH_RADIUS_KM * (1.0 - squared_eccentricity * northward * northward).sqrt()
}

impl Span {
    /// The instants around `maximum` while `gap` is negative.
    pub(crate) fn around(maximum: Instant, gap: impl Fn(Instant) -> f64) -> Option<Self> {
        if gap(maximum) >= 0.0 {
            return None;
        }

        Some(Self {
            start: crossing(&gap, maximum.plus(-HALF_WINDOW), maximum),
            end: crossing(&gap, maximum, maximum.plus(HALF_WINDOW)),
        })
    }
}
