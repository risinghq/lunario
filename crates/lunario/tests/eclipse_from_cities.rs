//! The total solar eclipse of 29 March 2006 as cities saw it, against NASA's
//! tables. `tests/data/eclipse_2006_cities.csv` holds their rows: Eclipse
//! Predictions by Fred Espenak (NASA's GSFC).

use lunario::eclipses::{self, SolarEclipse};
use lunario::{Clock, Instant, Place, Year};

/// Universal time, with the TD − UT of the tables.
const UT: Clock = Clock::DeltaT(64.9);
/// In seconds.
const TOLERANCE: f64 = 1.5;

fn eclipse() -> SolarEclipse {
    eclipses::solar(&Year::new(2006, UT).unwrap())
        .into_iter()
        .next()
        .unwrap()
}

fn place(latitude: f64, longitude: f64) -> Place {
    Place {
        latitude: latitude.to_radians(),
        longitude: longitude.to_radians(),
    }
}

fn instant(time: &str) -> Instant {
    let seconds = time
        .split(':')
        .map(|part| part.parse::<f64>().unwrap())
        .fold(0.0, |total, part| total * 60.0 + part);

    UT.midnight(2006, 3, 29).unwrap().plus(seconds)
}

#[test]
fn contacts_and_magnitudes_match() {
    let eclipse = eclipse();

    for row in include_str!("data/eclipse_2006_cities.csv").lines().skip(1) {
        let fields: Vec<_> = row.split(',').collect();
        let number = |column: usize| fields[column].parse::<f64>().unwrap();
        let assert_at = |actual: Instant, column: usize| {
            let late = actual.0 - instant(fields[column]).0;
            assert!(late.abs() < TOLERANCE, "{row}: column {column}, {late} s");
        };

        let view = eclipse.seen_from(place(number(1), number(2)), UT).unwrap();
        assert_eq!(view.seen, view.eclipse, "{row}");
        assert_at(view.eclipse.start, 3);
        assert_at(view.eclipse.end, 6);
        assert_at(view.best, 7);
        assert!((view.magnitude - number(8)).abs() < 0.001, "{row}");

        assert_eq!(view.inside.is_some(), !fields[4].is_empty(), "{row}");
        if let Some(inside) = view.inside {
            assert_at(inside.start, 4);
            assert_at(inside.end, 5);
        }
    }
}

/// The Sun rose over Salvador with the eclipse already past its deepest. NASA
/// gives sunrise to the minute, and about two minutes later than the crate.
#[test]
fn sunrise_cuts_the_eclipse() {
    let view = eclipse()
        .seen_from(place(-12.983333, -38.516667), UT)
        .unwrap();

    assert!((view.seen.start.0 - instant("08:41:00").0).abs() < 180.0);
    assert_eq!(view.best, view.seen.start);
    assert!((view.altitude.to_degrees() + 0.833).abs() < 0.001);
    assert_eq!(view.seen.end, view.eclipse.end);
    assert!((view.seen.end.0 - instant("09:26:50.9").0).abs() < TOLERANCE);
}

#[test]
fn a_place_at_night_sees_nothing() {
    let lima = place(-12.05, -77.05);

    assert_eq!(eclipse().seen_from(lima, UT), None);
}
