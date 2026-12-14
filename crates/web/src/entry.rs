//! An event as the page reads it.

use std::fmt::Debug;

use lunario::calendar::{Event, Phenomenon};
use lunario::{Span, Year, english, spanish};
use serde::Serialize;

use crate::{ends, milliseconds};

#[derive(Serialize)]
pub struct Entry {
    at: f64,
    kind: &'static str,
    title: Title,
    objects: Vec<String>,
    /// The first and the last contact anywhere on the Earth.
    #[serde(skip_serializing_if = "Option::is_none")]
    span: Option<[f64; 2]>,
    #[serde(flatten)]
    details: Details,
}

#[derive(Serialize)]
struct Title {
    es: String,
    en: String,
}

/// The values a page shows beside the title. Each kind has its own.
#[derive(Default, Serialize)]
#[serde(rename_all = "camelCase")]
struct Details {
    /// The Moon's phase, or the type of an eclipse.
    #[serde(skip_serializing_if = "Option::is_none")]
    variant: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    distance_km: Option<f64>,
    /// Between the two objects, or from the Sun. In degrees.
    #[serde(skip_serializing_if = "Option::is_none")]
    separation: Option<f64>,
    /// Meteors an hour with the radiant overhead.
    #[serde(skip_serializing_if = "Option::is_none")]
    rate: Option<u32>,
    /// Right ascension and declination of a shower's radiant, in degrees.
    #[serde(skip_serializing_if = "Option::is_none")]
    radiant: Option<[f64; 2]>,
}

impl Entry {
    pub fn new(event: &Event, year: &Year) -> Self {
        let (kind, details) = describe(&event.phenomenon);

        Self {
            at: milliseconds(event.instant),
            kind,
            title: Title {
                es: spanish::title(event, year),
                en: english::title(event, year),
            },
            objects: event.phenomenon.objects().into_iter().map(name).collect(),
            span: span(&event.phenomenon).map(ends),
            details,
        }
    }
}

fn describe(phenomenon: &Phenomenon) -> (&'static str, Details) {
    let none = Details::default();

    match phenomenon {
        Phenomenon::Season(_) => ("season", none),
        Phenomenon::Perihelion(apsis) | Phenomenon::Aphelion(apsis) => {
            ("earth_apsis", at_distance(apsis.distance_km))
        }
        Phenomenon::OverheadSun(_) => ("overhead_sun", none),
        Phenomenon::MoonPhase(phase) => (
            "moon_phase",
            Details {
                variant: Some(name(phase.phase)),
                ..at_distance(phase.distance_km)
            },
        ),
        Phenomenon::NotableFullMoon(moon) => (
            "moon_phase",
            Details {
                variant: Some(name(moon.full_moon.phase)),
                ..at_distance(moon.full_moon.distance_km)
            },
        ),
        Phenomenon::MoonApsis(apsis) => ("moon_apsis", at_distance(apsis.distance_km)),
        Phenomenon::SolarEclipse(eclipse) => ("solar_eclipse", of_type(eclipse.kind)),
        Phenomenon::LunarEclipse(eclipse) => ("lunar_eclipse", of_type(eclipse.kind)),
        Phenomenon::Occultation(_) => ("occultation", none),
        Phenomenon::Conjunction { conjunction, .. } => {
            ("conjunction", apart(conjunction.offset.abs()))
        }
        Phenomenon::SolarConjunction { conjunction, .. } => (
            "solar_conjunction",
            apart(conjunction.conjunction.offset.abs()),
        ),
        Phenomenon::Opposition { .. } => ("opposition", none),
        Phenomenon::GreatestElongation { elongation, .. } => {
            ("greatest_elongation", apart(elongation.separation))
        }
        Phenomenon::ClosestApproach { approach, .. } => {
            ("closest_approach", apart(approach.separation))
        }
        Phenomenon::MeteorShower(peak) => (
            "meteor_shower",
            Details {
                rate: Some(peak.shower.zenithal_rate()),
                radiant: Some([
                    peak.shower.right_ascension().to_degrees(),
                    peak.shower.declination().to_degrees(),
                ]),
                ..none
            },
        ),
    }
}

fn span(phenomenon: &Phenomenon) -> Option<Span> {
    match phenomenon {
        Phenomenon::SolarEclipse(eclipse) => Some(eclipse.penumbra.touching),
        Phenomenon::LunarEclipse(eclipse) => Some(eclipse.penumbra.touching),
        Phenomenon::Occultation(occultation) => Some(occultation.span),
        _ => None,
    }
}

fn at_distance(km: f64) -> Details {
    Details {
        distance_km: Some(km),
        ..Details::default()
    }
}

fn apart(radians: f64) -> Details {
    Details {
        separation: Some(radians.to_degrees()),
        ..Details::default()
    }
}

fn of_type(kind: impl Debug) -> Details {
    Details {
        variant: Some(name(kind)),
        ..Details::default()
    }
}

/// `Body(Moon)` as `moon` and `FirstQuarter` as `first_quarter`.
pub fn name(variant: impl Debug) -> String {
    let text = format!("{variant:?}");
    let variant = text
        .split_once('(')
        .map_or(text.as_str(), |(_, inner)| inner.trim_end_matches(')'));
    let mut name = String::new();

    for character in variant.chars() {
        if character.is_uppercase() && !name.is_empty() {
            name.push('_');
        }
        name.extend(character.to_lowercase());
    }
    name
}
