//! Read barycentric positions from the built-in DE440 coefficients.
//! `tools/ephemeris` writes the file and documents its layout.

use std::sync::LazyLock;

use crate::time::Instant;
use crate::vector::{Vector, add, scale};

static DATA: &[u8] = include_bytes!("../data/de440.bin");
static SERIES: LazyLock<Vec<Series>> = LazyLock::new(read_headers);

const HEADER_BYTES: usize = 28;
/// DE440's ratio of the Earth's mass to the Moon's.
const EARTH_MOON_MASS_RATIO: f64 = 81.300_568_221_497_22;

/// Index of each series in the file.
#[derive(Clone, Copy)]
pub enum Target {
    Sun,
    EarthMoonBarycenter,
    /// Measured from the Earth-Moon barycentre.
    Moon,
    Mercury,
    Venus,
    Mars,
    Jupiter,
    Saturn,
    Uranus,
    Neptune,
}

/// Position in km and velocity in km/s, in the ICRS.
#[derive(Clone, Copy)]
pub struct State {
    pub position: Vector,
    pub velocity: Vector,
}

struct Series {
    records: usize,
    coefficients: usize,
    start: f64,
    interval: f64,
    data: &'static [u8],
}

/// Position of the Earth from the barycentre of the Solar System.
pub fn earth(t: Instant) -> State {
    let barycenter = state(Target::EarthMoonBarycenter, t);
    let moon = state(Target::Moon, t);
    let recoil = -1.0 / EARTH_MOON_MASS_RATIO;

    State {
        position: add(barycenter.position, scale(moon.position, recoil)),
        velocity: add(barycenter.velocity, scale(moon.velocity, recoil)),
    }
}

/// State of a series from its own centre.
///
/// # Panics
///
/// If `t` is outside the years the file covers.
pub fn state(target: Target, t: Instant) -> State {
    let series = &SERIES[target as usize];
    let elapsed = (t.0 - series.start) / series.interval;
    assert!(
        elapsed >= 0.0 && elapsed < series.records as f64,
        "the ephemeris does not cover {t:?}"
    );

    let record = elapsed as usize;
    let x = 2.0 * (elapsed - record as f64) - 1.0;
    let axis_bytes = series.coefficients * 8;
    let axes: [(f64, f64); 3] = std::array::from_fn(|axis| {
        let offset = (record * 3 + axis) * axis_bytes;
        chebyshev(&series.data[offset..offset + axis_bytes], x)
    });

    State {
        position: axes.map(|(value, _)| value),
        velocity: axes.map(|(_, slope)| slope * 2.0 / series.interval),
    }
}

/// Value and derivative at `x` of a Chebyshev series of little-endian doubles.
fn chebyshev(coefficients: &[u8], x: f64) -> (f64, f64) {
    let (mut t, mut t_next) = (1.0, x);
    let (mut slope, mut slope_next) = (0.0, 1.0);
    let (mut value, mut derivative) = (0.0, 0.0);

    let (coefficients, _) = coefficients.as_chunks();
    for &bytes in coefficients {
        let c = f64::from_le_bytes(bytes);
        value += c * t;
        derivative += c * slope;
        (slope, slope_next) = (slope_next, 2.0 * t_next + 2.0 * x * slope_next - slope);
        (t, t_next) = (t_next, 2.0 * x * t_next - t);
    }

    (value, derivative)
}

fn read_headers() -> Vec<Series> {
    let count = read_u32(&DATA[..4]);
    let (headers, mut data) = DATA[4..].split_at(count * HEADER_BYTES);

    let (headers, _) = headers.as_chunks::<HEADER_BYTES>();

    headers
        .iter()
        .map(|header| {
            let records = read_u32(&header[4..8]);
            let coefficients = read_u32(&header[8..12]);
            let (own, rest) = data.split_at(records * coefficients * 3 * 8);
            data = rest;

            Series {
                records,
                coefficients,
                start: read_f64(&header[12..20]),
                interval: read_f64(&header[20..28]),
                data: own,
            }
        })
        .collect()
}

fn read_u32(bytes: &[u8]) -> usize {
    u32::from_le_bytes(bytes.try_into().expect("four bytes")) as usize
}

fn read_f64(bytes: &[u8]) -> f64 {
    f64::from_le_bytes(bytes.try_into().expect("eight bytes"))
}
