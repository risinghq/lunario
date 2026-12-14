//! What holds for any year the calendar covers, and at the edges of that range.

use lunario::meteors::Shower;
use lunario::{
    Body, Clock, Instant, Place, Year, YearOutOfRange, meteors, moon, planets, position, sun,
};

#[test]
fn every_covered_year_has_a_full_calendar() {
    for number in Year::FIRST..=Year::LAST {
        let year = Year::new(number, Clock::Utc).unwrap();
        let inside = |t: Instant| year.start() <= t && t < year.end();
        let leap = number % 4 == 0;
        assert_eq!(
            sun::days(&year).len(),
            if leap { 366 } else { 365 },
            "{number}"
        );

        let seasons = sun::seasons(&year);
        let order = [
            sun::perihelion(&year).instant,
            seasons.march_equinox,
            seasons.june_solstice,
            sun::aphelion(&year).instant,
            seasons.september_equinox,
            seasons.december_solstice,
        ];
        assert!(
            order.is_sorted() && order.into_iter().all(inside),
            "{number}"
        );

        let phases = moon::phases(&year);
        assert!(
            (49..=50).contains(&phases.len()),
            "{number}: {}",
            phases.len()
        );
        assert!(
            phases.is_sorted_by(|a, b| a.instant < b.instant),
            "{number}"
        );
        assert!(phases.iter().all(|event| inside(event.instant)), "{number}");

        let apsides = moon::apsides(&year);
        assert!(
            (26..=27).contains(&apsides.len()),
            "{number}: {}",
            apsides.len()
        );
        assert!(
            apsides.windows(2).all(|pair| pair[0].kind != pair[1].kind),
            "{number}"
        );

        let showers = meteors::peaks(&year);
        assert_eq!(showers.len(), Shower::ALL.len(), "{number}");
        assert!(
            showers.is_sorted_by(|a, b| a.instant < b.instant),
            "{number}"
        );
    }
}

#[test]
fn inner_planets_alternate_sides_of_the_sun() {
    let years = || (Year::FIRST..=Year::LAST).map(|n| Year::new(n, Clock::Utc).unwrap());

    for planet in [Body::Mercury, Body::Venus] {
        let directions: Vec<_> = years()
            .flat_map(|year| planets::greatest_elongations(&year, planet))
            .map(|event| event.direction)
            .collect();
        let sides: Vec<_> = years()
            .flat_map(|year| planets::solar_conjunctions(&year, planet))
            .map(|event| event.side)
            .collect();

        assert!(directions.len() > 70 && sides.len() > 70, "{planet:?}");
        assert!(directions.windows(2).all(|pair| pair[0] != pair[1]));
        assert!(sides.windows(2).all(|pair| pair[0] != pair[1]));
    }
}

#[test]
fn jupiter_and_saturn_met_in_december_2020() {
    let year = Year::new(2020, Clock::Utc).unwrap();
    let approaches = planets::closest_approaches(&year, Body::Jupiter, Body::Saturn);
    let great = approaches.last().unwrap();
    let published = Clock::Utc.midnight(2020, 12, 21).unwrap().plus(66_060.0);

    assert!((great.instant.0 - published.0).abs() < 120.0);
    assert!((great.separation.to_degrees() * 60.0 - 6.1).abs() < 0.05);
}

/// The National Astronomical Observatory of Japan gives these to the minute, in
/// ecliptic longitude.
#[test]
fn uranus_and_neptune_face_the_sun_when_the_almanac_says() {
    for (planet, (month, day), (hour, minute), apart) in [
        (Body::Neptune, (3, 24), (23, 13), 0.0),
        (Body::Uranus, (5, 27), (6, 12), 0.0),
        (Body::Neptune, (9, 28), (14, 19), 180.0),
        (Body::Uranus, (11, 30), (9, 22), 180.0),
    ] {
        let midnight = Clock::Utc.midnight(2027, month, day).unwrap();
        let at = midnight.plus(f64::from(hour * 3600 + minute * 60));
        let longitude = |body| position(body, at).longitude.to_degrees();
        let found = (longitude(planet) - longitude(Body::Sun)).rem_euclid(360.0);
        let error = (found - apart + 180.0).rem_euclid(360.0) - 180.0;

        // The Sun gains a degree a day on them, so this is about a minute.
        assert!(error.abs() < 1.0 / 1440.0, "{planet:?}: {error}");
    }
}

#[test]
fn two_approaches_five_days_apart_are_both_found() {
    let year = Year::new(2001, Clock::Utc).unwrap();
    let approaches = planets::closest_approaches(&year, Body::Mercury, Body::Venus);

    assert_eq!(approaches.len(), 3);
    assert!(approaches[2].instant.0 - approaches[1].instant.0 < 6.0 * 86_400.0);
}

#[test]
fn years_the_ephemeris_does_not_cover_are_refused() {
    for number in [1999, 2061] {
        assert_eq!(Year::new(number, Clock::Utc), Err(YearOutOfRange(number)));
    }
}

#[test]
fn utc_days_hold_their_leap_seconds() {
    let midnight = |year, month, day| Clock::Utc.midnight(year, month, day).unwrap();

    for (day, next, seconds) in [
        ((2005, 12, 31), (2006, 1, 1), 86_401.0),
        ((2015, 6, 30), (2015, 7, 1), 86_401.0),
        ((2016, 12, 31), (2017, 1, 1), 86_401.0),
        ((2026, 12, 31), (2027, 1, 1), 86_400.0),
    ] {
        let (start, end) = (
            midnight(day.0, day.1, day.2),
            midnight(next.0, next.1, next.2),
        );
        assert!((end.0 - start.0 - seconds).abs() < 1e-6, "{day:?}");

        let read = Clock::Utc.date_time(end);
        assert_eq!((read.year, read.month, read.day), next);
        assert_eq!((read.hour, read.minute), (0, 0));
    }
}

#[test]
fn the_sun_passes_overhead_only_between_the_tropics() {
    let year = Year::new(2026, Clock::Utc).unwrap();
    let passages = |latitude: f64| {
        let place = Place {
            latitude: latitude.to_radians(),
            longitude: 0.0,
        };
        (
            sun::zenith_passages(&year, place).len(),
            sun::nadir_passages(&year, place).len(),
        )
    };

    assert_eq!(passages(23.0), (2, 2));
    assert_eq!(passages(0.0), (2, 2));
    assert_eq!(passages(-24.0), (0, 0));
}
