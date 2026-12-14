//! Angles as the tables print them, with a true minus sign.

use std::f64::consts::PI;

use lunario::Place;

/// An angle cut into a whole part, sixtieths, and sixtieths of those.
pub struct Sexagesimal {
    negative: bool,
    whole: u64,
    minutes: u64,
    /// With a leading zero and the decimals asked for.
    seconds: String,
}

/// Hours, minutes and seconds of right ascension.
pub fn hours(radians: f64, decimals: u32) -> Sexagesimal {
    let mut hours = Sexagesimal::new(radians * 12.0 / PI, decimals);
    hours.whole %= 24;
    hours
}

pub fn degrees(radians: f64, decimals: u32) -> Sexagesimal {
    Sexagesimal::new(radians.to_degrees(), decimals)
}

impl Sexagesimal {
    /// Rounds before it cuts, so no part ever reads 60.
    fn new(value: f64, decimals: u32) -> Self {
        let units = 10_u64.pow(decimals);
        let total = (value.abs() * 3600.0 * units as f64).round() as u64;
        let seconds = total % (60 * units);
        let whole_seconds = seconds / units;

        Self {
            negative: value < 0.0 && total > 0,
            whole: total / (3600 * units),
            minutes: total / (60 * units) % 60,
            seconds: match decimals {
                0 => format!("{whole_seconds:02}"),
                _ => format!(
                    "{whole_seconds:02}.{:0width$}",
                    seconds % units,
                    width = decimals as usize
                ),
            },
        }
    }

    /// `18 45 58.745`.
    pub fn spaced(&self) -> String {
        format!("{:02} {:02} {}", self.whole, self.minutes, self.seconds)
    }

    /// `−23 01 02.08`.
    pub fn signed_spaced(&self) -> String {
        format!("{}{}", self.sign(), self.spaced())
    }

    /// `22h 03m 54.3s`.
    pub fn with_hour_units(&self) -> String {
        format!("{:02}h {:02}m {}s", self.whole, self.minutes, self.seconds)
    }

    /// `11° 52′ 42.3″`.
    pub fn with_degree_units(&self) -> String {
        format!("{:02}° {:02}′ {}″", self.whole, self.minutes, self.seconds)
    }

    /// `−11° 52′ 42.3″`.
    pub fn signed_with_degree_units(&self) -> String {
        format!("{}{}", self.sign(), self.with_degree_units())
    }

    fn sign(&self) -> char {
        if self.negative { '−' } else { '+' }
    }
}

/// A place on the Earth, such as `12° 02.0′ S, 77° 01.0′ O`.
pub fn place(place: Place) -> String {
    let part = |radians: f64, positive: char, negative: char| {
        let tenths = (radians.to_degrees().abs() * 600.0).round() as u32;
        let side = if radians < 0.0 { negative } else { positive };
        format!(
            "{}° {:02}.{}′ {side}",
            tenths / 600,
            tenths / 10 % 60,
            tenths % 10
        )
    };

    format!(
        "{}, {}",
        part(place.latitude, 'N', 'S'),
        part(place.longitude, 'E', 'O')
    )
}

/// How far north or south, such as `0.97 N`.
pub fn north_south(radians: f64) -> String {
    let side = if radians < 0.0 { 'S' } else { 'N' };
    format!("{:.2} {side}", radians.to_degrees().abs())
}

/// Whole degrees of declination, such as `+49`.
pub fn signed_degrees(radians: f64) -> String {
    let degrees = radians.to_degrees().round();
    let sign = if degrees < 0.0 { '−' } else { '+' };
    format!("{sign}{:02}", degrees.abs())
}
