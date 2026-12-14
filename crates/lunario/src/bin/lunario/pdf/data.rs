//! The year laid out as rows of finished strings, one key per table.

use std::collections::BTreeMap;

use lunario::calendar::{Event, Phenomenon};
use lunario::meteors::{MonthDay, ShowerPeak};
use lunario::moon::{ApsisKind, NotableFullMoon, angular_diameter};
use lunario::planets::{self, Side};
use lunario::sun::{self, Passage};
use lunario::{AU_KM, Body, DateTime, Instant, Object, Year, peru, position, spanish};
use serde_json::{Value, json};

use super::{angle, eclipses, occultations};
use crate::when::{in_peru, to_minute, to_second};

type Rows = Vec<Vec<String>>;

pub fn document(year: &Year, events: &[Event]) -> Value {
    json!({
        "year": year.number(),
        "sun": {
            "days": ephemeris(year),
            "seasons": seasons(year, events),
            "apsides": sun_apsides(year, events),
            "zenith": passages(year, sun::zenith_passages),
            "nadir": passages(year, sun::nadir_passages),
        },
        "moon": {
            "phases": phases(year, events),
            "apsides": moon_apsides(year, events),
            "supermoons": notable_full_moons(year, events, ApsisKind::Perigee),
            "micromoons": notable_full_moons(year, events, ApsisKind::Apogee),
        },
        "eclipses": eclipses::chapter(year, events),
        "conjunctions": {
            "sun": solar_conjunctions(year, events),
            "moon_planets": conjunctions(year, events, Body::Moon, |other| matches!(other, Object::Body(_))),
            "moon_stars": conjunctions(year, events, Body::Moon, |other| matches!(other, Object::Star(_))),
            "planets": by_body(&planets::ALL, |planet| {
                conjunctions(year, events, planet, |other| other != Object::Body(Body::Moon))
            }),
        },
        "oppositions": oppositions(year, events),
        "elongations": elongations(year, events),
        "approaches": by_body(
            &[&[Body::Moon], planets::ALL.as_slice()].concat(),
            |body| approaches(year, events, body),
        ),
        "occultations": occultations::section(year, events),
        "meteors": meteors(year, events),
        "days": chronology(year, events),
    })
}

/// `Ene 3`.
pub fn day(year: &Year, instant: Instant) -> String {
    let at = to_minute(year, instant);
    month_day(at.month, at.day)
}

/// `3 de enero`.
pub fn day_in_words(year: &Year, instant: Instant) -> String {
    let at = to_minute(year, instant);
    format!("{} de {}", at.day, month(at.month))
}

/// `03:34`.
pub fn minute(year: &Year, instant: Instant) -> String {
    let at = to_minute(year, instant);
    format!("{:02}:{:02}", at.hour, at.minute)
}

/// `03:34:12`.
pub fn second(year: &Year, instant: Instant) -> String {
    let at = to_second(year, instant);
    format!("{:02}:{:02}:{:02}", at.hour, at.minute, at.second as u32)
}

/// The hour in Peru of something that starts at `start`: `23:34`, or
/// `Ene 4, 00:12` when its day there is another.
pub fn minute_in_peru(year: &Year, instant: Instant, start: Instant) -> String {
    let local = in_peru(instant);
    let today = day(year, local);
    if today == day(year, in_peru(start)) {
        minute(year, local)
    } else {
        format!("{today}, {}", minute(year, local))
    }
}

fn month(number: i32) -> &'static str {
    spanish::MONTHS[number as usize - 1]
}

fn month_day(number: i32, day: i32) -> String {
    let mut letters = month(number).chars().take(3);
    let capital = letters.next().map(|letter| letter.to_ascii_uppercase());

    format!(
        "{} {day}",
        capital.into_iter().chain(letters).collect::<String>()
    )
}

/// One entry for each body that has rows.
fn by_body(bodies: &[Body], rows: impl Fn(Body) -> Rows) -> Value {
    bodies
        .iter()
        .map(|&body| (body, rows(body)))
        .filter(|(_, rows)| !rows.is_empty())
        .map(|(body, rows)| json!({ "body": spanish::body_name(body), "rows": rows }))
        .collect()
}

/// The events that make a row, in time order.
fn rows(events: &[Event], row: impl Fn(&Event) -> Option<Vec<String>>) -> Rows {
    events.iter().filter_map(row).collect()
}

fn ephemeris(year: &Year) -> Rows {
    sun::days(year)
        .into_iter()
        .map(|midnight| {
            vec![
                day(year, midnight.instant),
                angle::hours(midnight.position.right_ascension, 3).spaced(),
                angle::degrees(midnight.position.declination, 2).signed_spaced(),
                format!("{:.9}", midnight.distance_km / AU_KM),
            ]
        })
        .collect()
}

fn seasons(year: &Year, events: &[Event]) -> Rows {
    rows(events, |event| match event.phenomenon {
        Phenomenon::Season(season) => Some(vec![
            spanish::season_name(season).to_owned(),
            day(year, event.instant),
            second(year, event.instant),
        ]),
        _ => None,
    })
}

fn sun_apsides(year: &Year, events: &[Event]) -> Rows {
    rows(events, |event| {
        let (name, apsis) = match event.phenomenon {
            Phenomenon::Perihelion(apsis) => ("Perihelio", apsis),
            Phenomenon::Aphelion(apsis) => ("Afelio", apsis),
            _ => return None,
        };
        Some(vec![
            name.to_owned(),
            day(year, event.instant),
            second(year, event.instant),
            format!("{:.9}", apsis.distance_km / AU_KM),
        ])
    })
}

/// The passages over each city, on its own clock.
fn passages(year: &Year, find: fn(&Year, lunario::Place) -> Vec<Passage>) -> Rows {
    peru::CITIES
        .iter()
        .map(|city| {
            let mut row = vec![city.name.to_owned()];
            row.extend(find(year, city.place).into_iter().flat_map(|passage| {
                let local = in_peru(passage.instant);
                [
                    day(year, local),
                    minute(year, local),
                    angle::degrees(passage.offset, 0).with_degree_units(),
                ]
            }));
            row
        })
        .collect()
}

fn distance_and_diameter(distance_km: f64) -> [String; 2] {
    [
        format!("{distance_km:.0}"),
        format!("{:.2}", angular_diameter(distance_km).to_degrees() * 60.0),
    ]
}

fn phases(year: &Year, events: &[Event]) -> Rows {
    rows(events, |event| {
        let phase = match event.phenomenon {
            Phenomenon::MoonPhase(phase) => phase,
            Phenomenon::NotableFullMoon(NotableFullMoon { full_moon, .. }) => full_moon,
            _ => return None,
        };
        let mut row = vec![
            capitalized(spanish::phase_name(phase.phase)),
            day(year, event.instant),
            minute(year, event.instant),
        ];
        row.extend(distance_and_diameter(phase.distance_km));
        Some(row)
    })
}

fn capitalized(text: &str) -> String {
    let mut letters = text.chars();
    letters
        .next()
        .into_iter()
        .flat_map(char::to_uppercase)
        .chain(letters)
        .collect()
}

fn moon_apsides(year: &Year, events: &[Event]) -> Rows {
    rows(events, |event| {
        let Phenomenon::MoonApsis(apsis) = event.phenomenon else {
            return None;
        };
        let name = match apsis.kind {
            ApsisKind::Perigee => "Perigeo",
            ApsisKind::Apogee => "Apogeo",
        };
        let mut row = vec![
            name.to_owned(),
            day(year, event.instant),
            minute(year, event.instant),
        ];
        row.extend(distance_and_diameter(apsis.distance_km));
        Some(row)
    })
}

fn notable_full_moons(year: &Year, events: &[Event], near: ApsisKind) -> Value {
    let notable: Vec<NotableFullMoon> = events
        .iter()
        .filter_map(|event| match event.phenomenon {
            Phenomenon::NotableFullMoon(full_moon) if full_moon.near == near => Some(full_moon),
            _ => None,
        })
        .collect();

    let rows: Rows = notable
        .iter()
        .map(|notable| {
            let full_moon = notable.full_moon;
            let mut row = vec![
                day(year, full_moon.instant),
                minute(year, full_moon.instant),
            ];
            row.extend(distance_and_diameter(full_moon.distance_km));
            row.push(format!("{:.3}", notable.fraction));
            row
        })
        .collect();
    let extreme = notable
        .iter()
        .find(|notable| notable.extreme)
        .map(|notable| day_in_words(year, notable.full_moon.instant));

    json!({ "rows": rows, "extreme": extreme })
}

fn solar_conjunctions(year: &Year, events: &[Event]) -> Rows {
    rows(events, |event| {
        let Phenomenon::SolarConjunction {
            planet,
            conjunction: meeting,
        } = event.phenomenon
        else {
            return None;
        };
        let kind = match (planet, meeting.side) {
            (Body::Mercury | Body::Venus, Side::Inferior) => "Inferior",
            (Body::Mercury | Body::Venus, Side::Superior) => "Superior",
            _ => "",
        };
        Some(vec![
            day(year, event.instant),
            minute(year, event.instant),
            spanish::body_name(planet).to_owned(),
            kind.to_owned(),
            angle::hours(meeting.conjunction.right_ascension, 1).spaced(),
            angle::north_south(meeting.conjunction.offset),
        ])
    })
}

/// The conjunctions of one body with each object `shown` accepts. The last
/// column is how far that object lies from the body.
fn conjunctions(year: &Year, events: &[Event], body: Body, shown: impl Fn(Object) -> bool) -> Rows {
    rows(events, |event| {
        let Phenomenon::Conjunction {
            first,
            second,
            conjunction,
        } = event.phenomenon
        else {
            return None;
        };
        let (other, offset) = if first == Object::Body(body) {
            (second, conjunction.offset)
        } else if second == Object::Body(body) {
            (first, -conjunction.offset)
        } else {
            return None;
        };

        shown(other).then(|| {
            vec![
                day(year, event.instant),
                minute(year, event.instant),
                spanish::object_name(other).to_owned(),
                angle::hours(conjunction.right_ascension, 1).spaced(),
                angle::north_south(offset),
            ]
        })
    })
}

fn oppositions(year: &Year, events: &[Event]) -> Rows {
    rows(events, |event| {
        let Phenomenon::Opposition { planet, opposition } = event.phenomenon else {
            return None;
        };
        let sun = position(Body::Sun, event.instant);
        Some(vec![
            day(year, event.instant),
            minute(year, event.instant),
            spanish::body_name(planet).to_owned(),
            angle::hours(opposition.right_ascension, 1).spaced(),
            angle::hours(sun.right_ascension, 1).spaced(),
        ])
    })
}

fn elongations(year: &Year, events: &[Event]) -> Rows {
    rows(events, |event| {
        let Phenomenon::GreatestElongation { planet, elongation } = event.phenomenon else {
            return None;
        };
        Some(vec![
            day(year, event.instant),
            minute(year, event.instant),
            spanish::body_name(planet).to_owned(),
            capitalized(spanish::direction(elongation.direction)),
            format!("{:.2}", elongation.separation.to_degrees()),
        ])
    })
}

fn approaches(year: &Year, events: &[Event], body: Body) -> Rows {
    rows(events, |event| {
        let Phenomenon::ClosestApproach {
            first,
            second,
            approach,
        } = event.phenomenon
        else {
            return None;
        };
        let other = match body {
            _ if body == first => second,
            _ if body == second => first,
            _ => return None,
        };
        Some(vec![
            day(year, event.instant),
            minute(year, event.instant),
            spanish::body_name(other).to_owned(),
            format!("{:.2}", approach.separation.to_degrees()),
        ])
    })
}

fn meteors(year: &Year, events: &[Event]) -> Rows {
    rows(events, |event| {
        let Phenomenon::MeteorShower(peak) = event.phenomenon else {
            return None;
        };
        let [first, last] = peak
            .shower
            .active()
            .map(|MonthDay { month, day }| month_day(month, day));
        Some(vec![
            spanish::shower_name(peak.shower).to_owned(),
            day(year, event.instant),
            format!("{first} – {last}"),
            format!("{:.0}", peak.shower.right_ascension().to_degrees()),
            angle::signed_degrees(peak.shower.declination()),
            peak.shower.zenithal_rate().to_string(),
            night_in_lima(year, &peak),
        ])
    })
}

/// `Ene 3, 23:50 – 05:41`, with the day the hours start on.
fn night_in_lima(year: &Year, peak: &ShowerPeak) -> String {
    peak.night(peru::LIMA.place, year.clock())
        .map_or_else(String::new, |night| {
            let start = in_peru(night.start);
            format!(
                "{}, {} – {}",
                day(year, start),
                minute(year, start),
                minute(year, in_peru(night.end))
            )
        })
}

/// Every day of the year, with or without events.
fn chronology(year: &Year, events: &[Event]) -> Value {
    let date = |at: DateTime| (at.year, at.month, at.day);
    let mut days: BTreeMap<(i32, i32, i32), Rows> = sun::days(year)
        .iter()
        .map(|midnight| (date(to_minute(year, midnight.instant)), Rows::new()))
        .collect();

    for event in events {
        let utc = date(to_minute(year, event.instant));
        let local = in_peru(event.instant);
        let eve = if date(to_minute(year, local)) == utc {
            ""
        } else {
            "*"
        };

        days.entry(utc).or_default().push(vec![
            minute(year, event.instant),
            format!("{}{eve}", minute(year, local)),
            spanish::describe(event, year),
        ]);
    }

    let days: Vec<_> = days.into_iter().collect();
    days.chunk_by(|((_, a, _), _), ((_, b, _), _)| a == b)
        .map(|days| {
            let ((_, number, _), _) = days[0];
            let days: Vec<Value> = days
                .iter()
                .map(|((_, month, day), events)| {
                    json!({ "day": month_day(*month, *day), "events": events })
                })
                .collect();
            json!({ "month": capitalized(month(number)), "days": days })
        })
        .collect()
}
