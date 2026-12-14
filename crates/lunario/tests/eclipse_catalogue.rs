//! Every eclipse from 2001 to 2060 must match the Five Millennium Catalogs. Their
//! rows are in `tests/data`: Eclipse Predictions by Fred Espenak (NASA's GSFC).

use lunario::eclipses::{self, LunarKind, SolarKind};
use lunario::{Clock, Instant, Year};

const YEARS: std::ops::RangeInclusive<i32> = 2001..=2060;
/// Dynamical time, the scale of the catalogues.
const TD: Clock = Clock::DeltaT(0.0);
/// What the magnitudes gain here, because the catalogue raises the edge of the
/// Earth's shadow by 1 % of its radius and the crate by 87 km.
const HIGHER_AIR: f64 = (87.0 - 63.8) / (2.0 * 1738.1);
/// What they lose, because the catalogue's Earth is round. The Moon passes the
/// shadow's axis to the north or south, where the Earth is 16 to 21 km shorter.
const SHORTER_EARTH: f64 = 18.5 / (2.0 * 1738.1);

struct Row {
    greatest: Instant,
    kind: &'static str,
    numbers: Vec<f64>,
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
                numbers: fields[3..].iter().map(|n| n.parse().unwrap()).collect(),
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
        assert_near(row, "gamma", eclipse.gamma, row.numbers[0], 0.0005);
        assert_eq!(kind, row.kind, "{:?}", TD.date_time(row.greatest));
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
            row.numbers[1] + HIGHER_AIR - SHORTER_EARTH,
            0.002,
        );
        assert_near(
            row,
            "umbral magnitude",
            eclipse.umbral_magnitude,
            row.numbers[2] + HIGHER_AIR - SHORTER_EARTH,
            0.002,
        );
        assert_eq!(kind, row.kind, "{:?}", TD.date_time(row.greatest));
    }
}
