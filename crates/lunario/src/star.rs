use std::f64::consts::TAU;

use sofars::astro::pmpx;

use crate::position::AU_KM;
use crate::time::Instant;
use crate::vector::{Vector, scale};

const JULIAN_YEAR_DAYS: f64 = 365.25;
const ARCSECONDS_PER_TURN: f64 = 1_296_000.0;

/// The bright stars near the ecliptic, which the Moon and the planets pass.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Star {
    Aldebaran,
    Pollux,
    Regulus,
    Spica,
    Antares,
}

/// ICRS coordinates at epoch J2000.
struct Entry {
    /// Hours, minutes and seconds.
    right_ascension: [f64; 3],
    /// Degrees, minutes and seconds, all with the sign of the declination.
    declination: [f64; 3],
    /// Arcseconds per year on the sky, so the right ascension has its cos δ.
    proper_motion: [f64; 2],
    /// Arcseconds.
    parallax: f64,
}

impl Star {
    pub const ALL: [Star; 5] = [
        Star::Aldebaran,
        Star::Pollux,
        Star::Regulus,
        Star::Spica,
        Star::Antares,
    ];

    /// Van Leeuwen's reduction of the Hipparcos data (2007), which SIMBAD brings
    /// to epoch J2000.
    fn entry(self) -> Entry {
        match self {
            Star::Aldebaran => Entry {
                right_ascension: [4.0, 35.0, 55.23907],
                declination: [16.0, 30.0, 33.4885],
                proper_motion: [0.06345, -0.18894],
                parallax: 0.04894,
            },
            Star::Pollux => Entry {
                right_ascension: [7.0, 45.0, 18.94987],
                declination: [28.0, 1.0, 34.3160],
                proper_motion: [-0.62655, -0.04580],
                parallax: 0.09654,
            },
            Star::Regulus => Entry {
                right_ascension: [10.0, 8.0, 22.31099],
                declination: [11.0, 58.0, 1.9516],
                proper_motion: [-0.24873, 0.00559],
                parallax: 0.04113,
            },
            Star::Spica => Entry {
                right_ascension: [13.0, 25.0, 11.57937],
                declination: [-11.0, -9.0, -40.7501],
                proper_motion: [-0.04235, -0.03067],
                parallax: 0.01306,
            },
            Star::Antares => Entry {
                right_ascension: [16.0, 29.0, 24.45970],
                declination: [-26.0, -25.0, -55.2094],
                proper_motion: [-0.01211, -0.02330],
                parallax: 0.00589,
            },
        }
    }
}

/// Direction of a star from an observer at `observer` km from the barycentre of
/// the solar system.
pub fn direction(star: Star, t: Instant, observer: Vector) -> Vector {
    // Radial velocity moves these stars by 2 milliarcseconds at most in 60 years.
    const RADIAL_VELOCITY: f64 = 0.0;
    let entry = star.entry();
    let right_ascension = sexagesimal(entry.right_ascension) * TAU / 24.0;
    let declination = sexagesimal(entry.declination).to_radians();
    let [along_parallel, along_meridian] = entry
        .proper_motion
        .map(|arcseconds| arcseconds * TAU / ARCSECONDS_PER_TURN);

    pmpx(
        right_ascension,
        declination,
        along_parallel / declination.cos(),
        along_meridian,
        entry.parallax,
        RADIAL_VELOCITY,
        t.days() / JULIAN_YEAR_DAYS,
        scale(observer, 1.0 / AU_KM),
    )
}

pub fn distance_km(star: Star) -> f64 {
    AU_KM / (star.entry().parallax * TAU / ARCSECONDS_PER_TURN)
}

fn sexagesimal([whole, minutes, seconds]: [f64; 3]) -> f64 {
    whole + minutes / 60.0 + seconds / 3600.0
}
