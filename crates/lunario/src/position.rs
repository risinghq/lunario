use std::f64::consts::{PI, TAU};

use sofars::astro::{ab, ldsun};
use sofars::pnp::{fw2m, pfw06};

use crate::ephemeris::{State, Target, earth, state};
use crate::nutation::nutation;
use crate::star::{self, Star};
use crate::time::{Instant, J2000_JD};
use crate::vector::{Vector, add, angle_between, dot, length, rotate, scale, subtract, unit};

/// The astronomical unit in km.
pub const AU_KM: f64 = 149_597_870.7;
const LIGHT_KM_PER_SECOND: f64 = 299_792.458;
/// Angle between the equator and the ecliptic at J2000, 84381.406″, in radians.
const J2000_OBLIQUITY: f64 = 84_381.406 / 3_600.0 * PI / 180.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Body {
    Sun,
    Moon,
    Mercury,
    Venus,
    Mars,
    Jupiter,
    Saturn,
    Uranus,
    Neptune,
}

/// Anything in the sky that has a [`position`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Object {
    Body(Body),
    Star(Star),
}

impl From<Body> for Object {
    fn from(body: Body) -> Self {
        Object::Body(body)
    }
}

impl From<Star> for Object {
    fn from(star: Star) -> Self {
        Object::Star(star)
    }
}

/// Where an object appears from the centre of the Earth, against the true equator
/// and equinox of date. Angles are in radians.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Position {
    /// From 0 to 2π.
    pub right_ascension: f64,
    pub declination: f64,
    /// Ecliptic longitude, from 0 to 2π.
    pub longitude: f64,
}

/// Apparent position of a body or a star, with aberration and, for the planets
/// and the stars, the bending of light by the Sun. A body has its light time
/// taken off, and a star has its proper motion and parallax added.
///
/// # Panics
///
/// If `t` is more than half a year outside [`Year::FIRST`] to [`Year::LAST`].
///
/// [`Year::FIRST`]: crate::Year::FIRST
/// [`Year::LAST`]: crate::Year::LAST
pub fn position(object: impl Into<Object>, t: Instant) -> Position {
    of_date(apparent_direction(object.into(), t), t)
}

/// Angle between two objects as they appear from the centre of the Earth, in
/// radians.
///
/// # Panics
///
/// As [`position`] does.
pub fn separation(a: impl Into<Object>, b: impl Into<Object>, t: Instant) -> f64 {
    angle_between(
        apparent_direction(a.into(), t),
        apparent_direction(b.into(), t),
    )
}

/// Distance between the centres of the Earth and a body at one instant,
/// without light time.
///
/// # Panics
///
/// As [`position`] does.
pub fn distance_km(body: Body, t: Instant) -> f64 {
    length(subtract(barycentric(body, t), earth(t).position))
}

/// Vector in km from the Earth's centre to where an object appears, against the
/// true equator and equinox of date.
pub(crate) fn apparent_vector(object: impl Into<Object>, t: Instant) -> Vector {
    let object = object.into();
    let direction = rotate(Orientation::at(t).from_icrs, apparent_direction(object, t));
    let distance_km = match object {
        Object::Body(body) => length(light_path(body, t, earth(t).position)),
        Object::Star(star) => star::distance_km(star),
    };

    scale(direction, distance_km)
}

/// Apparent ecliptic longitude of a body against the equinox of J2000, which
/// does not move with the years as the one in [`Position`] does.
pub(crate) fn j2000_longitude(body: Body, t: Instant) -> f64 {
    let [x, y, z] = apparent_direction(body.into(), t);

    (y * J2000_OBLIQUITY.cos() + z * J2000_OBLIQUITY.sin()).atan2(x)
}

/// Vector in AU from the Earth's centre to an object, against the ecliptic and
/// equinox of J2000. It is where the object is, not where its light shows it.
pub fn vector_from_earth(object: impl Into<Object>, t: Instant) -> [f64; 3] {
    let observer = earth(t).position;
    let km = match object.into() {
        Object::Body(body) => subtract(barycentric(body, t), observer),
        Object::Star(star) => scale(star::direction(star, t, observer), star::distance_km(star)),
    };
    let [x, y, z] = scale(km, 1.0 / AU_KM);
    let (sin, cos) = J2000_OBLIQUITY.sin_cos();

    [x, y * cos + z * sin, z * cos - y * sin]
}

/// Unit vector to where an object appears, on the ICRS axes.
fn apparent_direction(object: Object, t: Instant) -> Vector {
    let observer = earth(t);
    let astrometric = match object {
        Object::Body(body) => unit(light_path(body, t, observer.position)),
        Object::Star(star) => star::direction(star, t, observer.position),
    };
    let natural = match object {
        Object::Body(Body::Sun | Body::Moon) => astrometric,
        _ => bend_around_sun(astrometric, t, observer.position),
    };

    aberrate(natural, t, observer)
}

fn barycentric(body: Body, t: Instant) -> Vector {
    let target = match body {
        Body::Moon => {
            let barycenter = state(Target::EarthMoonBarycenter, t).position;
            return add(barycenter, state(Target::Moon, t).position);
        }
        Body::Sun => Target::Sun,
        Body::Mercury => Target::Mercury,
        Body::Venus => Target::Venus,
        Body::Mars => Target::Mars,
        Body::Jupiter => Target::Jupiter,
        Body::Saturn => Target::Saturn,
        Body::Uranus => Target::Uranus,
        Body::Neptune => Target::Neptune,
    };

    state(target, t).position
}

/// Vector from the observer to where the body was when its light left it.
fn light_path(body: Body, t: Instant, observer: Vector) -> Vector {
    let mut path = subtract(barycentric(body, t), observer);
    for _ in 0..3 {
        let light_time = length(path) / LIGHT_KM_PER_SECOND;
        path = subtract(barycentric(body, t.plus(-light_time)), observer);
    }
    path
}

fn bend_around_sun(direction: Vector, t: Instant, observer: Vector) -> Vector {
    let from_sun = subtract(observer, state(Target::Sun, t).position);

    ldsun(direction, unit(from_sun), length(from_sun) / AU_KM)
}

fn aberrate(direction: Vector, t: Instant, observer: State) -> Vector {
    let sun_distance = length(subtract(observer.position, state(Target::Sun, t).position));
    let velocity = scale(observer.velocity, 1.0 / LIGHT_KM_PER_SECOND);
    let inverse_lorentz = (1.0 - dot(velocity, velocity)).sqrt();

    ab(&direction, &velocity, sun_distance / AU_KM, inverse_lorentz)
}

/// How the Earth's true equator and equinox lie at one instant.
pub(crate) struct Orientation {
    /// The matrix that turns an ICRS vector to them.
    pub from_icrs: [Vector; 3],
    obliquity: f64,
}

impl Orientation {
    pub fn at(t: Instant) -> Self {
        let (gamma, phi, psi, mean_obliquity) = pfw06(J2000_JD, t.days());
        let nutation = nutation(t.days());
        let obliquity = mean_obliquity + nutation.obliquity;

        Self {
            from_icrs: fw2m(gamma, phi, psi + nutation.longitude, obliquity),
            obliquity,
        }
    }
}

/// Turn an ICRS direction to the equator and equinox of date.
fn of_date(direction: Vector, t: Instant) -> Position {
    let Orientation {
        from_icrs,
        obliquity,
    } = Orientation::at(t);
    let [x, y, z] = rotate(from_icrs, direction);
    let ecliptic_y = y * obliquity.cos() + z * obliquity.sin();

    Position {
        right_ascension: y.atan2(x).rem_euclid(TAU),
        declination: z.asin(),
        longitude: ecliptic_y.atan2(x).rem_euclid(TAU),
    }
}
