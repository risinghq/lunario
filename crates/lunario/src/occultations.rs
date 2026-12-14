//! When the Moon hides a planet or a star, and what a place sees of it.

use crate::observer::{EARTH_RADIUS_KM, Observer, POINT_RISE_ALTITUDE, Place, RISE_ALTITUDE};
use crate::position::{Body, Object};
use crate::search::minima;
use crate::shadow::{HALF_WINDOW, MOON_RADIUS, ShadowAxis};
use crate::time::{Clock, DAY, Instant, Span, Year};
use crate::vector::{angle_between, length, unit};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Occultation {
    /// What the Moon hides.
    pub object: Object,
    /// When the line from the object through the Moon passes closest to the
    /// Earth's centre.
    pub maximum: Instant,
    /// While some place on the Earth has the object's centre behind the Moon.
    pub span: Span,
}

/// An occultation as one place sees it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    pub disappearance: Contact,
    pub reappearance: Contact,
}

/// The Moon's limb crossing the object's centre. Altitudes are in radians.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Contact {
    pub instant: Instant,
    /// The object's height above the horizon.
    pub altitude: f64,
    pub sun_altitude: f64,
}

/// Occultations of a planet or a star whose maximum falls in the year.
pub fn of(year: &Year, object: impl Into<Object>) -> Vec<Occultation> {
    let object = object.into();

    minima(
        |t| length(ShadowAxis::cast_by(object, t).closest),
        year.start(),
        year.end(),
        2.0 * DAY,
    )
    .into_iter()
    .filter(|&t| ShadowAxis::cast_by(object, t).moon_distance > 0.0)
    .filter_map(|maximum| {
        let span = Span::around(maximum, |t| {
            let axis = ShadowAxis::cast_by(object, t);
            axis.past_earth() - shadow_radius(&axis)
        })?;

        Some(Occultation {
            object,
            maximum,
            span,
        })
    })
    .collect()
}

/// Radius near the Earth of the shadow in the light of the object's centre.
fn shadow_radius(axis: &ShadowAxis) -> f64 {
    MOON_RADIUS * EARTH_RADIUS_KM * (1.0 + axis.moon_distance / axis.source_to_moon_km)
}

impl Occultation {
    /// How the Moon hides the object from a place. `None` when it passes beside
    /// the object, or when the object is down at both contacts.
    pub fn seen_from(&self, place: Place, clock: Clock) -> Option<View> {
        let past_limb = |t| {
            let observer = Observer::new(place, clock, t);
            let moon = observer.sight(Body::Moon);
            let object = observer.sight(self.object);

            angle_between(unit(moon), unit(object))
                - (MOON_RADIUS * EARTH_RADIUS_KM / length(moon)).asin()
        };
        let deepest = minima(
            past_limb,
            self.maximum.plus(-HALF_WINDOW),
            self.maximum.plus(HALF_WINDOW),
            HALF_WINDOW / 8.0,
        )
        .into_iter()
        .min_by(|&a, &b| past_limb(a).total_cmp(&past_limb(b)))?;
        let hidden = Span::around(deepest, past_limb)?;

        let contact = |instant| {
            let observer = Observer::new(place, clock, instant);

            Contact {
                instant,
                altitude: observer.altitude(observer.sight(self.object)),
                sun_altitude: observer.altitude(observer.sight(Body::Sun)),
            }
        };
        let view = View {
            disappearance: contact(hidden.start),
            reappearance: contact(hidden.end),
        };

        view.contacts().iter().any(Contact::is_up).then_some(view)
    }
}

impl View {
    pub fn contacts(&self) -> [Contact; 2] {
        [self.disappearance, self.reappearance]
    }

    /// Whether either contact is visible.
    pub fn is_visible(&self) -> bool {
        self.contacts().iter().any(Contact::is_visible)
    }
}

impl Contact {
    /// Whether the object is above the horizon.
    pub fn is_up(&self) -> bool {
        self.altitude > POINT_RISE_ALTITUDE.to_radians()
    }

    /// Whether the Sun is above the horizon.
    pub fn is_by_day(&self) -> bool {
        self.sun_altitude > RISE_ALTITUDE.to_radians()
    }

    /// Whether the object is up and the Sun is down.
    pub fn is_visible(&self) -> bool {
        self.is_up() && !self.is_by_day()
    }
}
