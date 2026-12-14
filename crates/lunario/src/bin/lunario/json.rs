//! The whole calendar as data. Angles are in degrees, hours in UTC.

use lunario::calendar::{Event, Phenomenon};
use lunario::eclipses::{Contacts, Greatest, View};
use lunario::occultations::{Contact, Occultation};
use lunario::{AU_KM, Instant, Object, Place, Span, Year, peru, spanish, sun};
use serde::Serialize;
use serde_json::{Map, Value, json};

use crate::when::{iso, iso_date};

#[derive(Serialize)]
struct Document {
    year: i32,
    sun: Vec<Value>,
    overhead: Vec<Value>,
    events: Vec<Value>,
}

pub fn render(year: &Year, events: &[Event]) -> serde_json::Result<String> {
    let document = Document {
        year: year.number(),
        sun: sun::days(year)
            .iter()
            .map(|day| sun_day(year, day))
            .collect(),
        overhead: peru::CITIES
            .iter()
            .map(|city| overhead(year, city))
            .collect(),
        events: events.iter().map(|event| entry(year, event)).collect(),
    };
    serde_json::to_string_pretty(&document).map(|text| text + "\n")
}

/// The Sun at 00:00 UTC.
fn sun_day(year: &Year, day: &sun::Day) -> Value {
    json!({
        "date": iso_date(year.clock().date_time(day.instant)),
        "right_ascension": degrees(day.position.right_ascension),
        "declination": degrees(day.position.declination),
        "distance_au": rounded(day.distance_km / AU_KM, 9),
    })
}

fn overhead(year: &Year, city: &peru::City) -> Value {
    let passages = |passages: Vec<sun::Passage>| -> Vec<Value> {
        passages
            .iter()
            .map(|passage| {
                json!({
                    "utc": iso(year, passage.instant),
                    "offset": degrees(passage.offset),
                })
            })
            .collect()
    };

    json!({
        "city": city.name,
        "latitude": degrees(city.place.latitude),
        "longitude": degrees(city.place.longitude),
        "zenith": passages(sun::zenith_passages(year, city.place)),
        "nadir": passages(sun::nadir_passages(year, city.place)),
    })
}

/// The hour, kind and wording every event has, then what its kind adds.
fn entry(year: &Year, event: &Event) -> Value {
    let (kind, details) = details(year, &event.phenomenon);
    let mut fields = Map::new();
    fields.insert("utc".to_owned(), iso(year, event.instant).into());
    fields.insert("kind".to_owned(), kind.into());
    fields.insert(
        "description".to_owned(),
        spanish::describe(event, year).into(),
    );
    if let Value::Object(details) = details {
        fields.extend(details);
    }
    Value::Object(fields)
}

fn details(year: &Year, phenomenon: &Phenomenon) -> (&'static str, Value) {
    match phenomenon {
        Phenomenon::Season(season) => ("season", json!({ "season": name(season) })),
        Phenomenon::Perihelion(apsis) => (
            "perihelion",
            json!({ "distance_au": rounded(apsis.distance_km / AU_KM, 9) }),
        ),
        Phenomenon::Aphelion(apsis) => (
            "aphelion",
            json!({ "distance_au": rounded(apsis.distance_km / AU_KM, 9) }),
        ),
        Phenomenon::OverheadSun(_) => ("overhead_sun", json!({})),
        Phenomenon::MoonPhase(phase) => (
            "moon_phase",
            json!({
                "phase": name(&phase.phase),
                "distance_km": rounded(phase.distance_km, 3),
            }),
        ),
        Phenomenon::NotableFullMoon(moon) => (
            "moon_phase",
            json!({
                "phase": name(&moon.full_moon.phase),
                "distance_km": rounded(moon.full_moon.distance_km, 3),
                "near": name(&moon.near),
                "fraction": rounded(moon.fraction, 4),
                "extreme": moon.extreme,
            }),
        ),
        Phenomenon::MoonApsis(apsis) => (
            "moon_apsis",
            json!({
                "apsis": name(&apsis.kind),
                "distance_km": rounded(apsis.distance_km, 3),
            }),
        ),
        Phenomenon::SolarEclipse(eclipse) => (
            "solar_eclipse",
            json!({
                "type": name(&eclipse.kind),
                "visible_from_peru": peru::sees_solar(eclipse, year.clock()),
                "conjunction": iso(year, eclipse.conjunction),
                "gamma": rounded(eclipse.gamma, 4),
                "penumbra": contacts(year, &eclipse.penumbra),
                "umbra": eclipse.umbra.map(|umbra| contacts(year, &umbra)),
                "greatest": greatest(year, &eclipse.greatest(year.clock())),
                "cities": views(year, |place| eclipse.seen_from(place, year.clock())),
            }),
        ),
        Phenomenon::LunarEclipse(eclipse) => (
            "lunar_eclipse",
            json!({
                "type": name(&eclipse.kind),
                "visible_from_peru": peru::sees_lunar(eclipse, year.clock()),
                "penumbral_magnitude": rounded(eclipse.penumbral_magnitude, 4),
                "umbral_magnitude": rounded(eclipse.umbral_magnitude, 4),
                "penumbra_radius": degrees(eclipse.penumbra_radius),
                "umbra_radius": degrees(eclipse.umbra_radius),
                "penumbra": contacts(year, &eclipse.penumbra),
                "umbra": eclipse.umbra.map(|umbra| contacts(year, &umbra)),
                "zenith": coordinates(eclipse.zenith(year.clock())),
                "cities": views(year, |place| eclipse.seen_from(place, year.clock())),
            }),
        ),
        Phenomenon::Occultation(occultation) => (
            "occultation",
            json!({
                "object": object(&occultation.object),
                "visible_from_peru": peru::sees_occultation(occultation, year.clock()),
                "span": span(year, occultation.span),
                "cities": occultation_views(year, occultation),
            }),
        ),
        Phenomenon::Conjunction {
            first,
            second,
            conjunction,
        } => (
            "conjunction",
            json!({
                "first": object(first),
                "second": object(second),
                "right_ascension": degrees(conjunction.right_ascension),
                "offset": degrees(conjunction.offset),
            }),
        ),
        Phenomenon::SolarConjunction {
            planet,
            conjunction,
        } => (
            "solar_conjunction",
            json!({
                "planet": name(planet),
                "side": name(&conjunction.side),
                "right_ascension": degrees(conjunction.conjunction.right_ascension),
                "offset": degrees(conjunction.conjunction.offset),
            }),
        ),
        Phenomenon::Opposition { planet, opposition } => (
            "opposition",
            json!({
                "planet": name(planet),
                "right_ascension": degrees(opposition.right_ascension),
            }),
        ),
        Phenomenon::GreatestElongation { planet, elongation } => (
            "greatest_elongation",
            json!({
                "planet": name(planet),
                "direction": name(&elongation.direction),
                "separation": degrees(elongation.separation),
            }),
        ),
        Phenomenon::ClosestApproach {
            first,
            second,
            approach,
        } => (
            "closest_approach",
            json!({
                "first": name(first),
                "second": name(second),
                "separation": degrees(approach.separation),
            }),
        ),
        Phenomenon::MeteorShower(peak) => {
            let night = peak.night(peru::LIMA.place, year.clock());
            (
                "meteor_shower",
                json!({
                    "shower": name(&peak.shower),
                    "right_ascension": degrees(peak.shower.right_ascension()),
                    "declination": degrees(peak.shower.declination()),
                    "zenithal_hourly_rate": peak.shower.zenithal_rate(),
                    "night_in_lima": night.map(|night| span(year, night)),
                }),
            )
        }
    }
}

fn contacts(year: &Year, contacts: &Contacts) -> Value {
    json!({
        "touching": span(year, contacts.touching),
        "inside": contacts.inside.map(|inside| span(year, inside)),
    })
}

fn greatest(year: &Year, greatest: &Greatest) -> Value {
    let central = greatest.central;

    json!({
        "place": coordinates(greatest.place),
        "magnitude": rounded(greatest.magnitude, 4),
        "sun_altitude": degrees(greatest.sun_altitude),
        "sun_azimuth": degrees(greatest.sun_azimuth),
        "path_width_km": central
            .and_then(|central| central.path_width_km)
            .map(|km| rounded(km, 1)),
        "inside": central.map(|central| span(year, central.inside)),
    })
}

/// The cities that see an eclipse, and what each one sees.
fn views(year: &Year, seen_from: impl Fn(Place) -> Option<View>) -> Vec<Value> {
    peru::CITIES
        .iter()
        .filter_map(|city| {
            let view = seen_from(city.place)?;
            Some(json!({
                "city": city.name,
                "eclipse": span(year, view.eclipse),
                "seen": span(year, view.seen),
                "best": iso(year, view.best),
                "magnitude": rounded(view.magnitude, 4),
                "altitude": degrees(view.altitude),
                "inside": view.inside.map(|inside| span(year, inside)),
            }))
        })
        .collect()
}

/// The cities with the object up at either contact, by day or by night.
fn occultation_views(year: &Year, occultation: &Occultation) -> Vec<Value> {
    let contact = |contact: Contact| {
        json!({
            "utc": iso(year, contact.instant),
            "altitude": degrees(contact.altitude),
            "sun_altitude": degrees(contact.sun_altitude),
        })
    };

    peru::CITIES
        .iter()
        .filter_map(|city| {
            let view = occultation.seen_from(city.place, year.clock())?;
            Some(json!({
                "city": city.name,
                "disappearance": contact(view.disappearance),
                "reappearance": contact(view.reappearance),
            }))
        })
        .collect()
}

fn coordinates(place: Place) -> Value {
    json!({
        "latitude": degrees(place.latitude),
        "longitude": degrees(place.longitude),
    })
}

fn span(year: &Year, span: Span) -> [String; 2] {
    let at = |instant: Instant| iso(year, instant);
    [at(span.start), at(span.end)]
}

fn object(object: &Object) -> String {
    match object {
        Object::Body(body) => name(body),
        Object::Star(star) => name(star),
    }
}

/// `MarchEquinox` as `march_equinox`.
fn name(variant: &impl std::fmt::Debug) -> String {
    let mut name = String::new();
    for character in format!("{variant:?}").chars() {
        if character.is_uppercase() && !name.is_empty() {
            name.push('_');
        }
        name.extend(character.to_lowercase());
    }
    name
}

/// To a millionth of a degree, finer than the positions are known.
fn degrees(radians: f64) -> f64 {
    rounded(radians.to_degrees(), 6)
}

fn rounded(value: f64, places: i32) -> f64 {
    let scale = 10_f64.powi(places);
    (value * scale).round() / scale
}
