//! What a map of an eclipse is drawn from: where each place stands in it, the
//! path of the umbra, and the Moon against the Earth's shadow.

use super::ground::Discs;
use super::{EarthShadow, LunarEclipse, ShadowAxis, SolarEclipse};
use crate::observer::{
    EARTH_RADIUS_KM, Place, RISE_ALTITUDE, direction, normal, sidereal_time, surface,
};
use crate::position::{Body, apparent_vector};
use crate::time::{Clock, HOUR, Instant, Span};
use crate::vector::{Vector, add, cross, dot, length, scale, subtract, turn, unit};

const STEP: f64 = 120.0;
const PATH_STEP: f64 = 60.0;

/// The Sun and the Moon from the first contact of a solar eclipse to the last,
/// ready to be looked at from many places.
pub struct Footprint {
    steps: Vec<Step>,
}

/// The vectors turn with the Earth, with the first axis at Greenwich.
struct Step {
    instant: Instant,
    sun: Vector,
    moon: Vector,
}

/// How a place stands in a solar eclipse, whether or not it sees it. The values
/// change smoothly from place to place, so a map can draw lines through them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Standing {
    pub maximum: Instant,
    /// Part of the Sun's diameter that the Moon covers at that maximum, negative
    /// where the discs stay apart.
    pub magnitude: f64,
    /// The Sun's height at that maximum over its height as it rises, in radians.
    pub sun_up: f64,
    /// Positive where some of the eclipse is seen. Only its sign has a meaning.
    pub seen: f64,
}

/// The umbra on the ground at one instant.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PathPoint {
    pub instant: Instant,
    pub centre: Place,
    /// The two edges of the path, unless one of them misses the Earth.
    pub edges: Option<[Place; 2]>,
    /// Whether the eclipse is total here, and not annular.
    pub total: bool,
}

/// The places that have the Moon on their horizon at one instant.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Horizon {
    /// The place with the Moon overhead.
    pub zenith: Place,
    /// From that place to the horizon, as an angle from the Earth's centre.
    pub radius: f64,
}

/// The Moon's disc beside the axis of the Earth's shadow, in radians, seen from
/// the Earth's centre.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MoonBesideShadow {
    pub east: f64,
    pub north: f64,
    pub radius: f64,
}

impl SolarEclipse {
    pub fn footprint(&self, clock: Clock) -> Footprint {
        let steps = instants(self.penumbra.touching, STEP)
            .map(|instant| {
                let turned = -sidereal_time(clock, instant);
                let seen = |body| turn(apparent_vector(body, instant), turned);

                Step {
                    instant,
                    sun: seen(Body::Sun),
                    moon: seen(Body::Moon),
                }
            })
            .collect();

        Footprint { steps }
    }

    /// Where the axis of the shadow meets the ground, minute by minute. It is
    /// empty when the axis misses the Earth.
    pub fn path(&self, clock: Clock) -> Vec<PathPoint> {
        let Some(umbra) = self.umbra else {
            return Vec::new();
        };

        instants(umbra.touching, PATH_STEP)
            .filter_map(|instant| ShadowAxis::at(instant).path_point(instant, clock))
            .collect()
    }

    /// The place nearest to the axis of the shadow. At the first and the last
    /// contact it is where the shadow touches the Earth.
    pub fn nearest_place(&self, t: Instant, clock: Clock) -> Place {
        Place::under(normal(ShadowAxis::at(t).ground().point), clock, t)
    }
}

impl ShadowAxis {
    fn path_point(&self, instant: Instant, clock: Clock) -> Option<PathPoint> {
        let ground = self.ground();
        if !ground.on_axis {
            return None;
        }
        let place = |point| Place::under(normal(point), clock, instant);

        Some(PathPoint {
            instant,
            centre: place(ground.point),
            edges: self
                .half_path(instant, clock)
                .map(|half| [add(ground.point, half), subtract(ground.point, half)].map(place)),
            total: self.umbra_radius(ground.moon_distance) > 0.0,
        })
    }
}

impl Footprint {
    pub fn at(&self, place: Place) -> Standing {
        let zenith = direction(place.longitude, place.latitude);
        let position_km = surface(zenith);
        let views: Vec<(f64, f64)> = self
            .steps
            .iter()
            .map(|step| {
                let sun = subtract(step.sun, position_km);
                let moon = subtract(step.moon, position_km);
                let sun_up = dot(unit(sun), zenith).asin() - RISE_ALTITUDE.to_radians();

                (Discs::along(sun, moon).covered(), sun_up)
            })
            .collect();

        let best = (0..views.len())
            .max_by(|&a, &b| views[a].0.total_cmp(&views[b].0))
            .expect("an eclipse lasts longer than one step");
        let (offset, magnitude) = peak(
            views[best.saturating_sub(1)].0,
            views[best].0,
            views[(best + 1).min(views.len() - 1)].0,
        );

        Standing {
            maximum: self.steps[best].instant.plus(offset * STEP),
            magnitude,
            sun_up: views[best].1,
            seen: views
                .iter()
                .map(|&(covered, sun_up)| covered.min(sun_up))
                .fold(f64::NEG_INFINITY, f64::max),
        }
    }
}

/// Top of the parabola through three values one step apart, as its distance from
/// the middle one, in steps, and its height.
fn peak(before: f64, middle: f64, after: f64) -> (f64, f64) {
    let bend = before - 2.0 * middle + after;
    if bend >= 0.0 {
        return (0.0, middle);
    }
    let offset = ((before - after) / (2.0 * bend)).clamp(-0.5, 0.5);

    (offset, middle - (before - after) * offset / 4.0)
}

impl LunarEclipse {
    pub fn horizon(&self, t: Instant, clock: Clock) -> Horizon {
        let moon = apparent_vector(Body::Moon, t);
        let zenith_distance = (90.0 - RISE_ALTITUDE).to_radians();
        let parallax = (EARTH_RADIUS_KM / length(moon) * zenith_distance.sin()).asin();

        Horizon {
            zenith: Place::under(moon, clock, t),
            radius: zenith_distance - parallax,
        }
    }

    pub fn moon_beside_shadow(&self, t: Instant) -> MoonBesideShadow {
        let axis = scale(unit(apparent_vector(Body::Sun, t)), -1.0);
        let [east, north] = beside(axis, unit(apparent_vector(Body::Moon, t)));

        MoonBesideShadow {
            east,
            north,
            radius: EarthShadow::at(t).moon_radius,
        }
    }

    /// How far the ecliptic turns from east to north where it crosses the axis of
    /// the shadow, in radians.
    pub fn ecliptic_tilt(&self) -> f64 {
        // The Sun moves along the ecliptic, and the shadow opposite to it.
        let shadow = |seconds| {
            let sun = apparent_vector(Body::Sun, self.maximum.plus(seconds));
            scale(unit(sun), -1.0)
        };
        let [east, north] = beside(shadow(0.0), shadow(6.0 * HOUR));

        north.atan2(east)
    }
}

/// How far a direction lies to the east and to the north of another one near it.
fn beside(origin: Vector, other: Vector) -> [f64; 2] {
    let east = unit(cross([0.0, 0.0, 1.0], origin));

    [dot(other, east), dot(other, cross(origin, east))]
}

/// Both ends of the span and the instants between them, at most `step` apart.
fn instants(span: Span, step: f64) -> impl Iterator<Item = Instant> {
    let count = (span.seconds() / step).ceil().max(1.0);

    (0..=count as u32).map(move |i| span.start.plus(span.seconds() * f64::from(i) / count))
}
