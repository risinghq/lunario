//! Eclipses of the Sun and the Moon: their kind, their maximum, the contacts of
//! the shadow, and whether a place sees them.

use crate::observer::{EARTH_FLATTENING, EARTH_RADIUS_KM, Observer, Place};
use crate::position::{Body, apparent_vector, position};
use crate::search::{angle_zeros, crossing, minima};
use crate::time::{Clock, DAY, HOUR, Instant, Year};
use crate::vector::{Vector, add, angle_between, dot, length, scale, subtract, unit};

const SUN_RADIUS_KM: f64 = 696_000.0;
/// The Moon's radius over the Earth's, as the IAU sets it for the penumbra. It
/// averages the peaks and valleys of the limb.
const MOON_RADIUS: f64 = 0.272_507_6;
/// The smaller radius that only the valleys let light past, for the umbra.
const MOON_UMBRAL_RADIUS: f64 = 0.272_281;
/// Height of the air that darkens the edge of the Earth's shadow, from the
/// crater timings of Herald and Sinnott (2014).
const DARK_AIR_KM: f64 = 87.0;
/// No shadow touches its target this long before or after the maximum.
const HALF_WINDOW: f64 = 4.0 * HOUR;
const VISIBILITY_STEP: f64 = 120.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SolarKind {
    Partial,
    Annular,
    Total,
    /// Total along part of its path and annular along the rest.
    Hybrid,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LunarKind {
    Penumbral,
    Partial,
    Total,
}

/// The time between two contacts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Span {
    pub start: Instant,
    pub end: Instant,
}

/// When one shadow touches its target.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Contacts {
    /// From the first outer contact to the last.
    pub touching: Span,
    /// While the smaller of the two discs lies wholly in the larger.
    pub inside: Option<Span>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SolarEclipse {
    pub kind: SolarKind,
    /// When the axis of the Moon's shadow passes closest to the Earth's centre.
    pub maximum: Instant,
    /// When the Sun and the Moon have the same right ascension.
    pub conjunction: Instant,
    /// That least distance in equatorial radii of the Earth, positive when the
    /// axis passes north of the centre.
    pub gamma: f64,
    pub penumbra: Contacts,
    pub umbra: Option<Contacts>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LunarEclipse {
    pub kind: LunarKind,
    /// When the Moon passes closest to the axis of the Earth's shadow.
    pub maximum: Instant,
    /// Part of the Moon's diameter inside the penumbra at the maximum.
    pub penumbral_magnitude: f64,
    /// The same for the umbra, negative when the Moon stays outside it.
    pub umbral_magnitude: f64,
    /// Radii of the shadow at the Moon along the Earth's equator, seen from the
    /// Earth's centre, in radians.
    pub penumbra_radius: f64,
    pub umbra_radius: f64,
    pub penumbra: Contacts,
    pub umbra: Option<Contacts>,
}

/// Solar eclipses whose maximum falls in the year.
pub fn solar(year: &Year) -> Vec<SolarEclipse> {
    let axis_distance = |t| length(ShadowAxis::at(t).closest);

    minima(axis_distance, year.start(), year.end(), 2.0 * DAY)
        .into_iter()
        .filter_map(solar_at)
        .collect()
}

/// Lunar eclipses whose maximum falls in the year.
pub fn lunar(year: &Year) -> Vec<LunarEclipse> {
    minima(
        |t| EarthShadow::at(t).moon_offset,
        year.start(),
        year.end(),
        2.0 * DAY,
    )
    .into_iter()
    .filter_map(lunar_at)
    .collect()
}

impl SolarEclipse {
    /// Whether any part of it is seen from a place with the Sun up.
    pub fn visible_from(&self, place: Place, clock: Clock) -> bool {
        self.penumbra.touching.samples().any(|t| {
            let observer = Observer::new(place, clock, t);
            let sun = observer.sight(Body::Sun);
            let moon = observer.sight(Body::Moon);
            let touching = (SUN_RADIUS_KM / length(sun)).asin()
                + (MOON_RADIUS * EARTH_RADIUS_KM / length(moon)).asin();

            observer.sees(sun) && angle_between(unit(sun), unit(moon)) < touching
        })
    }
}

impl LunarEclipse {
    /// Whether the Moon is up at a place while it is in the umbra, or in the
    /// penumbra when the eclipse is only penumbral.
    pub fn visible_from(&self, place: Place, clock: Clock) -> bool {
        let shadow = self.umbra.unwrap_or(self.penumbra);

        shadow.touching.samples().any(|t| {
            let observer = Observer::new(place, clock, t);
            observer.sees(observer.sight(Body::Moon))
        })
    }
}

impl Contacts {
    /// `gap(t, 1)` is the distance left between the two edges from outside, and
    /// `gap(t, -1)` from inside.
    fn around(maximum: Instant, gap: impl Fn(Instant, f64) -> f64) -> Option<Self> {
        Some(Self {
            touching: Span::around(maximum, |t| gap(t, 1.0))?,
            inside: Span::around(maximum, |t| gap(t, -1.0)),
        })
    }
}

impl Span {
    pub fn seconds(&self) -> f64 {
        self.end.0 - self.start.0
    }

    /// The instants around `maximum` while `gap` is negative.
    fn around(maximum: Instant, gap: impl Fn(Instant) -> f64) -> Option<Self> {
        if gap(maximum) >= 0.0 {
            return None;
        }

        Some(Self {
            start: crossing(&gap, maximum.plus(-HALF_WINDOW), maximum),
            end: crossing(&gap, maximum, maximum.plus(HALF_WINDOW)),
        })
    }

    fn samples(self) -> impl Iterator<Item = Instant> {
        let count = (self.seconds() / VISIBILITY_STEP).ceil() as u32;

        (0..=count).map(move |i| {
            self.start
                .plus(self.seconds() * f64::from(i) / f64::from(count.max(1)))
        })
    }
}

/// The line from the Sun's centre through the Moon's.
struct ShadowAxis {
    sun_to_moon_km: f64,
    /// Along the axis from the Moon to its point closest to the Earth's centre.
    moon_distance: f64,
    /// From the Earth's centre to that point.
    closest: Vector,
}

impl ShadowAxis {
    fn at(t: Instant) -> Self {
        let moon = apparent_vector(Body::Moon, t);
        let path = subtract(moon, apparent_vector(Body::Sun, t));
        let direction = unit(path);
        let moon_distance = -dot(moon, direction);

        Self {
            sun_to_moon_km: length(path),
            moon_distance,
            closest: add(moon, scale(direction, moon_distance)),
        }
    }

    fn penumbra_radius(&self) -> f64 {
        let moon = MOON_RADIUS * EARTH_RADIUS_KM;

        moon + self.moon_distance * (SUN_RADIUS_KM + moon) / self.sun_to_moon_km
    }

    /// Radius of the umbra this far from the Moon. It is negative past the tip,
    /// where the eclipse is annular.
    fn umbra_radius(&self, moon_distance: f64) -> f64 {
        let moon = MOON_UMBRAL_RADIUS * EARTH_RADIUS_KM;

        moon - moon_distance * (SUN_RADIUS_KM - moon) / self.sun_to_moon_km
    }

    /// Whether the umbra reaches the ground, at the point of the Earth nearest
    /// to the Moon along the axis.
    fn is_total(&self) -> bool {
        let outline = earth_outline(self.closest);
        let off_centre = length(self.closest).min(outline);
        let rise = (outline.powi(2) - off_centre.powi(2)).sqrt();

        self.umbra_radius(self.moon_distance - rise) > 0.0
    }
}

/// How far the Earth's outline, seen along a shadow's axis, extends from its
/// centre towards a point beside that axis. The flattening shortens it near the
/// poles.
fn earth_outline(offset: Vector) -> f64 {
    let northward = unit(offset)[2];
    let squared_eccentricity = EARTH_FLATTENING * (2.0 - EARTH_FLATTENING);

    EARTH_RADIUS_KM * (1.0 - squared_eccentricity * northward * northward).sqrt()
}

fn solar_at(maximum: Instant) -> Option<SolarEclipse> {
    let axis = ShadowAxis::at(maximum);
    // A full moon also lies near the line, on the far side of the Earth.
    if axis.moon_distance < 0.0 {
        return None;
    }

    let contacts = |radius: fn(&ShadowAxis) -> f64| {
        let gap = |t: Instant, side: f64| {
            let axis = ShadowAxis::at(t);
            length(axis.closest) - earth_outline(axis.closest) - side * radius(&axis)
        };

        Contacts::around(maximum, gap)
    };
    let penumbra = contacts(ShadowAxis::penumbra_radius)?;
    let umbra = contacts(|axis| axis.umbra_radius(axis.moon_distance).abs());

    Some(SolarEclipse {
        kind: umbra.map_or(SolarKind::Partial, |umbra| {
            umbral_kind(maximum, umbra.touching)
        }),
        maximum,
        conjunction: conjunction_near(maximum),
        gamma: (length(axis.closest) / EARTH_RADIUS_KM).copysign(axis.closest[2]),
        penumbra,
        umbra,
    })
}

/// The umbra reaches the ground more easily in the middle of its path than at
/// the ends, which lie farther from the Moon.
fn umbral_kind(maximum: Instant, path: Span) -> SolarKind {
    let total = |t| ShadowAxis::at(t).is_total();

    match (total(maximum), total(path.start) && total(path.end)) {
        (false, _) => SolarKind::Annular,
        (true, true) => SolarKind::Total,
        (true, false) => SolarKind::Hybrid,
    }
}

fn conjunction_near(maximum: Instant) -> Instant {
    angle_zeros(
        |t| position(Body::Moon, t).right_ascension - position(Body::Sun, t).right_ascension,
        maximum.plus(-DAY),
        maximum.plus(DAY),
        DAY,
    )[0]
}

/// The Earth's shadow at the Moon's distance, in angles from the Earth's centre.
struct EarthShadow {
    /// From the shadow's axis to the Moon's centre.
    moon_offset: f64,
    moon_radius: f64,
    /// Radii along the Earth's equator, where the shadow is widest.
    penumbra_radius: f64,
    umbra_radius: f64,
    /// How much shorter the radii are towards the Moon.
    flattening: f64,
}

impl EarthShadow {
    fn at(t: Instant) -> Self {
        let sun = apparent_vector(Body::Sun, t);
        let moon = apparent_vector(Body::Moon, t);
        let angular_size = |radius_km: f64, body| (radius_km / length(body)).asin();

        let axis = scale(unit(sun), -1.0);
        let outline = earth_outline(subtract(moon, scale(axis, dot(moon, axis))));

        let sun_radius = angular_size(SUN_RADIUS_KM, sun);
        let reach =
            |earth_km| angular_size(earth_km + DARK_AIR_KM, moon) + angular_size(earth_km, sun);
        let widest = reach(EARTH_RADIUS_KM);

        Self {
            moon_offset: angle_between(unit(moon), axis),
            moon_radius: angular_size(MOON_RADIUS * EARTH_RADIUS_KM, moon),
            penumbra_radius: widest + sun_radius,
            umbra_radius: widest - sun_radius,
            flattening: widest - reach(outline),
        }
    }

    /// From the edge of a shadow of this radius to the Moon's centre, positive
    /// outside it.
    fn moon_past_edge(&self, shadow_radius: f64) -> f64 {
        self.moon_offset - (shadow_radius - self.flattening)
    }

    fn magnitude(&self, shadow_radius: f64) -> f64 {
        (self.moon_radius - self.moon_past_edge(shadow_radius)) / (2.0 * self.moon_radius)
    }
}

fn lunar_at(maximum: Instant) -> Option<LunarEclipse> {
    let contacts = |radius: fn(&EarthShadow) -> f64| {
        let gap = |t: Instant, side: f64| {
            let shadow = EarthShadow::at(t);
            shadow.moon_past_edge(radius(&shadow)) - side * shadow.moon_radius
        };

        Contacts::around(maximum, gap)
    };

    let shadow = EarthShadow::at(maximum);
    let penumbra = contacts(|shadow| shadow.penumbra_radius)?;
    let umbra = contacts(|shadow| shadow.umbra_radius);

    Some(LunarEclipse {
        kind: match umbra {
            None => LunarKind::Penumbral,
            Some(Contacts { inside: None, .. }) => LunarKind::Partial,
            Some(_) => LunarKind::Total,
        },
        maximum,
        penumbral_magnitude: shadow.magnitude(shadow.penumbra_radius),
        umbral_magnitude: shadow.magnitude(shadow.umbra_radius),
        penumbra_radius: shadow.penumbra_radius,
        umbra_radius: shadow.umbra_radius,
        penumbra,
        umbra,
    })
}
