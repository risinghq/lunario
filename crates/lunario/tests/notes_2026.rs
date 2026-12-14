//! The calendar must reproduce the "Calendario Astronómico 2026", whose tables
//! are in `tests/data`. Its hours follow UT with Terrestrial Time 73.8 s ahead,
//! rounded to the minute.

use lunario::{AU_KM, Clock, Instant, Year, moon, sun};

const CLOCK: Clock = Clock::DeltaT(73.8);
const MINUTE: f64 = 60.0;

fn year() -> Year {
    Year::new(2026, CLOCK).unwrap()
}

/// Read `MM-DD HH:MM`.
fn noted(text: &str) -> Instant {
    let number = |range| str::parse::<i32>(&text[range]).unwrap();
    let midnight = CLOCK.midnight(2026, number(0..2), number(3..5)).unwrap();

    midnight.plus(f64::from(number(6..8) * 3600 + number(9..11) * 60))
}

/// Read `D:M:S` or `H:M:S` in degrees or hours.
fn sexagesimal(text: &str) -> f64 {
    let size = text
        .trim_start_matches(['+', '-'])
        .split(':')
        .fold(0.0, |total, part| {
            total * 60.0 + part.parse::<f64>().unwrap()
        })
        / 3600.0;

    if text.starts_with('-') { -size } else { size }
}

fn rows(table: &str) -> impl Iterator<Item = Vec<&str>> {
    table.lines().skip(1).map(|line| line.split(',').collect())
}

fn assert_near(what: &str, actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{what}: {actual} is not within {tolerance} of {expected}"
    );
}

#[test]
fn the_daily_sun_matches() {
    let days = sun::days(&year());
    let table = include_str!("data/sun.csv");
    assert_eq!(days.len(), rows(table).count());

    for (day, row) in days.iter().zip(rows(table)) {
        let [date, right_ascension, declination, distance] = row[..] else {
            panic!("{row:?} does not have four fields");
        };
        let hours = day.position.right_ascension.to_degrees() / 15.0;
        assert_eq!(day.instant, noted(&format!("{date} 00:00")));
        assert_near(
            date,
            hours * 3600.0,
            sexagesimal(right_ascension) * 3600.0,
            0.002,
        );
        assert_near(
            date,
            day.position.declination.to_degrees() * 3600.0,
            sexagesimal(declination) * 3600.0,
            0.02,
        );
        // The surviving copy garbles the distances of March 8 and November 5.
        if !distance.is_empty() {
            assert_near(
                date,
                day.distance_km / AU_KM,
                distance.parse().unwrap(),
                3e-9,
            );
        }
    }
}

#[test]
fn seasons_and_apsides_of_the_earth_match() {
    let seasons = sun::seasons(&year());
    let perihelion = sun::perihelion(&year());
    let aphelion = sun::aphelion(&year());

    for (name, instant, expected) in [
        ("March equinox", seasons.march_equinox, "03-20 14:46"),
        ("June solstice", seasons.june_solstice, "06-21 08:24"),
        (
            "September equinox",
            seasons.september_equinox,
            "09-23 00:05",
        ),
        (
            "December solstice",
            seasons.december_solstice,
            "12-21 20:50",
        ),
        ("perihelion", perihelion.instant, "01-03 17:15"),
        ("aphelion", aphelion.instant, "07-06 17:30"),
    ] {
        assert_near(name, instant.0, noted(expected).0, MINUTE);
    }
    assert_near(
        "perihelion",
        perihelion.distance_km / AU_KM,
        0.983302057,
        1e-9,
    );
    assert_near("aphelion", aphelion.distance_km / AU_KM, 1.016643978, 1e-9);
}

#[test]
fn moon_phases_match() {
    let phases = moon::phases(&year());
    let table = include_str!("data/phases.csv");
    assert_eq!(phases.len(), rows(table).count());

    for (event, row) in phases.iter().zip(rows(table)) {
        let name = match event.phase {
            moon::Phase::New => "new",
            moon::Phase::FirstQuarter => "first quarter",
            moon::Phase::Full => "full",
            moon::Phase::LastQuarter => "last quarter",
        };
        assert_eq!(name, row[1], "on {}", row[0]);
        assert_moon(&row, event.instant, event.distance_km, PHASE_TOLERANCE);
    }
}

#[test]
fn moon_apsides_match() {
    let apsides = moon::apsides(&year());
    let table = include_str!("data/apsides.csv");
    assert_eq!(apsides.len(), rows(table).count());

    for (event, row) in apsides.iter().zip(rows(table)) {
        let name = match event.kind {
            moon::ApsisKind::Perigee => "perigee",
            moon::ApsisKind::Apogee => "apogee",
        };
        assert_eq!(name, row[1], "on {}", row[0]);
        assert_moon(&row, event.instant, event.distance_km, APSIS_TOLERANCE);
    }
}

struct MoonTolerance {
    seconds: f64,
    distance_km: f64,
}

/// The notes give the distance at the rounded minute, and the Moon recedes by
/// up to 0.06 km/s.
const PHASE_TOLERANCE: MoonTolerance = MoonTolerance {
    seconds: MINUTE,
    distance_km: 3.0,
};

/// Two minutes away from its extreme, the distance has changed by a metre.
const APSIS_TOLERANCE: MoonTolerance = MoonTolerance {
    seconds: 2.0 * MINUTE,
    distance_km: 0.002,
};

fn assert_moon(row: &[&str], instant: Instant, distance_km: f64, tolerance: MoonTolerance) {
    let diameter = moon::angular_diameter(distance_km).to_degrees() * 60.0;

    assert_near(row[0], instant.0, noted(row[0]).0, tolerance.seconds);
    assert_near(
        row[0],
        distance_km,
        row[2].parse().unwrap(),
        tolerance.distance_km,
    );
    assert_near(row[0], diameter, row[3].parse().unwrap(), 0.001);
}

#[test]
fn supermoons_and_micromoons_match() {
    use moon::ApsisKind::{Apogee, Perigee};
    let found = moon::notable_full_moons(&year());

    let expected = [
        ("01-03 10:03", Perigee, 0.956),
        ("05-01 17:23", Apogee, 0.913),
        ("05-31 08:45", Apogee, 0.995),
        ("06-29 23:56", Apogee, 0.979),
        ("11-24 14:53", Perigee, 0.969),
        ("12-24 01:28", Perigee, 0.998),
    ];
    assert_eq!(found.len(), expected.len());
    for (moon, (date, near, fraction)) in found.iter().zip(expected) {
        assert_eq!(moon.near, near, "on {date}");
        assert_near(date, moon.full_moon.instant.0, noted(date).0, MINUTE);
        assert_near(date, moon.fraction, fraction, 0.001);
    }
}

/// The notes give the Sun's distance from the vertical at the rounded minute.
/// The library gives it at the transit itself, so the test adds the Sun's
/// motion in between.
#[test]
fn zenith_and_nadir_passages_match() {
    let cities = include_str!("data/zenith.csv");
    let mut checked = 0;

    for row in rows(cities) {
        let [
            city,
            latitude,
            longitude,
            side,
            first,
            first_offset,
            second,
            second_offset,
        ] = row[..]
        else {
            panic!("{row:?} does not have eight fields");
        };
        let place = sun::Place {
            latitude: sexagesimal(latitude).to_radians(),
            longitude: sexagesimal(longitude).to_radians(),
        };
        let passages = match side {
            "zenith" => sun::zenith_passages(&year(), place),
            "nadir" => sun::nadir_passages(&year(), place),
            _ => panic!("{side} is neither zenith nor nadir"),
        };
        assert_eq!(passages.len(), 2, "{city} {side}");

        for (passage, (date, offset)) in passages
            .iter()
            .zip([(first, first_offset), (second, second_offset)])
        {
            // The notes list Lima's nadir on April 21, but the Sun passes
            // closer on April 22.
            if date.is_empty() {
                continue;
            }
            let what = format!("{city} {side} {date}");
            let minute = noted(date).plus(5.0 * 3600.0);
            let late = (passage.instant.0 - minute.0) * 15.0 * place.latitude.cos();
            let at_minute = (passage.offset.to_degrees() * 3600.0).hypot(late);
            assert_near(&what, passage.instant.0, minute.0, MINUTE / 2.0 + 1.0);
            assert_near(&what, at_minute, sexagesimal(offset) * 3600.0, 2.0);
            checked += 1;
        }
    }
    assert_eq!(checked, 19);
}
