//! An eclipse as one place sees it.

use super::{EarthShadow, LunarEclipse, SolarEclipse, ground::Discs};
use crate::observer::{Observer, Place, RISE_ALTITUDE};
use crate::position::Body;
use crate::search::{angle_zeros, minima};
use crate::shadow::HALF_WINDOW;
use crate::time::{Clock, Instant, Span};

/// Shorter than the Sun or the Moon stays up or down during an eclipse, except
/// where it only grazes the horizon.
const HORIZON_STEP: f64 = 300.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    /// The eclipse at the place, with the eclipsed body above the horizon or not.
    pub eclipse: Span,
    /// The part of it with the body up.
    pub seen: Span,
    /// The instant of that part when the eclipse is deepest.
    pub best: Instant,
    /// At that instant, the part of the Sun's diameter that the Moon covers, or of
    /// the Moon's diameter in the shadow. In the total or annular stage of a solar
    /// eclipse, the Moon's apparent diameter over the Sun's.
    pub magnitude: f64,
    /// The body's height above the horizon at that instant, in radians.
    pub altitude: f64,
    /// The seen part of the total or annular stage.
    pub inside: Option<Span>,
}

impl SolarEclipse {
    /// How a place sees the eclipse, when it sees any of it.
    pub fn seen_from(&self, place: Place, clock: Clock) -> Option<View> {
        let discs = |t| Discs::seen_by(&Observer::new(place, clock, t));
        let covered = |t| discs(t).covered();
        let deepest = minima(
            |t| -covered(t),
            self.maximum.plus(-HALF_WINDOW),
            self.maximum.plus(HALF_WINDOW),
            HALF_WINDOW / 8.0,
        )
        .into_iter()
        .max_by(|&a, &b| covered(a).total_cmp(&covered(b)))?;

        let sky = Sky {
            body: Body::Sun,
            place,
            clock,
        };
        sky.view(
            Span::around(deepest, |t| -covered(t))?,
            Span::around(deepest, |t| discs(t).past_inner_contact()),
            deepest,
            |t| discs(t).magnitude(),
        )
    }
}

impl LunarEclipse {
    /// How a place sees the Moon cross the umbra, or the penumbra when the eclipse
    /// is only penumbral. `None` when the Moon is down all that time.
    pub fn seen_from(&self, place: Place, clock: Clock) -> Option<View> {
        let sky = Sky {
            body: Body::Moon,
            place,
            clock,
        };
        let shadow = self.umbra.unwrap_or(self.penumbra);

        sky.view(shadow.touching, shadow.inside, self.maximum, |t| {
            let earth = EarthShadow::at(t);
            earth.magnitude(match self.umbra {
                Some(_) => earth.umbra_radius,
                None => earth.penumbra_radius,
            })
        })
    }
}

/// The eclipsed body over one place.
struct Sky {
    body: Body,
    place: Place,
    clock: Clock,
}

impl Sky {
    fn view(
        &self,
        eclipse: Span,
        inside: Option<Span>,
        deepest: Instant,
        magnitude: impl Fn(Instant) -> f64,
    ) -> Option<View> {
        let seen = self.up_during(eclipse)?;
        let best = Instant(deepest.0.clamp(seen.start.0, seen.end.0));

        Some(View {
            eclipse,
            seen,
            best,
            magnitude: magnitude(best),
            altitude: self.altitude(best),
            inside: inside.and_then(|inside| self.up_during(inside)),
        })
    }

    /// The longest part of a span with the body above the horizon.
    fn up_during(&self, span: Span) -> Option<Span> {
        let height = |t| self.altitude(t) - RISE_ALTITUDE.to_radians();
        let mut bounds = vec![span.start];
        bounds.extend(angle_zeros(height, span.start, span.end, HORIZON_STEP));
        bounds.push(span.end);

        bounds
            .windows(2)
            .map(|pair| Span {
                start: pair[0],
                end: pair[1],
            })
            .filter(|part| height(part.middle()) > 0.0)
            .max_by(|a, b| a.seconds().total_cmp(&b.seconds()))
    }

    fn altitude(&self, t: Instant) -> f64 {
        let observer = Observer::new(self.place, self.clock, t);

        observer.altitude(observer.sight(self.body))
    }
}
