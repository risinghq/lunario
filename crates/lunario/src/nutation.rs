//! The IAU 2006/2000A nutation, read from a table.
//!
//! The series has about 1,400 terms and a year of events needs it hundreds of
//! thousands of times. Its fastest terms take days, so a cubic through values
//! six hours apart follows it to a few millionths of an arcsecond.

use std::sync::OnceLock;

use sofars::pnp::nut06a;

use crate::time::J2000_JD;

/// Days past J2000 where the table starts and ends, a little past the ephemeris.
const FIRST_DAY: f64 = -192.0;
const LAST_DAY: f64 = 22_464.0;
const NODES_PER_DAY: f64 = 4.0;
const DAYS_PER_BLOCK: f64 = 32.0;

const STEPS: usize = (DAYS_PER_BLOCK * NODES_PER_DAY) as usize;
/// A cubic needs one node before its interval and one after it.
const NODES: usize = STEPS + 3;
const BLOCKS: usize = ((LAST_DAY - FIRST_DAY) / DAYS_PER_BLOCK) as usize;

/// Angles in radians.
#[derive(Clone, Copy, Debug)]
pub struct Nutation {
    pub longitude: f64,
    pub obliquity: f64,
}

/// Each block is filled the first time it is read.
static TABLE: [OnceLock<Box<[Nutation]>>; BLOCKS] = [const { OnceLock::new() }; BLOCKS];

/// Nutation on a date in days past J2000.
pub fn nutation(days: f64) -> Nutation {
    let blocks = (days - FIRST_DAY) / DAYS_PER_BLOCK;
    if !(0.0..BLOCKS as f64).contains(&blocks) {
        return series(days);
    }

    let nodes = TABLE[blocks as usize].get_or_init(|| fill(blocks.floor()));
    let steps = blocks.fract() * STEPS as f64;
    let step = steps as usize;

    cubic(&nodes[step..step + 4], steps.fract())
}

fn fill(block: f64) -> Box<[Nutation]> {
    let start = FIRST_DAY + block * DAYS_PER_BLOCK;

    (0..NODES)
        .map(|node| series(start + (node as f64 - 1.0) / NODES_PER_DAY))
        .collect()
}

/// Lagrange's cubic through four nodes, `x` steps past the second.
fn cubic(nodes: &[Nutation], x: f64) -> Nutation {
    let weights = [
        -x * (x - 1.0) * (x - 2.0) / 6.0,
        (x + 1.0) * (x - 1.0) * (x - 2.0) / 2.0,
        -(x + 1.0) * x * (x - 2.0) / 2.0,
        (x + 1.0) * x * (x - 1.0) / 6.0,
    ];
    let sum = |angle: fn(&Nutation) -> f64| {
        nodes
            .iter()
            .zip(weights)
            .map(|(node, weight)| angle(node) * weight)
            .sum()
    };

    Nutation {
        longitude: sum(|node| node.longitude),
        obliquity: sum(|node| node.obliquity),
    }
}

fn series(days: f64) -> Nutation {
    let (longitude, obliquity) = nut06a(J2000_JD, days);

    Nutation {
        longitude,
        obliquity,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_follows_the_series() {
        // A step that shares no factor with the table's meets every part of an
        // interval.
        let mut days = FIRST_DAY;
        while days < LAST_DAY {
            let (table, exact) = (nutation(days), series(days));
            let error = (table.longitude - exact.longitude)
                .abs()
                .max((table.obliquity - exact.obliquity).abs());
            let arcseconds = error.to_degrees() * 3_600.0;
            assert!(arcseconds < 5e-6, "{arcseconds}″ off on day {days}");
            days += 3.137;
        }
    }
}
