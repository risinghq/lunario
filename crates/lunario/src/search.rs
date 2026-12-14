//! Find when a quantity crosses zero or turns around.
//!
//! Each search samples its window every `step` seconds, which must be shorter
//! than the time between two events, and then bisects.

use std::f64::consts::{PI, TAU};

use crate::time::Instant;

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
    // A wrapped angle also changes sign where it jumps from π to -π.
    let passes_zero =
        |before: f64, after: f64| (before < 0.0) != (after < 0.0) && (before - after).abs() < PI;

    crossings(|t| wrap(angle(t)), passes_zero, start, end, step)
}

/// Every local minimum of `f` from `start` up to `end`.
pub fn minima(f: impl Fn(Instant) -> f64, start: Instant, end: Instant, step: f64) -> Vec<Instant> {
    let slope = |t: Instant| f(t.plus(SLOPE_SECONDS)) - f(t.plus(-SLOPE_SECONDS));
    let turns_up = |before: f64, after: f64| before < 0.0 && after >= 0.0;

    crossings(slope, turns_up, start, end, step)
}

/// Every local maximum of `f` from `start` up to `end`.
pub fn maxima(f: impl Fn(Instant) -> f64, start: Instant, end: Instant, step: f64) -> Vec<Instant> {
    minima(|t| -f(t), start, end, step)
}

/// Locate the sign change inside each step whose end values pass `is_event`.
fn crossings(
    f: impl Fn(Instant) -> f64,
    is_event: impl Fn(f64, f64) -> bool,
    start: Instant,
    end: Instant,
    step: f64,
) -> Vec<Instant> {
    let mut found = Vec::new();
    let mut a = start;
    let mut before = f(a);

    while a < end {
        let b = a.plus(step);
        let after = f(b);
        if is_event(before, after) {
            found.push(bisect(&f, a, b, before < 0.0));
        }
        (a, before) = (b, after);
    }

    found.retain(|&t| t < end);
    found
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
