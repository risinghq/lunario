//! Where the Moon's shadow falls on the ground, and what is seen from there.

use super::{MOON_UMBRAL_RADIUS, SUN_RADIUS_KM, SolarEclipse};
use crate::observer::{EARTH_RADIUS_KM, Observer, Place, normal, sidereal_time, squash, stretch};
use crate::position::Body;
use crate::shadow::{MOON_RADIUS, ShadowAxis, earth_outline};
use crate::time::{Clock, Instant, Span};
use crate::vector::{Vector, add, angle_between, cross, dot, length, scale, subtract, turn, unit};

/// A solar eclipse at its maximum, from the place on the ground closest to the
/// axis of the Moon's shadow.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Greatest {
    pub place: Place,
    /// Part of the Sun's diameter that the Moon covers. When the axis meets the
    /// ground, the Moon's apparent diameter over the Sun's, measured to the floor
    /// of the Moon's valleys.
    pub magnitude: f64,
    /// The Sun's height above the horizon, in radians.
    pub sun_altitude: f64,
    /// The Sun's direction along the horizon from north to east, in radians.
    pub sun_azimuth: f64,
    /// When the axis meets the ground.
    pub central: Option<Central>,
}

/// The total or annular eclipse around the axis.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Central {
    /// Width of the umbra's path, unless one of its edges misses the Earth.
    pub path_width_km: Option<f64>,
    /// While the place is in the umbra.
    pub inside: Span,
}

impl SolarEclipse {
    pub fn greatest(&self, clock: Clock) -> Greatest {
        let axis = ShadowAxis::at(self.maximum);
        let ground = axis.ground();
        let place = Place::under(normal(ground.point), clock, self.maximum);
        let observer = Observer::new(place, clock, self.maximum);
        let sun = observer.sight(Body::Sun);
        let discs = Discs::seen_by(&observer);

        Greatest {
            place,
            magnitude: if ground.on_axis {
                discs.ratio()
            } else {
                discs.covered()
            },
            sun_altitude: observer.altitude(sun),
            sun_azimuth: observer.azimuth(sun),
            central: self
                .umbra_at(place, clock)
                .filter(|_| ground.on_axis)
                .map(|inside| Central {
                    path_width_km: axis
                        .half_path(self.maximum, clock)
                        .map(|half| 2.0 * length(half)),
                    inside,
                }),
        }
    }

    /// While the Moon's disc lies in the Sun's, or hides it, at a place.
    fn umbra_at(&self, place: Place, clock: Clock) -> Option<Span> {
        Span::around(self.maximum, |t| {
            Discs::seen_by(&Observer::new(place, clock, t)).past_inner_contact()
        })
    }
}

/// The two discs in an observer's sky, in radians.
pub(super) struct Discs {
    sun: f64,
    moon: f64,
    moon_valleys: f64,
    apart: f64,
}

impl Discs {
    pub(super) fn seen_by(observer: &Observer) -> Self {
        Self::along(observer.sight(Body::Sun), observer.sight(Body::Moon))
    }

    /// From the vectors to both bodies, in km.
    pub(super) fn along(sun: Vector, moon: Vector) -> Self {
        let moon_radius = |ratio: f64| (ratio * EARTH_RADIUS_KM / length(moon)).asin();

        Self {
            sun: (SUN_RADIUS_KM / length(sun)).asin(),
            moon: moon_radius(MOON_RADIUS),
            moon_valleys: moon_radius(MOON_UMBRAL_RADIUS),
            apart: angle_between(unit(sun), unit(moon)),
        }
    }

    /// Part of the Sun's diameter that the Moon covers, negative when they are
    /// apart.
    pub(super) fn covered(&self) -> f64 {
        (self.sun + self.moon - self.apart) / (2.0 * self.sun)
    }

    /// The Moon's diameter over the Sun's.
    fn ratio(&self) -> f64 {
        self.moon_valleys / self.sun
    }

    pub(super) fn magnitude(&self) -> f64 {
        if self.past_inner_contact() < 0.0 {
            self.ratio()
        } else {
            self.covered()
        }
    }

    /// Negative while one disc lies wholly in the other.
    pub(super) fn past_inner_contact(&self) -> f64 {
        self.apart - (self.moon_valleys - self.sun).abs()
    }
}

pub(super) struct Ground {
    pub(super) point: Vector,
    /// Whether the axis meets the ground, and not only passes near it.
    pub(super) on_axis: bool,
    pub(super) moon_distance: f64,
}

impl ShadowAxis {
    /// The point of the ground on the axis, on the side of the Moon. When the axis
    /// misses the Earth, the point closest to it.
    pub(super) fn ground(&self) -> Ground {
        // Stretched along its own axis, the Earth is a sphere.
        let origin = stretch(self.closest);
        let direction = stretch(self.direction);
        let squared_length = dot(direction, direction);
        let nearest = -dot(origin, direction) / squared_length;
        let offset = length(add(origin, scale(direction, nearest)));
        let on_axis = offset < EARTH_RADIUS_KM;
        let rise = if on_axis {
            ((EARTH_RADIUS_KM.powi(2) - offset.powi(2)) / squared_length).sqrt()
        } else {
            0.0
        };
        let along = nearest - rise;
        let point = add(origin, scale(direction, along));

        Ground {
            point: squash(scale(unit(point), EARTH_RADIUS_KM)),
            on_axis,
            moon_distance: self.moon_distance + along,
        }
    }

    /// From the middle of the umbra's path to its left edge, across the direction
    /// in which the umbra moves over the ground. The slanted axis makes the umbra
    /// an ellipse there.
    pub(super) fn half_path(&self, t: Instant, clock: Clock) -> Option<Vector> {
        let ground = self.ground();
        let radius = self.umbra_radius(ground.moon_distance).abs();
        if length(self.closest) + radius > earth_outline(self.closest) {
            return None;
        }

        // The Earth turns under the axis.
        let ground_at = |seconds: f64| {
            let later = t.plus(seconds);
            let turned = sidereal_time(clock, t) - sidereal_time(clock, later);
            turn(ShadowAxis::at(later).ground().point, turned)
        };
        let motion = subtract(ground_at(1.0), ground_at(-1.0));
        let zenith = unit(normal(ground.point));
        let across = unit(cross(zenith, motion));
        let slant = dot(across, self.direction) / dot(zenith, self.direction);

        Some(scale(across, radius * slant.hypot(1.0)))
    }
}
