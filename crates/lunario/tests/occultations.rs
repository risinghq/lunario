//! Occultations against other people's predictions.

use lunario::occultations::{self, Occultation};
use lunario::{Clock, Instant, Place, Star, Year};

const UTC: Clock = Clock::Utc;

fn of_star(year: i32, star: Star) -> Vec<Occultation> {
    occultations::of(&Year::new(year, UTC).unwrap(), star)
}

fn place(latitude: f64, longitude: f64) -> Place {
    Place {
        latitude: latitude.to_radians(),
        longitude: longitude.to_radians(),
    }
}

fn at(year: i32, (month, day): (i32, i32), time: &str) -> Instant {
    let units = [3600.0, 60.0, 1.0];
    let seconds: f64 = time
        .split(':')
        .zip(units)
        .map(|(part, unit)| part.parse::<f64>().unwrap() * unit)
        .sum();

    UTC.midnight(year, month, day).unwrap().plus(seconds)
}

fn regulus_in_march() -> Occultation {
    of_star(2026, Star::Regulus)
        .into_iter()
        .find(|event| (event.maximum.0 - at(2026, (3, 29), "18:00").0).abs() < 43_200.0)
        .unwrap()
}

/// Regulus behind the Moon on 29 March 2026, from the British Astronomical
/// Association. Its table names the cities without their coordinates, and a
/// kilometre moves a contact by about a second.
#[test]
fn regulus_contacts_match_over_britain() {
    const TOLERANCE: f64 = 15.0;
    let regulus = regulus_in_march();

    for row in include_str!("data/regulus_2026_cities.csv").lines().skip(1) {
        let fields: Vec<_> = row.split(',').collect();
        let number = |column: usize| fields[column].parse::<f64>().unwrap();

        let view = regulus.seen_from(place(number(1), number(2)), UTC).unwrap();
        for (contact, column) in view.contacts().iter().zip([3, 6]) {
            let late = contact.instant.0 - at(2026, (3, 29), fields[column]).0;
            assert!(late.abs() < TOLERANCE, "{row}: column {column}, {late} s");

            let sun = contact.sun_altitude.to_degrees() - number(column + 1);
            let star = contact.altitude.to_degrees() - number(column + 2);
            assert!(sun.abs() < 1.0 && star.abs() < 1.0, "{row}: {sun} {star}");
        }
    }
}

/// The world's first and last contacts with Antares in 2025, from
/// in-the-sky.org.
#[test]
fn antares_spans_match() {
    const TOLERANCE: f64 = 300.0;
    let expected = [
        ((1, 24), "21:56", (1, 25), "02:21"),
        ((2, 21), "06:45", (2, 21), "11:01"),
        ((3, 20), "14:23", (3, 20), "18:35"),
        ((4, 16), "20:43", (4, 17), "01:01"),
        ((5, 14), "02:32", (5, 14), "06:57"),
        ((6, 10), "08:48", (6, 10), "13:13"),
        ((8, 4), "00:09", (8, 4), "04:12"),
        ((8, 31), "08:29", (8, 31), "12:19"),
        ((9, 27), "16:09", (9, 27), "20:01"),
        ((10, 24), "22:44", (10, 25), "02:53"),
    ];
    let events = of_star(2025, Star::Antares);

    for (first, start, last, end) in expected {
        let (start, end) = (at(2025, first, start), at(2025, last, end));
        let event = events
            .iter()
            .find(|event| start.0 < event.maximum.0 && event.maximum.0 < end.0)
            .unwrap_or_else(|| panic!("none on {first:?}"));
        let early = event.span.start.0 - start.0;
        let late = event.span.end.0 - end.0;

        assert!(
            early.abs() < TOLERANCE && late.abs() < TOLERANCE,
            "{first:?}: {early} s, {late} s"
        );
    }
}

/// Espenak's almanac has the Moon within 0.4° of the star on 13 of these days,
/// and does not list the 28 November pass.
#[test]
fn the_moon_hides_antares_at_every_pass_of_2027() {
    let days: Vec<_> = of_star(2027, Star::Antares)
        .iter()
        .map(|event| UTC.date_time(event.maximum))
        .map(|date| (date.month, date.day))
        .collect();

    let expected = [
        (1, 4),
        (1, 31),
        (2, 28),
        (3, 27),
        (4, 23),
        (5, 21),
        (6, 17),
        (7, 14),
        (8, 11),
        (9, 7),
        (10, 4),
        (11, 1),
        (11, 28),
        (12, 25),
    ];
    assert_eq!(days, expected);
    assert!(of_star(2027, Star::Regulus).is_empty());
}

#[test]
fn the_moon_never_reaches_pollux() {
    for year in [2000, 2013, 2026, 2060] {
        assert!(of_star(year, Star::Pollux).is_empty());
    }
}

/// The star had not risen over Lima while it was hidden from Britain.
#[test]
fn an_object_below_the_horizon_is_not_seen() {
    let view = regulus_in_march().seen_from(place(-12.05, -77.05), UTC);

    assert_eq!(view, None);
}
