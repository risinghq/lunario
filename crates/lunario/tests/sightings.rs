//! When and where in the sky a place finds an event.

use lunario::calendar::{self, Event, Phenomenon};
use lunario::{Body, Clock, Place, Year, english, spanish};

const LIMA: (f64, f64) = (-12.05, -77.05);

fn place((latitude, longitude): (f64, f64)) -> Place {
    Place {
        latitude: latitude.to_radians(),
        longitude: longitude.to_radians(),
    }
}

fn year(number: i32) -> Year {
    Year::new(number, Clock::Utc).unwrap()
}

/// The first event of the year with this title.
fn event(number: i32, title: &str) -> Event {
    let year = year(number);

    calendar::events(&year)
        .into_iter()
        .find(|event| english::title(event, &year) == title)
        .unwrap_or_else(|| panic!("no {title} in {number}"))
}

#[test]
fn a_planet_at_opposition_is_highest_at_midnight() {
    let opposition = event(2026, "Jupiter at opposition");
    let sighting = opposition.seen_from(place(LIMA), Clock::Utc).unwrap();
    let best = Clock::Utc.date_time(sighting.best);

    // Lima's mean midnight is at 5:08 UTC. Jupiter's declination was 22° north.
    let hour = f64::from(best.hour) + f64::from(best.minute) / 60.0;
    assert!((hour - 5.14).abs() < 0.4, "{best:?}");
    assert!((sighting.altitude.to_degrees() - 56.0).abs() < 1.5);
    assert!(sighting.azimuth.sin().abs() < 0.15 && sighting.azimuth.cos() > 0.0);
}

#[test]
fn venus_east_of_the_sun_is_seen_in_the_evening() {
    let elongation = event(2026, "Greatest eastern elongation of Venus");
    let sighting = elongation.seen_from(place(LIMA), Clock::Utc).unwrap();
    let start = Clock::Utc.date_time(sighting.span.start);

    // The Sun sets in Lima a little after 18:00, 23:00 UTC, in August.
    assert_eq!(start.hour, 23);
    assert_eq!(sighting.best, sighting.span.start);
    assert!(sighting.azimuth.sin() < 0.0);
}

#[test]
fn an_eclipse_is_seen_only_along_its_shadow() {
    let eclipse = event(2026, "Total solar eclipse");
    let reykjavik = eclipse.seen_from(place((64.15, -21.94)), Clock::Utc);
    let best = Clock::Utc.date_time(reykjavik.unwrap().best);

    assert_eq!((best.month, best.day, best.hour), (8, 12, 17));
    assert_eq!(eclipse.seen_from(place(LIMA), Clock::Utc), None);
}

#[test]
fn a_moon_that_never_sets_is_seen_for_a_day() {
    let full_moon = calendar::events(&year(2026))
        .into_iter()
        .rfind(|event| {
            matches!(
                event.phenomenon,
                Phenomenon::MoonPhase(_) | Phenomenon::NotableFullMoon(_)
            ) && english::title(event, &year(2026)).starts_with("Full Moon")
        })
        .unwrap();
    let sighting = full_moon
        .seen_from(place((80.0, 20.0)), Clock::Utc)
        .unwrap();

    assert!((sighting.span.seconds() - 86_400.0).abs() < 1.0);
}

#[test]
fn nothing_shows_beside_the_sun() {
    for title in [
        "New Moon",
        "March equinox",
        "Earth at perihelion",
        "Conjunction of Jupiter with the Sun",
    ] {
        let event = event(2026, title);
        assert_eq!(event.seen_from(place(LIMA), Clock::Utc), None, "{title}");
    }
}

#[test]
fn the_ephemeris_covers_the_nights_around_its_ends() {
    for number in [2000, 2060] {
        for event in calendar::events(&year(number)) {
            event.seen_from(place(LIMA), Clock::Utc);
        }
    }
}

#[test]
fn both_languages_name_the_same_event() {
    let year = year(2026);
    let conjunction = calendar::events(&year)
        .into_iter()
        .find(|event| {
            matches!(event.phenomenon, Phenomenon::Conjunction { first, second, .. }
                if first == Body::Moon.into() && second == Body::Mars.into())
        })
        .unwrap();

    assert_eq!(
        english::title(&conjunction, &year),
        "Conjunction of Mars and the Moon"
    );
    assert_eq!(
        spanish::title(&conjunction, &year),
        "Conjunción de Marte con la Luna"
    );
}
