//! The Peruvian cities the calendar gives local circumstances for.

use crate::eclipses::{LunarEclipse, SolarEclipse};
use crate::observer::Place;
use crate::occultations::Occultation;
use crate::time::Clock;

/// Peru keeps UTC−5 all year.
pub const UTC_OFFSET_HOURS: i32 = -5;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct City {
    pub name: &'static str,
    pub place: Place,
}

pub const LIMA: City = city("Lima", (12, 2), (77, 1));

/// From north to south.
pub const CITIES: [City; 5] = [
    city("Iquitos", (3, 45), (73, 14)),
    city("Trujillo", (8, 6), (79, 1)),
    LIMA,
    city("Cusco", (13, 31), (71, 58)),
    city("Tacna", (18, 0), (70, 14)),
];

/// Whether any part of the eclipse is seen from one of the cities.
pub fn sees_solar(eclipse: &SolarEclipse, clock: Clock) -> bool {
    CITIES
        .iter()
        .any(|city| eclipse.seen_from(city.place, clock).is_some())
}

/// Whether the eclipse is seen from one of the cities.
pub fn sees_lunar(eclipse: &LunarEclipse, clock: Clock) -> bool {
    CITIES
        .iter()
        .any(|city| eclipse.seen_from(city.place, clock).is_some())
}

/// Whether the object is seen to vanish or come back, with the Sun down, from
/// one of the cities.
pub fn sees_occultation(occultation: &Occultation, clock: Clock) -> bool {
    CITIES
        .iter()
        .filter_map(|city| occultation.seen_from(city.place, clock))
        .any(|view| view.is_visible())
}

/// `south` and `west` are degrees and minutes.
const fn city(name: &'static str, south: (u8, u8), west: (u8, u8)) -> City {
    City {
        name,
        place: Place {
            latitude: -radians(south),
            longitude: -radians(west),
        },
    }
}

const fn radians((degrees, minutes): (u8, u8)) -> f64 {
    (degrees as f64 + minutes as f64 / 60.0).to_radians()
}
