//! Cut the Chebyshev coefficients the calendar needs out of a JPL kernel.
//!
//! The output starts with the number of series. One header per series follows:
//! NAIF id (i32), records (u32), coefficients per axis (u32), start (f64,
//! seconds past J2000) and record length (f64, seconds), all little-endian.
//!
//! The coefficients come last, in header order, as zigzag varints in units
//! of 10 cm. The rounding moves a body by less than a meter on each axis. The
//! first term of x in every record comes first, then that of y and z, then the
//! second term. Numbers of one size stay together, so the file compresses.

use std::error::Error;

use spicekit::daf::DafFile;

/// Target and centre of each series. Earth has none: it follows from the
/// Earth-Moon barycentre and the Moon.
const SERIES: [(i32, i32); 10] = [
    (10, 0),
    (3, 0),
    (301, 3),
    (1, 0),
    (2, 0),
    (4, 0),
    (5, 0),
    (6, 0),
    (7, 0),
    (8, 0),
];

const DAY: f64 = 86_400.0;
/// The calendar gives distances to the meter, so the file keeps 10 cm.
const UNITS_PER_KM: f64 = 10_000.0;
/// 1999-07-01 and 2061-07-01, in seconds past J2000. The half year on each side
/// of 2000-2060 covers searches that look past the calendar year.
const START: f64 = -184.5 * DAY;
const END: f64 = 22_461.5 * DAY;

struct Series {
    target: i32,
    coefficients_per_axis: usize,
    start: f64,
    interval: f64,
    coefficients: Vec<f64>,
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [kernel, output] = args.as_slice() else {
        return Err("usage: lunario-ephemeris DE440S.BSP OUTPUT".into());
    };

    let daf = DafFile::open(kernel)?;
    let series = SERIES
        .iter()
        .map(|&(target, center)| cut(&daf, target, center))
        .collect::<Result<Vec<_>, _>>()?;
    std::fs::write(output, encode(&series))?;

    Ok(())
}

/// Read the records of one segment that overlap `START..END`.
fn cut(daf: &DafFile, target: i32, center: i32) -> Result<Series, Box<dyn Error>> {
    let summary = daf
        .summaries()?
        .into_iter()
        .find(|s| s.integers[0] == target && s.integers[1] == center)
        .ok_or_else(|| format!("the kernel has no segment for {target} from {center}"))?;
    let [_, _, frame, data_type, first, last] = summary.integers[..] else {
        return Err(format!("segment {target} has an unexpected summary").into());
    };
    if (frame, data_type) != (1, 2) {
        return Err(format!("segment {target} is not a J2000 type 2 segment").into());
    }
    let (first, last) = (first as u32, last as u32);

    let trailer = daf.read_doubles(last - 3, last)?;
    let (segment_start, interval) = (trailer[0], trailer[1]);
    let (record_size, records) = (trailer[2] as usize, trailer[3] as usize);

    let from = ((START - segment_start) / interval).floor();
    let to = ((END - segment_start) / interval).ceil();
    if from < 0.0 || to as usize > records {
        return Err(format!("segment {target} does not cover 1999-2061").into());
    }

    let mut coefficients = Vec::new();
    for record in from as usize..to as usize {
        let address = first + (record * record_size) as u32;
        // Each record opens with its midpoint and radius, which follow from the header.
        let values = daf.read_doubles(address + 2, address + record_size as u32 - 1)?;
        coefficients.extend(values);
    }

    Ok(Series {
        target,
        coefficients_per_axis: (record_size - 2) / 3,
        start: segment_start + from * interval,
        interval,
        coefficients,
    })
}

fn encode(series: &[Series]) -> Vec<u8> {
    let mut bytes = (series.len() as u32).to_le_bytes().to_vec();
    for s in series {
        let records = s.coefficients.len() / (3 * s.coefficients_per_axis);
        bytes.extend(s.target.to_le_bytes());
        bytes.extend((records as u32).to_le_bytes());
        bytes.extend((s.coefficients_per_axis as u32).to_le_bytes());
        bytes.extend(s.start.to_le_bytes());
        bytes.extend(s.interval.to_le_bytes());
    }
    for s in series {
        let terms = s.coefficients_per_axis;
        for first in (0..terms).flat_map(|term| [term, terms + term, 2 * terms + term]) {
            for km in s.coefficients.iter().skip(first).step_by(3 * terms) {
                push_varint(&mut bytes, (km * UNITS_PER_KM).round() as i64);
            }
        }
    }
    bytes
}

fn push_varint(bytes: &mut Vec<u8>, value: i64) {
    let mut bits = ((value << 1) ^ (value >> 63)) as u64;
    while bits > 0x7f {
        bytes.push(bits as u8 | 0x80);
        bits >>= 7;
    }
    bytes.push(bits as u8);
}
