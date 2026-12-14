//! Find when a quantity crosses zero or turns around.
//!
//! Each search samples its window every `step` seconds, which must be shorter
//! than the time between two events, and then bisects. [`turning_angle_zeros`]
//! allows events closer together than that.

use std::f64::consts::{PI, TAU};

use crate::time::{Instant, Span};

const TOLERANCE_SECONDS: f64 = 1e-3;
/// Half the span of the central difference that stands for a derivative.
const SLOPE_SECONDS: f64 = 60.0;

/// Bring an angle to [-π, π).
pub fn wrap(angle: f64) -> f64 {
    (angle + PI).rem_euclid(TAU) - PI
}

/// Every instant from `start` up to `end` when an angle passes through zero.
pub fn angle_zeros(
    angle: impl Fn(Instant) -> f64,
    start: Instant,
    end: Instant,
    step: f64,
) -> Vec<Instant> {
    zeros_between(angle, &samples(start, end, step), end)
}

/// The parts of a span in which an angle is positive, in order.
pub fn positive_parts(angle: impl Fn(Instant) -> f64, span: Span, step: f64) -> Vec<Span> {
    let mut bounds = vec![span.start];
    bounds.extend(angle_zeros(&angle, span.start, span.end, step));
    bounds.push(span.end);

    bounds
        .windows(2)
        .map(|pair| Span {
            start: pair[0],
            end: pair[1],
        })
        .filter(|part| angle(part.middle()) > 0.0)
        .collect()
}

/// [`angle_zeros`] for an angle that can turn back, as the one between two planets
/// does. It also samples the turning points, so `step` only has to be shorter
/// than the time between those, however close together the zeros fall.
pub fn turning_angle_zeros(
    angle: impl Fn(Instant) -> f64,
    start: Instant,
    end: Instant,
    step: f64,
) -> Vec<Instant> {
    let slope = |t: Instant| wrap(angle(t.plus(SLOPE_SECONDS)) - angle(t.plus(-SLOPE_SECONDS)));
    let mut samples = samples(start, end, step);

    samples.extend(crossings(slope, changes_sign, &samples, end));
    samples.sort_by(|a, b| a.0.total_cmp(&b.0));
    zeros_between(angle, &samples, end)
}

/// Every local minimum of `f` from `start` up to `end`.
pub fn minima(f: impl Fn(Instant) -> f64, start: Instant, end: Instant, step: f64) -> Vec<Instant> {
    let slope = |t: Instant| f(t.plus(SLOPE_SECONDS)) - f(t.plus(-SLOPE_SECONDS));
    let turns_up = |before: f64, after: f64| before < 0.0 && after >= 0.0;

    crossings(slope, turns_up, &samples(start, end, step), end)
}

/// Every local maximum of `f` from `start` up to `end`.
pub fn maxima(f: impl Fn(Instant) -> f64, start: Instant, end: Instant, step: f64) -> Vec<Instant> {
    minima(|t| -f(t), start, end, step)
}

/// From `start` every `step` seconds to the first instant at or past `end`.
fn samples(start: Instant, end: Instant, step: f64) -> Vec<Instant> {
    let count = ((end.0 - start.0) / step).ceil() as u32;

    (0..=count)
        .map(|i| start.plus(f64::from(i) * step))
        .collect()
}

fn zeros_between(
    angle: impl Fn(Instant) -> f64,
    samples: &[Instant],
    end: Instant,
) -> Vec<Instant> {
    // A wrapped angle also changes sign where it jumps from π to -π.
    let passes_zero =
        |before: f64, after: f64| changes_sign(before, after) && (before - after).abs() < PI;

    crossings(|t| wrap(angle(t)), passes_zero, samples, end)
}

fn changes_sign(before: f64, after: f64) -> bool {
    (before < 0.0) != (after < 0.0)
}

/// Locate the sign change between neighbouring samples whose values pass
/// `is_event`.
fn crossings(
    f: impl Fn(Instant) -> f64,
    is_event: impl Fn(f64, f64) -> bool,
    samples: &[Instant],
    end: Instant,
) -> Vec<Instant> {
    let values: Vec<f64> = samples.iter().map(|&t| f(t)).collect();

    samples
        .windows(2)
        .zip(values.windows(2))
        .filter(|(_, value)| is_event(value[0], value[1]))
        .map(|(t, value)| bisect(&f, t[0], t[1], value[0] < 0.0))
        .filter(|&t| t < end)
        .collect()
}

/// The instant between `a` and `b` when a quantity of opposite signs there
/// passes through zero.
pub fn crossing(f: impl Fn(Instant) -> f64, a: Instant, b: Instant) -> Instant {
    let negative_at_a = f(a) < 0.0;

    bisect(f, a, b, negative_at_a)
}

fn bisect(
    f: impl Fn(Instant) -> f64,
    mut a: Instant,
    mut b: Instant,
    negative_at_a: bool,
) -> Instant {
    while b.0 - a.0 > TOLERANCE_SECONDS {
        let middle = a.plus((b.0 - a.0) / 2.0);
        if (f(middle) < 0.0) == negative_at_a {
            a = middle;
        } else {
            b = middle;
        }
    }
    b
}
