//! The calendar must reproduce the "Calendario Astronómico 2026", whose tables
//! are in `tests/data`. Its hours follow UT with Terrestrial Time 73.8 s ahead,
//! rounded to the minute.

use lunario::eclipses::{self, LunarKind, SolarKind};
use lunario::{AU_KM, Body, Clock, Instant, Object, Place, Span, Star, Year};
use lunario::{calendar, moon, planets, spanish, sun};

const CLOCK: Clock = Clock::DeltaT(73.8);
const MINUTE: f64 = 60.0;
/// The notes leave out Uranus and Neptune.
const NOTED_PLANETS: [Body; 5] = [
    Body::Mercury,
    Body::Venus,
    Body::Mars,
    Body::Jupiter,
    Body::Saturn,
];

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
/// Read `HH:MM:SS` on a day written `MM-DD`.
fn on_day(day: &str, time: &str) -> Instant {
    noted(&format!("{day} 00:00")).plus(sexagesimal(time) * 3600.0)
}

fn assert_span(day: &str, span: Span, [start, end]: [&str; 2]) {
    for (actual, time) in [(span.start, start), (span.end, end)] {
        let what = format!("{day} contact {time}");
        assert_near(&what, actual.0, on_day(day, time).0, 4.0);
    }
}

#[test]
fn the_solar_eclipses_match() {
    let [february, august] = eclipses::solar(&year())[..] else {
        panic!("2026 has two solar eclipses");
    };
    // The notes print the umbral contacts of August in Terrestrial Time,
    // 73.8 s later than these.
    let expected = [
        (
            february,
            SolarKind::Annular,
            "02-17",
            ["11:19", "12:11:53"],
            ["09:56:24", "14:27:39"],
            [["11:42:48", "12:41:29"], ["11:55:17", "12:29:07"]],
        ),
        (
            august,
            SolarKind::Total,
            "08-12",
            ["17:04", "17:45:53"],
            ["15:34:11", "19:57:57"],
            [["16:58:04", "18:34:04"], ["17:02:05", "18:30:08"]],
        ),
    ];

    for (eclipse, kind, day, [conjunction, maximum], penumbra, [touching, inside]) in expected {
        let conjunction = noted(&format!("{day} {conjunction}"));
        let umbra = eclipse.umbra.unwrap();

        assert_eq!(eclipse.kind, kind);
        assert_near(day, eclipse.conjunction.0, conjunction.0, MINUTE);
        assert_near(day, eclipse.maximum.0, on_day(day, maximum).0, 3.0);
        assert_span(day, eclipse.penumbra.touching, penumbra);
        assert_eq!(eclipse.penumbra.inside, None);
        assert_span(day, umbra.touching, touching);
        assert_span(day, umbra.inside.unwrap(), inside);
    }
}

#[test]
fn the_greatest_eclipse_is_seen_from_the_printed_place() {
    // The place, then the Sun's altitude and azimuth, in degrees. Then the width
    // of the path in km and the duration in seconds.
    let expected = [
        ["-64:43.1", "+86:44.4", "12.3", "268.3", "616.2", "139.6"],
        ["+65:13.4", "-25:13.7", "25.8", "248.4", "294", "138.2"],
    ];

    for (eclipse, row) in eclipses::solar(&year()).iter().zip(expected) {
        let greatest = eclipse.greatest(CLOCK);
        let central = greatest.central.unwrap();
        let printed = |column: usize| row[column].parse().unwrap();
        // `sexagesimal` expects seconds.
        let place = |column: usize| sexagesimal(&format!("{}:0", row[column]));

        for (what, actual, expected, tolerance) in [
            (
                "latitude",
                greatest.place.latitude.to_degrees(),
                place(0),
                0.005,
            ),
            (
                "longitude",
                greatest.place.longitude.to_degrees(),
                place(1),
                0.015,
            ),
            (
                "altitude",
                greatest.sun_altitude.to_degrees(),
                printed(2),
                0.1,
            ),
            (
                "azimuth",
                greatest.sun_azimuth.to_degrees(),
                printed(3),
                0.1,
            ),
            (
                "path width",
                central.path_width_km.unwrap(),
                printed(4),
                3.5,
            ),
            ("duration", central.inside.seconds(), printed(5), 0.2),
        ] {
            assert_near(what, actual, expected, tolerance);
        }
    }
}

#[test]
fn the_lunar_eclipses_match() {
    let [march, august] = eclipses::lunar(&year())[..] else {
        panic!("2026 has two lunar eclipses");
    };
    // The notes print 11:30:40 for the maximum of March, which is not halfway
    // between their own contacts.
    let expected = [
        (
            march,
            LunarKind::Total,
            "03-03",
            "11:33:38",
            [1.2396, 0.7018],
            ["08:43:58", "14:23:19"],
            ["09:49:37", "13:17:26"],
            Some(["11:03:54", "12:02:53"]),
        ),
        (
            august,
            LunarKind::Partial,
            "08-28",
            "04:12:52",
            [1.2152, 0.6874],
            ["01:23:29", "07:02:00"],
            ["02:33:21", "05:52:09"],
            None,
        ),
    ];

    for (eclipse, kind, day, maximum, radii, penumbra, touching, inside) in expected {
        let umbra = eclipse.umbra.unwrap();

        assert_eq!(eclipse.kind, kind);
        assert_near(day, eclipse.maximum.0, on_day(day, maximum).0, 3.0);
        assert_near(day, eclipse.penumbra_radius.to_degrees(), radii[0], 0.0005);
        assert_near(day, eclipse.umbra_radius.to_degrees(), radii[1], 0.0005);
        assert_span(day, eclipse.penumbra.touching, penumbra);
        assert_span(day, umbra.touching, touching);
        assert_eq!(umbra.inside.is_some(), inside.is_some());
        if let (Some(span), Some(inside)) = (umbra.inside, inside) {
            assert_span(day, span, inside);
        }
    }
}

#[test]
fn peru_sees_only_the_lunar_eclipses() {
    let lima = Place {
        latitude: sexagesimal("-12:02:00").to_radians(),
        longitude: sexagesimal("-77:01:00").to_radians(),
    };
    let solar = eclipses::solar(&year());
    let lunar = eclipses::lunar(&year());

    assert!(
        solar
            .iter()
            .all(|eclipse| eclipse.seen_from(lima, CLOCK).is_none())
    );
    assert!(
        lunar
            .iter()
            .all(|eclipse| eclipse.seen_from(lima, CLOCK).is_some())
    );
}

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
        let place = Place {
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

/// Rows the notes got wrong or left out, from an independent calculation with
/// Skyfield. `tests/data` leaves the wrong ones out.
const CORRECTED_CONJUNCTIONS: &str = "\
ut,first,second,right_ascension,offset_degrees
01-23 12:40,Moon,Saturn,,-4.35
02-20 00:03,Moon,Saturn,,-4.64
03-08 22:11,Saturn,Venus,0:13:13.2,1.00
04-15 19:11,Moon,Mercury,,-5.20
08-13 10:58,Moon,Regulus,10:09:46.6,0.56
12-27 17:30,Moon,Jupiter,,1.52
12-27 23:23,Moon,Regulus,,1.39
12-28 17:44,Moon,Mars,,5.33
";
/// The same for the approaches. Interpolating the separation between whole hours
/// reproduces the notes, and puts the Moon up to 0.07° too far from a planet it
/// nearly covers. The notes leave out the last two.
const CORRECTED_APPROACHES: &str = "\
ut,first,second,separation_degrees
02-18 23:10,Moon,Mercury,0.12
02-18 23:10,Mercury,Moon,0.12
06-17 20:30,Moon,Venus,0.27
06-17 20:30,Venus,Moon,0.27
10-06 10:24,Moon,Jupiter,0.16
10-06 10:24,Jupiter,Moon,0.16
11-02 22:46,Moon,Jupiter,0.48
11-02 22:46,Jupiter,Moon,0.48
12-27 16:26,Moon,Jupiter,1.38
12-27 16:26,Jupiter,Moon,1.38
12-28 13:29,Moon,Mars,4.74
12-28 13:29,Mars,Moon,4.74
";

/// The notes give angles to a hundredth of a degree, some of them cut short
/// instead of rounded.
const ANGLE_TOLERANCE: f64 = 0.01;

fn named(name: &str) -> Object {
    match name {
        "Sun" => Body::Sun.into(),
        "Moon" => Body::Moon.into(),
        "Mercury" => Body::Mercury.into(),
        "Venus" => Body::Venus.into(),
        "Mars" => Body::Mars.into(),
        "Jupiter" => Body::Jupiter.into(),
        "Saturn" => Body::Saturn.into(),
        "Aldebaran" => Star::Aldebaran.into(),
        "Pollux" => Star::Pollux.into(),
        "Regulus" => Star::Regulus.into(),
        "Spica" => Star::Spica.into(),
        "Antares" => Star::Antares.into(),
        _ => panic!("{name} is not in the notes"),
    }
}

/// The rows of both tables that pair `first` with `second`, in order of time.
fn pair_rows(tables: [&str; 2], first: Object, second: Object) -> Vec<Vec<&str>> {
    let mut found: Vec<_> = tables
        .into_iter()
        .flat_map(rows)
        .filter(|row| named(row[1]) == first && named(row[2]) == second)
        .collect();
    found.sort();
    found
}

fn assert_hours(what: &str, right_ascension: f64, expected: &str) {
    let seconds = right_ascension.to_degrees() / 15.0 * 3600.0;
    assert_near(what, seconds, sexagesimal(expected) * 3600.0, 0.1);
}

#[test]
fn conjunctions_match() {
    let tables = [
        include_str!("data/conjunctions.csv"),
        CORRECTED_CONJUNCTIONS,
    ];
    let planets = NOTED_PLANETS.map(Object::from);
    let everything = [&planets[..], &Star::ALL.map(Object::from)].concat();
    let mut checked = 0;

    for first in [&[Body::Sun.into(), Body::Moon.into()], &planets[..]].concat() {
        let others = if first == Body::Sun.into() {
            &planets[..]
        } else {
            &everything
        };
        for &second in others.iter().filter(|&&second| second != first) {
            let found = planets::conjunctions(&year(), first, second);
            let expected = pair_rows(tables, first, second);
            // The notes have no table of Saturn and the stars, which do not meet.
            assert_eq!(found.len(), expected.len(), "{first:?} and {second:?}");

            for (event, row) in found.iter().zip(expected) {
                let what = format!("{first:?} and {second:?} on {}", row[0]);
                let offset = row[4].parse().unwrap();
                assert_near(&what, event.instant.0, noted(row[0]).0, MINUTE);
                assert_near(&what, event.offset.to_degrees(), offset, ANGLE_TOLERANCE);
                if !row[3].is_empty() {
                    assert_hours(&what, event.right_ascension, row[3]);
                }
                checked += 1;
            }
        }
    }
    assert_eq!(checked, tables.into_iter().flat_map(rows).count());
}

#[test]
fn closest_approaches_match() {
    let tables = [include_str!("data/approaches.csv"), CORRECTED_APPROACHES];
    let bodies = [&[Body::Moon], &NOTED_PLANETS[..]].concat();
    let mut checked = 0;

    for &first in &bodies {
        for &second in bodies.iter().filter(|&&second| second != first) {
            let found = planets::closest_approaches(&year(), first, second);
            let expected = pair_rows(tables, first.into(), second.into());
            assert_eq!(found.len(), expected.len(), "{first:?} and {second:?}");

            for (event, row) in found.iter().zip(expected) {
                let what = format!("{first:?} and {second:?} on {}", row[0]);
                let apart = event.separation.to_degrees();
                assert_near(&what, event.instant.0, noted(row[0]).0, 2.0 * MINUTE);
                assert_near(&what, apart, row[3].parse().unwrap(), ANGLE_TOLERANCE);
                checked += 1;
            }
        }
    }
    assert_eq!(checked, tables.into_iter().flat_map(rows).count());
}

#[test]
fn solar_conjunctions_have_the_side_of_the_notes() {
    use planets::Side::{Inferior, Superior};
    let sides = |planet| -> Vec<_> {
        planets::solar_conjunctions(&year(), planet)
            .into_iter()
            .map(|event| event.side)
            .collect()
    };

    assert_eq!(
        sides(Body::Mercury),
        [Superior, Inferior, Superior, Inferior, Superior, Inferior]
    );
    assert_eq!(sides(Body::Venus), [Superior, Inferior]);
    for outer in [Body::Mars, Body::Jupiter, Body::Saturn] {
        assert_eq!(sides(outer), [Superior], "{outer:?}");
    }
}

#[test]
fn oppositions_match() {
    let found = NOTED_PLANETS.map(|planet| planets::oppositions(&year(), planet));
    assert_eq!(found.each_ref().map(Vec::len), [0, 0, 0, 1, 1]);

    for (event, date, right_ascension) in [
        (found[3][0], "01-10 09:31", "7:27:09.6"),
        (found[4][0], "10-05 14:26", "0:45:29.9"),
    ] {
        assert_near(date, event.instant.0, noted(date).0, MINUTE);
        assert_hours(date, event.right_ascension, right_ascension);
    }
}

/// Rows of the chronological table that the notes get wrong or leave out.
const CORRECTED_CALENDAR: &str = "\
date,time,phenomenon
01-23,12:40,Conjunción de Saturno con la Luna
02-18,23:10,Máximo acercamiento entre Mercurio y la Luna
02-20,00:03,Conjunción de Saturno con la Luna
04-15,19:11,Conjunción de Mercurio con la Luna
05-31,08:45,La Luna en fase llena y menor de las microlunas del 2026
06-14,23:19,La Luna en su perigeo
06-29,23:56,La Luna en fase llena y microluna
08-13,10:58,Conjunción de la Luna con Regulus
10-03,13:25,La Luna en cuarto menguante
10-06,10:24,Máximo acercamiento entre Júpiter y la Luna
11-02,22:46,Máximo acercamiento entre Júpiter y la Luna
12-27,16:26,Máximo acercamiento entre Júpiter y la Luna
12-27,17:30,Conjunción de Júpiter con la Luna
12-27,23:23,Conjunción de la Luna con Regulus
12-28,13:29,Máximo acercamiento entre Marte y la Luna
12-28,17:44,Conjunción de Marte con la Luna
";

/// The table gives the showers a day and no hour.
#[test]
fn the_chronological_calendar_matches() {
    let year = year();
    let events = calendar::events(&year);
    let tables = [include_str!("data/calendar.csv"), CORRECTED_CALENDAR];
    let mut expected: Vec<_> = tables.into_iter().flat_map(rows).collect();

    for event in &events {
        let phenomenon = spanish::describe(event, &year);
        if ["Urano", "Neptuno", "Ocultación"]
            .iter()
            .any(|it| phenomenon.contains(it))
        {
            continue;
        }
        let matches = |row: &Vec<&str>| {
            let (time, tolerance) = match row[1] {
                "" => ("12:00", 12.0 * 60.0 * MINUTE),
                time => (time, 2.5 * MINUTE),
            };
            let at = noted(&format!("{} {time}", row[0]));
            row[2] == phenomenon && (event.instant.0 - at.0).abs() <= tolerance
        };
        let found = expected.iter().position(matches);
        let at = CLOCK.date_time(event.instant);
        expected.remove(found.unwrap_or_else(|| panic!("{phenomenon} on {at:?}")));
    }
    assert!(expected.is_empty(), "not found: {expected:?}");
    assert!(events.is_sorted_by_key(|event| event.instant.0));
}

#[test]
fn greatest_elongations_match() {
    use planets::Direction::{East, West};
    let mercury = [
        ("02-19 17:41", East, 18.12),
        ("04-03 22:33", West, 27.82),
        ("06-15 20:00", East, 24.52),
        ("08-02 08:08", West, 19.47),
        ("10-12 10:03", East, 25.16),
        ("11-20 23:32", West, 19.62),
    ];
    let venus = [("08-15 06:31", East, 45.89)];

    for (planet, expected) in [(Body::Mercury, &mercury[..]), (Body::Venus, &venus)] {
        let found = planets::greatest_elongations(&year(), planet);
        assert_eq!(found.len(), expected.len(), "{planet:?}");

        for (event, &(date, direction, separation)) in found.iter().zip(expected) {
            let apart = event.separation.to_degrees();
            assert_eq!(event.direction, direction, "{planet:?} on {date}");
            assert_near(date, event.instant.0, noted(date).0, 2.0 * MINUTE);
            assert_near(date, apart, separation, ANGLE_TOLERANCE);
        }
    }
}
