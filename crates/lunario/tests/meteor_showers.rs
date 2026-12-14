//! Peaks against the dates printed in the IMO's Meteor Shower Calendars, and
//! nights against the "Calendario Astronómico 2026".

use lunario::meteors::{self, Shower};
use lunario::{Clock, Instant, Place, Year};

const HOUR: f64 = 3600.0;
/// Peru is five hours behind UTC all year.
const PERU: f64 = -5.0 * HOUR;
const LIMA: (f64, f64) = (-12.04, -77.02);

fn year(number: i32) -> Year {
    Year::new(number, Clock::Utc).unwrap()
}

fn place((latitude, longitude): (f64, f64)) -> Place {
    Place {
        latitude: latitude.to_radians(),
        longitude: longitude.to_radians(),
    }
}

/// Seconds from 0h of a day of the year.
fn since(t: Instant, year: i32, (month, day): (i32, i32)) -> f64 {
    t.0 - Clock::Utc.midnight(year, month, day).unwrap().0
}

#[test]
fn peaks_fall_on_the_printed_days() {
    for (number, days) in [
        (
            2026,
            [
                (1, 3),
                (4, 22),
                (5, 6),
                (6, 7),
                (7, 31),
                (8, 13),
                (10, 21),
                (11, 17),
                (12, 14),
            ],
        ),
        (
            2027,
            [
                (1, 4),
                (4, 23),
                (5, 6),
                (6, 8),
                (7, 31),
                (8, 13),
                (10, 22),
                (11, 18),
                (12, 14),
            ],
        ),
    ] {
        let peaks = meteors::peaks(&year(number));
        assert_eq!(peaks.len(), days.len());

        for (peak, day) in peaks.iter().zip(days) {
            let hours = since(peak.instant, number, day) / HOUR;
            assert!((0.0..24.0).contains(&hours), "{peak:?} is not on {day:?}");
        }
    }
}

#[test]
fn peaks_fall_on_the_printed_hours() {
    for (number, shower, day, hours) in [
        (2026, Shower::AprilLyrids, (4, 22), 19.0 + 40.0 / 60.0),
        (2026, Shower::Leonids, (11, 17), 23.75),
        (2026, Shower::Geminids, (12, 14), 14.0),
        (2027, Shower::Quadrantids, (1, 4), 3.0 + 25.0 / 60.0),
        (2027, Shower::Leonids, (11, 18), 6.0),
    ] {
        let peaks = meteors::peaks(&year(number));
        let peak = peaks.iter().find(|peak| peak.shower == shower).unwrap();
        let actual = since(peak.instant, number, day) / HOUR;

        assert!(
            (actual - hours).abs() < 0.25,
            "{shower:?} {number}: {actual} h"
        );
    }
}

#[test]
fn nights_over_lima_start_at_the_printed_hour() {
    let starts = [3.5, 22.5, 1.5, 4.5, 20.0, 1.0, 22.5, 0.5, 20.5];

    for (peak, expected) in meteors::peaks(&year(2026)).iter().zip(starts) {
        let night = peak.night(place(LIMA), Clock::Utc).unwrap();
        let local = (since(night.start, 2026, (1, 1)) + PERU) / HOUR % 24.0;
        let end = (since(night.end, 2026, (1, 1)) + PERU) / HOUR % 24.0;

        assert!(
            (local - expected).abs() < 0.3,
            "{:?} starts at {local} h",
            peak.shower
        );
        assert!(
            (5.0..6.5).contains(&end),
            "{:?} ends at {end} h",
            peak.shower
        );
    }
}

#[test]
fn a_radiant_that_never_rises_has_no_night() {
    let peaks = meteors::peaks(&year(2026));
    let quadrantids = peaks[0];

    assert_eq!(quadrantids.night(place((-60.0, 0.0)), Clock::Utc), None);
}
