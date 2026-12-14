//! Every eclipse from 2001 to 2060 must match the Five Millennium Catalogs. Their
//! rows are in `tests/data`: Eclipse Predictions by Fred Espenak (NASA's GSFC).

use lunario::eclipses::{self, LunarKind, SolarKind};
use lunario::{Clock, Instant, Place, Year};

const YEARS: std::ops::RangeInclusive<i32> = 2001..=2060;
/// Dynamical time, the scale of the catalogues.
const TD: Clock = Clock::DeltaT(0.0);
/// What the magnitudes gain here, because the catalogue raises the edge of the
/// Earth's shadow by 1 % of its radius and the crate by 87 km.
const HIGHER_AIR: f64 = (87.0 - 63.8) / (2.0 * 1738.1);
/// What they lose, because the catalogue's Earth is round. The Moon passes the
/// shadow's axis to the north or south, where the Earth is 16 to 21 km shorter.
const SHORTER_EARTH: f64 = 18.5 / (2.0 * 1738.1);
/// The catalogues round angles to a whole degree.
const WHOLE: f64 = 0.51;

struct Row {
    greatest: Instant,
    kind: &'static str,
    /// The columns after the kind. The catalogue leaves some of them empty.
    numbers: Vec<Option<f64>>,
}

impl Row {
    fn number(&self, column: usize) -> f64 {
        self.numbers[column].unwrap()
    }

    /// The clock that turns the Earth as the catalogue does.
    fn clock(&self) -> Clock {
        Clock::DeltaT(self.number(self.numbers.len() - 1))
    }
}

fn rows(table: &'static str) -> Vec<Row> {
    table
        .lines()
        .skip(1)
        .map(|line| {
            let fields: Vec<_> = line.split(',').collect();
            Row {
                greatest: instant(fields[0], fields[1]),
                kind: fields[2],
                numbers: fields[3..].iter().map(|n| n.parse().ok()).collect(),
            }
        })
        .collect()
}

fn instant(date: &str, time: &str) -> Instant {
    let numbers = |text: &str, separator| -> Vec<i32> {
        text.split(separator).map(|n| n.parse().unwrap()).collect()
    };
    let (date, time) = (numbers(date, '-'), numbers(time, ':'));
    let seconds = time[0] * 3600 + time[1] * 60 + time[2];

    TD.midnight(date[0], date[1], date[2])
        .unwrap()
        .plus(f64::from(seconds))
}

fn assert_near(row: &Row, what: &str, actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{:?} {what}: {actual} is not within {tolerance} of {expected}",
        TD.date_time(row.greatest)
    );
}

/// For a value that the catalogue gives only for some eclipses.
fn assert_both(row: &Row, what: &str, actual: Option<f64>, expected: Option<f64>, tolerance: f64) {
    match (actual, expected) {
        (Some(actual), Some(expected)) => assert_near(row, what, actual, expected, tolerance),
        _ => assert_eq!(actual, expected, "{:?} {what}", TD.date_time(row.greatest)),
    }
}

fn assert_place(row: &Row, actual: Place, latitude: f64, longitude: f64) {
    // A degree of longitude shortens towards the poles.
    let shortened = actual.latitude.cos();
    let east = (actual.longitude.to_degrees() - longitude + 180.0).rem_euclid(360.0) - 180.0;

    assert_near(
        row,
        "latitude",
        actual.latitude.to_degrees(),
        latitude,
        WHOLE,
    );
    assert_near(row, "longitude", east * shortened, 0.0, WHOLE);
}

#[test]
fn solar_eclipses_match() {
    let eclipses: Vec<_> = YEARS
        .flat_map(|year| eclipses::solar(&Year::new(year, TD).unwrap()))
        .collect();
    let rows = rows(include_str!("data/solar_eclipses.csv"));
    assert_eq!(eclipses.len(), rows.len());

    for (eclipse, row) in eclipses.iter().zip(&rows) {
        let kind = match eclipse.kind {
            SolarKind::Partial => "P",
            SolarKind::Annular => "A",
            SolarKind::Total => "T",
            SolarKind::Hybrid => "H",
        };
        assert_near(row, "greatest", eclipse.maximum.0, row.greatest.0, 5.0);
        assert_near(row, "gamma", eclipse.gamma, row.number(0), 0.0005);
        assert_eq!(kind, row.kind, "{:?}", TD.date_time(row.greatest));

        let greatest = eclipse.greatest(row.clock());
        let altitude = greatest.sun_altitude.to_degrees();
        assert_near(row, "magnitude", greatest.magnitude, row.number(1), 0.0006);
        assert_place(row, greatest.place, row.number(2), row.number(3));
        assert_near(row, "altitude", altitude, row.number(4), WHOLE);

        let path_width_km = greatest.central.and_then(|central| central.path_width_km);
        let duration = greatest.central.map(|central| central.inside.seconds());
        assert_both(row, "path width", path_width_km, row.numbers[5], 3.0);
        assert_both(row, "duration", duration, row.numbers[6], 0.7);
    }
}

#[test]
fn lunar_eclipses_match() {
    let eclipses: Vec<_> = YEARS
        .flat_map(|year| eclipses::lunar(&Year::new(year, TD).unwrap()))
        .collect();
    let rows = rows(include_str!("data/lunar_eclipses.csv"));
    assert_eq!(eclipses.len(), rows.len());

    for (eclipse, row) in eclipses.iter().zip(&rows) {
        let kind = match eclipse.kind {
            LunarKind::Penumbral => "N",
            LunarKind::Partial => "P",
            LunarKind::Total => "T",
        };
        assert_near(row, "greatest", eclipse.maximum.0, row.greatest.0, 5.0);
        assert_near(
            row,
            "penumbral magnitude",
            eclipse.penumbral_magnitude,
            row.number(1) + HIGHER_AIR - SHORTER_EARTH,
            0.002,
        );
        assert_near(
            row,
            "umbral magnitude",
            eclipse.umbral_magnitude,
            row.number(2) + HIGHER_AIR - SHORTER_EARTH,
            0.002,
        );
        assert_eq!(kind, row.kind, "{:?}", TD.date_time(row.greatest));
        assert_place(
            row,
            eclipse.zenith(row.clock()),
            row.number(3),
            row.number(4),
        );
    }
}
