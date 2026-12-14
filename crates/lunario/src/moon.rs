//! The Moon through the year: phases, perigees, apogees and the full moons that
//! fall near them.

use std::f64::consts::{FRAC_PI_2, PI};

use crate::position::{Body, distance_km, position};
use crate::search::{angle_zeros, maxima, minima};
use crate::time::{DAY, Instant, Year};

/// The Moon's mean radius.
pub const RADIUS_KM: f64 = 1_737.4;
/// Espenak's limit for a supermoon or micromoon.
const NOTABLE_FRACTION: f64 = 0.9;
/// Longer than the time between two perigees, so a window this far around a
/// full moon holds one on each side.
const APSIS_MARGIN: f64 = 30.0 * DAY;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    New,
    FirstQuarter,
    Full,
    LastQuarter,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PhaseEvent {
    pub phase: Phase,
    pub instant: Instant,
    pub distance_km: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ApsisKind {
    Perigee,
    Apogee,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Apsis {
    pub kind: ApsisKind,
    pub instant: Instant,
    pub distance_km: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NotableFullMoon {
    pub full_moon: PhaseEvent,
    /// `Perigee` for a supermoon, `Apogee` for a micromoon.
    pub near: ApsisKind,
    /// How far the Moon is along the way from the opposite apsis to the near
    /// one, from 0.9 to about 1.
    pub fraction: f64,
    /// Whether it is the nearest supermoon of the year, or the farthest
    /// micromoon.
    pub extreme: bool,
}

/// Angle the Moon's disc spans from the centre of the Earth, in radians.
pub fn angular_diameter(distance_km: f64) -> f64 {
    2.0 * (RADIUS_KM / distance_km).asin()
}

/// The four principal phases in time order. Each falls where the apparent
/// ecliptic longitude of the Moon is 0°, 90°, 180° or 270° past the Sun's.
pub fn phases(year: &Year) -> Vec<PhaseEvent> {
    let mut events: Vec<PhaseEvent> = [
        (Phase::New, 0.0),
        (Phase::FirstQuarter, FRAC_PI_2),
        (Phase::Full, PI),
        (Phase::LastQuarter, 3.0 * FRAC_PI_2),
    ]
    .into_iter()
    .flat_map(|(phase, elongation)| {
        angle_zeros(
            |t| longitude_past_sun(t) - elongation,
            year.start(),
            year.end(),
            5.0 * DAY,
        )
        .into_iter()
        .map(move |instant| PhaseEvent {
            phase,
            instant,
            distance_km: moon_distance(instant),
        })
    })
    .collect();

    events.sort_by(|a, b| a.instant.0.total_cmp(&b.instant.0));
    events
}

/// Perigees and apogees in time order.
pub fn apsides(year: &Year) -> Vec<Apsis> {
    apsides_between(year.start(), year.end())
}

/// Supermoons and micromoons, by Espenak's definition: full moons at least 90 %
/// of the way from the nearest apogee to the nearest perigee, or the reverse.
pub fn notable_full_moons(year: &Year) -> Vec<NotableFullMoon> {
    let apsides = apsides_between(
        year.start().plus(-APSIS_MARGIN),
        year.end().plus(APSIS_MARGIN),
    );

    let mut notable: Vec<NotableFullMoon> = phases(year)
        .into_iter()
        .filter(|event| event.phase == Phase::Full)
        .filter_map(|full_moon| classify(full_moon, &apsides))
        .collect();

    let by_distance = |a: &&mut NotableFullMoon, b: &&mut NotableFullMoon| {
        a.full_moon.distance_km.total_cmp(&b.full_moon.distance_km)
    };
    let of_kind = |kind| move |moon: &&mut NotableFullMoon| moon.near == kind;
    if let Some(nearest) = notable
        .iter_mut()
        .filter(of_kind(ApsisKind::Perigee))
        .min_by(by_distance)
    {
        nearest.extreme = true;
    }
    if let Some(farthest) = notable
        .iter_mut()
        .filter(of_kind(ApsisKind::Apogee))
        .max_by(by_distance)
    {
        farthest.extreme = true;
    }
    notable
}

fn classify(full_moon: PhaseEvent, apsides: &[Apsis]) -> Option<NotableFullMoon> {
    let perigee = nearest(ApsisKind::Perigee, full_moon.instant, apsides)?.distance_km;
    let apogee = nearest(ApsisKind::Apogee, full_moon.instant, apsides)?.distance_km;
    let toward_perigee = (apogee - full_moon.distance_km) / (apogee - perigee);

    let (near, fraction) = if toward_perigee >= 0.5 {
        (ApsisKind::Perigee, toward_perigee)
    } else {
        (ApsisKind::Apogee, 1.0 - toward_perigee)
    };

    (fraction >= NOTABLE_FRACTION).then_some(NotableFullMoon {
        full_moon,
        near,
        fraction,
        extreme: false,
    })
}

fn nearest(kind: ApsisKind, t: Instant, apsides: &[Apsis]) -> Option<&Apsis> {
    let gap = |apsis: &Apsis| (apsis.instant.0 - t.0).abs();

    apsides
        .iter()
        .filter(|apsis| apsis.kind == kind)
        .min_by(|a, b| gap(a).total_cmp(&gap(b)))
}

fn apsides_between(start: Instant, end: Instant) -> Vec<Apsis> {
    let perigees = minima(moon_distance, start, end, 2.0 * DAY);
    let apogees = maxima(moon_distance, start, end, 2.0 * DAY);
    let of_kind = |kind| {
        move |instant| Apsis {
            kind,
            instant,
            distance_km: moon_distance(instant),
        }
    };

    let mut apsides: Vec<Apsis> = perigees
        .into_iter()
        .map(of_kind(ApsisKind::Perigee))
        .chain(apogees.into_iter().map(of_kind(ApsisKind::Apogee)))
        .collect();
    apsides.sort_by(|a, b| a.instant.0.total_cmp(&b.instant.0));
    apsides
}

fn longitude_past_sun(t: Instant) -> f64 {
    position(Body::Moon, t).longitude - position(Body::Sun, t).longitude
}

fn moon_distance(t: Instant) -> f64 {
    distance_km(Body::Moon, t)
}
