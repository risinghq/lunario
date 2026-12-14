//! The eclipse chapter: a summary table, then the circumstances of each one.

use lunario::calendar::{Event, Phenomenon};
use lunario::eclipses::{Contacts, Greatest, LunarEclipse, SolarEclipse, View};
use lunario::{Body, Instant, Place, Span, Year, peru, position, spanish};
use serde_json::{Value, json};

use super::angle;
use super::data::{day, day_in_words, minute, second};
use super::drawing;
use crate::when::in_peru;

pub fn chapter(year: &Year, events: &[Event]) -> Value {
    let eclipses: Vec<Value> = events
        .iter()
        .filter_map(|event| match &event.phenomenon {
            Phenomenon::SolarEclipse(eclipse) => Some(solar(year, eclipse)),
            Phenomenon::LunarEclipse(eclipse) => Some(lunar(year, eclipse)),
            _ => None,
        })
        .collect();
    json!(eclipses)
}

/// The figures of the chapter: the path the template reads and its SVG.
pub fn figures(year: &Year, events: &[Event]) -> Vec<(String, Vec<u8>)> {
    let figure = |name, maximum, svg: String| (figure_path(name, year, maximum), svg.into_bytes());

    events
        .iter()
        .flat_map(|event| match &event.phenomenon {
            Phenomenon::SolarEclipse(eclipse) => vec![figure(
                "map",
                eclipse.maximum,
                drawing::solar_map(year, eclipse),
            )],
            Phenomenon::LunarEclipse(eclipse) => vec![
                figure("map", eclipse.maximum, drawing::lunar_map(year, eclipse)),
                figure("shadow", eclipse.maximum, drawing::moon_in_shadow(eclipse)),
            ],
            _ => Vec::new(),
        })
        .collect()
}

/// The day tells the eclipses of a year apart.
fn figure_path(name: &str, year: &Year, maximum: Instant) -> String {
    let at = year.clock().date_time(maximum);

    format!("/{name}-{:02}-{:02}.svg", at.month, at.day)
}

fn solar(year: &Year, eclipse: &SolarEclipse) -> Value {
    let umbra = eclipse.umbra.as_ref();
    let kind = spanish::solar_kind(eclipse.kind);
    let mut rows = vec![
        [
            "Hora de la conjunción".into(),
            second(year, eclipse.conjunction),
        ],
        ["Hora del máximo".into(), second(year, eclipse.maximum)],
    ];
    rows.extend(coordinates(eclipse.maximum));
    rows.push([
        "Contactos de la penumbra".into(),
        contacts(year, "P", Some(&eclipse.penumbra)),
    ]);
    rows.push(["Contactos de la umbra".into(), contacts(year, "U", umbra)]);
    rows.extend(greatest(&eclipse.greatest(year.clock())));

    json!({
        "body": "Sol",
        "map": figure_path("map", year, eclipse.maximum),
        "kind": kind,
        "day": day(year, eclipse.maximum),
        "long_day": day_in_words(year, eclipse.maximum),
        "maximum": minute(year, eclipse.maximum),
        "visibility": spanish::visibility(peru::sees_solar(eclipse, year.clock())),
        "rows": rows,
        "durations": durations(&eclipse.penumbra, umbra),
        "cities": cities(year, |place| eclipse.seen_from(place, year.clock())),
    })
}

fn lunar(year: &Year, eclipse: &LunarEclipse) -> Value {
    let umbra = eclipse.umbra.as_ref();
    let mut rows = vec![["Hora del máximo".into(), second(year, eclipse.maximum)]];
    rows.extend(coordinates(eclipse.maximum));
    rows.push([
        "Contactos de la penumbra".into(),
        contacts(year, "P", Some(&eclipse.penumbra)),
    ]);
    rows.push(["Contactos de la umbra".into(), contacts(year, "U", umbra)]);
    rows.push([
        "Magnitud penumbral".into(),
        format!("{:.3}", eclipse.penumbral_magnitude),
    ]);
    rows.push([
        "Magnitud umbral".into(),
        format!("{:.3}", eclipse.umbral_magnitude).replace('-', "−"),
    ]);
    rows.push([
        "Radio de la sombra de la Tierra".into(),
        format!(
            "Penumbra: {:.4}°, umbra: {:.4}°",
            eclipse.penumbra_radius.to_degrees(),
            eclipse.umbra_radius.to_degrees()
        ),
    ]);

    json!({
        "body": "Luna",
        "map": figure_path("map", year, eclipse.maximum),
        "shadow": figure_path("shadow", year, eclipse.maximum),
        "kind": spanish::lunar_kind(eclipse.kind),
        "day": day(year, eclipse.maximum),
        "long_day": day_in_words(year, eclipse.maximum),
        "maximum": minute(year, eclipse.maximum),
        "visibility": spanish::visibility(peru::sees_lunar(eclipse, year.clock())),
        "rows": rows,
        "durations": durations(&eclipse.penumbra, umbra),
        "cities": cities(year, |place| eclipse.seen_from(place, year.clock())),
    })
}

/// What each city that sees the eclipse sees of it, in Peru time.
fn cities(year: &Year, seen_from: impl Fn(Place) -> Option<View>) -> Value {
    let views: Vec<_> = peru::CITIES
        .iter()
        .filter_map(|city| Some((city.name, seen_from(city.place)?)))
        .collect();
    let Some((_, first)) = views.first() else {
        return Value::Null;
    };
    let first_day = day(year, in_peru(first.seen.start));
    // An eclipse that crosses midnight names the day where it changes.
    let hour = |instant: Instant| {
        let local = in_peru(instant);
        let today = day(year, local);
        if today == first_day {
            minute(year, local)
        } else {
            format!("{today}, {}", minute(year, local))
        }
    };
    let rows: Vec<_> = views
        .iter()
        .map(|(name, view)| {
            let rises = view.seen.start > view.eclipse.start;
            let sets = view.seen.end < view.eclipse.end;
            [
                (*name).to_owned(),
                format!("{}{}", hour(view.seen.start), mark(rises)),
                hour(view.best),
                format!("{}{}", hour(view.seen.end), mark(sets)),
                format!("{:.2}", view.magnitude),
                format!("{:.0}°", view.altitude.to_degrees().max(0.0)),
            ]
        })
        .collect();

    json!({
        "day": day_in_words(year, in_peru(first.seen.start)),
        "rows": rows,
    })
}

/// Marks an hour when the body rises or sets with the eclipse under way.
fn mark(cut: bool) -> &'static str {
    if cut { "*" } else { "" }
}

/// What is seen from the place closest to the axis of the Moon's shadow.
fn greatest(greatest: &Greatest) -> Vec<[String; 2]> {
    let mut rows = vec![
        ["Lugar del máximo".into(), angle::place(greatest.place)],
        [
            "El Sol en ese lugar".into(),
            format!(
                "Altura: {:.1}°, acimut: {:.1}°",
                greatest.sun_altitude.to_degrees().max(0.0),
                greatest.sun_azimuth.to_degrees()
            ),
        ],
        [
            "Magnitud en ese lugar".into(),
            format!("{:.3}", greatest.magnitude),
        ],
    ];
    if let Some(central) = greatest.central {
        rows.extend(
            central
                .path_width_km
                .map(|km| ["Ancho de la franja central".into(), format!("{km:.0} km")]),
        );
        rows.push([
            "Duración en ese lugar".into(),
            minutes_and_seconds(&central.inside),
        ]);
    }
    rows
}

fn coordinates(maximum: Instant) -> [[String; 2]; 2] {
    [
        ("Coordenadas del Sol", Body::Sun),
        ("Coordenadas de la Luna", Body::Moon),
    ]
    .map(|(label, body)| {
        let at = position(body, maximum);
        [
            label.to_owned(),
            format!(
                "α = {}, δ = {}",
                angle::hours(at.right_ascension, 1).with_hour_units(),
                angle::degrees(at.declination, 1).signed_with_degree_units()
            ),
        ]
    })
}

/// The four contacts in order, where the inner two need the shadow to fit.
fn contacts(year: &Year, letter: &str, contacts: Option<&Contacts>) -> String {
    let Some(contacts) = contacts else {
        return "No aplicable".to_owned();
    };
    let inner = contacts.inside.as_ref();

    [
        Some(contacts.touching.start),
        inner.map(|span| span.start),
        inner.map(|span| span.end),
        Some(contacts.touching.end),
    ]
    .into_iter()
    .zip(1..)
    .map(|(instant, number)| {
        let hour = instant.map_or("no aplicable".to_owned(), |at| second(year, at));
        format!("{letter}{number} = {hour}")
    })
    .collect::<Vec<_>>()
    .join(", ")
}

/// How long each stage lasts, as pairs of its contacts and its length.
fn durations(penumbra: &Contacts, umbra: Option<&Contacts>) -> Vec<[String; 2]> {
    let umbral = umbra.map(|contacts| ("U4 − U1", contacts.touching));
    let inner = umbra.and_then(|contacts| Some(("U3 − U2", contacts.inside?)));

    [Some(("P4 − P1", penumbra.touching)), umbral, inner]
        .into_iter()
        .flatten()
        .map(|(contacts, span)| [contacts.to_owned(), length(&span)])
        .collect()
}

fn minutes_and_seconds(span: &Span) -> String {
    let seconds = span.seconds().round() as u32;
    format!("{} min {:02} s", seconds / 60, seconds % 60)
}

fn length(span: &Span) -> String {
    let seconds = span.seconds().round() as u32;
    format!(
        "{} h {:02} min {:02} s",
        seconds / 3600,
        seconds / 60 % 60,
        seconds % 60
    )
}
