//! Where everything is at one instant, for a page that draws it.

use lunario::{Body, Instant, Object, Place, Star, distance_km, position, vector_from_earth};
use wasm_bindgen::prelude::wasm_bindgen;

use crate::CLOCK;
use crate::entry::name;

const BODIES: [Body; 9] = [
    Body::Sun,
    Body::Moon,
    Body::Mercury,
    Body::Venus,
    Body::Mars,
    Body::Jupiter,
    Body::Saturn,
    Body::Uranus,
    Body::Neptune,
];

/// The names of the objects, in the order `sky` gives them in.
#[wasm_bindgen]
pub fn objects() -> Vec<String> {
    all().map(name).collect()
}

/// Greenwich sidereal time, then six values for each object: the longitude and
/// latitude of the place with it overhead, its distance in km, and the vector to
/// it from the Earth in astronomical units on the ecliptic of J2000. A star has
/// no distance.
#[wasm_bindgen]
pub fn sky(milliseconds: f64) -> Vec<f64> {
    let t = CLOCK.at_unix_seconds(milliseconds / 1_000.0);
    let sidereal_time =
        position(Body::Sun, t).right_ascension - Place::overhead(Body::Sun, CLOCK, t).longitude;

    std::iter::once(sidereal_time.to_degrees().rem_euclid(360.0))
        .chain(all().flat_map(|object| values(object, t)))
        .collect()
}

fn values(object: Object, t: Instant) -> [f64; 6] {
    let overhead = Place::overhead(object, CLOCK, t);
    let distance = match object {
        Object::Body(body) => distance_km(body, t),
        Object::Star(_) => f64::INFINITY,
    };
    let [x, y, z] = vector_from_earth(object, t);

    [
        overhead.longitude.to_degrees(),
        overhead.latitude.to_degrees(),
        distance,
        x,
        y,
        z,
    ]
}

fn all() -> impl Iterator<Item = Object> {
    BODIES
        .map(Object::from)
        .into_iter()
        .chain(Star::ALL.map(Object::from))
}
