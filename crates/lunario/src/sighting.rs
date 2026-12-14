//! When a place can watch an event, and where in its sky.

use crate::calendar::{Event, Phenomenon};
use crate::moon::Phase;
use crate::observer::{Observer, Place};
use crate::position::{Body, Object};
use crate::search::positive_parts;
use crate::time::{Clock, DAY, Instant, Span};

/// Lower than this, haze and buildings hide most things. In degrees.
const CLEAR_ALTITUDE: f64 = 5.0;
/// The Sun's altitude at the end of civil twilight, in degrees.
const DUSK_ALTITUDE: f64 = -6.0;
/// Shorter than any window worth going out for.
const STEP: f64 = 900.0;

/// What a place sees of an event.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sighting {
    /// For an eclipse, the part with the eclipsed body above the horizon. For an
    /// occultation, from the disappearance to the reappearance. For the rest, the
    /// hours of the closest night with everything the event is about well up.
    pub span: Span,
    /// The deepest moment of an eclipse, the first visible contact of an
    /// occultation, or when the objects stand highest.
    pub best: Instant,
    /// Height above the horizon at that moment, of the lowest object. In radians,
    /// as the azimuth.
    pub altitude: f64,
    /// Angle of that object along the horizon, from north to east.
    pub azimuth: f64,
}

impl Event {
    /// How a place sees the event. `None` when it cannot, as for a new moon, an
    /// equinox, or a planet beside the Sun.
    pub fn seen_from(&self, place: Place, clock: Clock) -> Option<Sighting> {
        let objects = match self.phenomenon {
            Phenomenon::SolarEclipse(eclipse) => {
                let view = eclipse.seen_from(place, clock)?;
                return Some(sighting(Body::Sun, view.seen, view.best, place, clock));
            }
            Phenomenon::LunarEclipse(eclipse) => {
                let view = eclipse.seen_from(place, clock)?;
                return Some(sighting(Body::Moon, view.seen, view.best, place, clock));
            }
            Phenomenon::Occultation(occultation) => {
                let view = occultation.seen_from(place, clock)?;
                let first = view.contacts().into_iter().find(|it| it.is_visible())?;
                let span = Span {
                    start: view.disappearance.instant,
                    end: view.reappearance.instant,
                };
                return Some(sighting(
                    occultation.object,
                    span,
                    first.instant,
                    place,
                    clock,
                ));
            }
            Phenomenon::MeteorShower(peak) => {
                let span = peak.night(place, clock)?;
                let radiant = peak.shower.radiant();
                let height = |t| Observer::new(place, clock, t).altitude(radiant);
                let best = highest(height, span);

                return Some(Sighting {
                    span,
                    best,
                    altitude: height(best),
                    azimuth: Observer::new(place, clock, best).azimuth(radiant),
                });
            }
            Phenomenon::MoonPhase(phase) if phase.phase == Phase::New => return None,
            Phenomenon::MoonPhase(_)
            | Phenomenon::NotableFullMoon(_)
            | Phenomenon::MoonApsis(_) => vec![Body::Moon.into()],
            Phenomenon::Conjunction { first, second, .. } => vec![first, second],
            Phenomenon::ClosestApproach { first, second, .. } => vec![first.into(), second.into()],
            Phenomenon::Opposition { planet, .. }
            | Phenomenon::GreatestElongation { planet, .. } => vec![planet.into()],
            Phenomenon::SolarConjunction { .. }
            | Phenomenon::Season(_)
            | Phenomenon::Perihelion(_)
            | Phenomenon::Aphelion(_) => return None,
        };

        in_the_dark(&objects, self.instant, place, clock)
    }
}

fn sighting(
    object: impl Into<Object>,
    span: Span,
    best: Instant,
    place: Place,
    clock: Clock,
) -> Sighting {
    let observer = Observer::new(place, clock, best);
    let sight = observer.sight(object);

    Sighting {
        span,
        best,
        altitude: observer.altitude(sight),
        azimuth: observer.azimuth(sight),
    }
}

fn in_the_dark(objects: &[Object], near: Instant, place: Place, clock: Clock) -> Option<Sighting> {
    let lowest = |t| {
        let observer = Observer::new(place, clock, t);

        objects
            .iter()
            .map(|&object| (object, observer.altitude(observer.sight(object))))
            .min_by(|(_, a), (_, b)| a.total_cmp(b))
            .expect("the event is about some object")
    };
    let height = |t| lowest(t).1;
    let span = closest_night(
        |t| {
            let observer = Observer::new(place, clock, t);
            let sun = observer.altitude(observer.sight(Body::Sun));

            (height(t) - CLEAR_ALTITUDE.to_radians()).min(DUSK_ALTITUDE.to_radians() - sun)
        },
        near,
        STEP,
    )?;
    let best = highest(height, span);

    Some(sighting(lowest(best).0, span, best, place, clock))
}

/// The stretch with a positive `height` that has its middle closest to an
/// instant. Near the poles, where one can last for weeks, the day around it.
pub(crate) fn closest_night(
    height: impl Fn(Instant) -> f64,
    near: Instant,
    step: f64,
) -> Option<Span> {
    let days = Span {
        start: near.plus(-DAY),
        end: near.plus(DAY),
    };
    let night = positive_parts(height, days, step)
        .into_iter()
        .min_by(|a, b| {
            let distance = |span: &Span| (span.middle().0 - near.0).abs();
            distance(a).total_cmp(&distance(b))
        })?;

    Some(if night.seconds() > DAY {
        Span {
            start: Instant(night.start.0.max(near.0 - DAY / 2.0)),
            end: Instant(night.end.0.min(near.0 + DAY / 2.0)),
        }
    } else {
        night
    })
}

fn highest(height: impl Fn(Instant) -> f64, span: Span) -> Instant {
    span.instants(STEP)
        .max_by(|&a, &b| height(a).total_cmp(&height(b)))
        .expect("a span has two ends")
}
