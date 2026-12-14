//! The calendar for a web page. Instants are Unix milliseconds, angles are
//! degrees, and north and east are positive.

mod entry;
mod feed;
mod sky;

use lunario::calendar::{self, Phenomenon};
use lunario::eclipses::PathPoint;
use lunario::{Clock, Instant, Place, Span, Year, topic};
use serde::Serialize;
use wasm_bindgen::prelude::wasm_bindgen;

use crate::entry::Entry;
pub use crate::feed::{Selection, calendar_file, feed, topics};
pub use crate::sky::{objects, sky};

const CLOCK: Clock = Clock::Utc;

#[wasm_bindgen]
pub struct Calendar {
    year: Year,
    events: Vec<calendar::Event>,
}

/// What a place sees of one event.
#[derive(Serialize)]
struct Sighting {
    start: f64,
    end: f64,
    best: f64,
    altitude: f64,
    azimuth: f64,
    /// Part of the diameter covered, for an eclipse.
    magnitude: Option<f64>,
}

/// The lines of an eclipse's central path, each point as longitude and latitude.
#[derive(Serialize)]
struct Path {
    middle: Vec<[f64; 2]>,
    edges: [Vec<[f64; 2]>; 2],
}

#[wasm_bindgen]
impl Calendar {
    #[wasm_bindgen(constructor)]
    pub fn new(year: i32) -> Result<Calendar, String> {
        let year = Year::new(year, CLOCK).map_err(|error| error.to_string())?;

        Ok(Self {
            events: calendar::events(&year),
            year,
        })
    }

    /// Every event of the year, as JSON.
    pub fn events(&self) -> String {
        let entries: Vec<_> = self
            .events
            .iter()
            .map(|event| Entry::new(event, &self.year))
            .collect();
        json(&entries)
    }

    /// What a place sees of the event at this index, as JSON. `null` for nothing.
    pub fn sighting(&self, index: usize, latitude: f64, longitude: f64) -> String {
        let sighting = self.events.get(index).and_then(|event| {
            let place = place(latitude, longitude);
            let sighting = event.seen_from(place, CLOCK)?;

            Some(Sighting {
                start: milliseconds(sighting.span.start),
                end: milliseconds(sighting.span.end),
                best: milliseconds(sighting.best),
                altitude: sighting.altitude.to_degrees(),
                azimuth: sighting.azimuth.to_degrees(),
                magnitude: match event.phenomenon {
                    Phenomenon::SolarEclipse(it) => it.seen_from(place, CLOCK),
                    Phenomenon::LunarEclipse(it) => it.seen_from(place, CLOCK),
                    _ => None,
                }
                .map(|view| view.magnitude),
            })
        });
        json(&sighting)
    }

    /// The path of the solar eclipse at this index, as JSON. `null` for another
    /// event.
    pub fn path(&self, index: usize) -> String {
        let path = match self.events.get(index).map(|event| event.phenomenon) {
            Some(Phenomenon::SolarEclipse(eclipse)) => {
                let path = eclipse.path(CLOCK);
                Some(Path {
                    middle: line(&path.middle),
                    edges: path.edges.map(|edge| line(&edge)),
                })
            }
            _ => None,
        };
        json(&path)
    }

    /// The noons with the Sun overhead at a place between the tropics, as JSON
    /// in the form of [`Calendar::events`].
    pub fn overhead(&self, latitude: f64, longitude: f64) -> String {
        let entries: Vec<_> = topic::overhead(&self.year, place(latitude, longitude))
            .map(|event| Entry::new(&event, &self.year))
            .collect();
        json(&entries)
    }
}

fn line(points: &[PathPoint]) -> Vec<[f64; 2]> {
    points
        .iter()
        .map(|point| {
            [
                point.place.longitude.to_degrees(),
                point.place.latitude.to_degrees(),
            ]
        })
        .collect()
}

fn place(latitude: f64, longitude: f64) -> Place {
    Place {
        latitude: latitude.to_radians(),
        longitude: longitude.to_radians(),
    }
}

fn milliseconds(instant: Instant) -> f64 {
    (CLOCK.unix_seconds(instant) * 1_000.0).round()
}

fn ends(span: Span) -> [f64; 2] {
    [milliseconds(span.start), milliseconds(span.end)]
}

fn json(value: &impl Serialize) -> String {
    serde_json::to_string(value).expect("the values are numbers and text")
}
