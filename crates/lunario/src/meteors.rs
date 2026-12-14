//! The strongest meteor showers: when each one peaks, and the night to watch it
//! from a place.

use crate::observer::{Observer, Place, direction};
use crate::position::{Body, j2000_longitude};
use crate::search::angle_zeros;
use crate::time::{Clock, DAY, Instant, Span, Year};
use crate::vector::Vector;

/// Altitude of the Sun's centre at sunrise and sunset, in degrees. Refraction
/// and the Sun's radius lower it.
const SUNRISE_ALTITUDE: f64 = -0.833;
/// Shorter than any night a radiant is up.
const NIGHT_STEP: f64 = 600.0;

/// Every shower the International Meteor Organization lists with 15 meteors per
/// hour or more each year.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Shower {
    Quadrantids,
    AprilLyrids,
    EtaAquariids,
    DaytimeArietids,
    SouthernDeltaAquariids,
    Perseids,
    Orionids,
    Leonids,
    Geminids,
}

/// A day that comes back every year.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MonthDay {
    pub month: i32,
    pub day: i32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShowerPeak {
    pub shower: Shower,
    pub instant: Instant,
}

/// A row of the working list in the IMO's Meteor Shower Calendar.
struct Entry {
    active: [(i32, i32); 2],
    /// The Sun's ecliptic longitude at the peak, for the equinox of J2000, in
    /// degrees. The Earth meets the same stretch of the stream there each year.
    peak_longitude: f64,
    /// Right ascension and declination of the radiant in degrees.
    radiant: (f64, f64),
    zenithal_rate: u32,
}

impl Shower {
    /// In the order of their peaks through the year.
    pub const ALL: [Self; 9] = [
        Self::Quadrantids,
        Self::AprilLyrids,
        Self::EtaAquariids,
        Self::DaytimeArietids,
        Self::SouthernDeltaAquariids,
        Self::Perseids,
        Self::Orionids,
        Self::Leonids,
        Self::Geminids,
    ];

    /// First and last day with meteors. The Quadrantids start in December.
    pub fn active(self) -> [MonthDay; 2] {
        self.entry()
            .active
            .map(|(month, day)| MonthDay { month, day })
    }

    /// Right ascension of the point the meteors come from at the peak, in
    /// radians.
    pub fn right_ascension(self) -> f64 {
        self.entry().radiant.0.to_radians()
    }

    /// Declination of the same point, in radians.
    pub fn declination(self) -> f64 {
        self.entry().radiant.1.to_radians()
    }

    /// Meteors per hour at the peak, under a dark sky with the radiant overhead.
    pub fn zenithal_rate(self) -> u32 {
        self.entry().zenithal_rate
    }

    fn entry(self) -> Entry {
        let (active, peak_longitude, radiant, zenithal_rate) = match self {
            Self::Quadrantids => ([(12, 28), (1, 12)], 283.15, (230.0, 49.0), 80),
            Self::AprilLyrids => ([(4, 14), (4, 30)], 32.32, (271.0, 34.0), 18),
            Self::EtaAquariids => ([(4, 19), (5, 28)], 45.5, (338.0, -1.0), 50),
            Self::DaytimeArietids => ([(5, 14), (6, 24)], 76.7, (43.0, 24.0), 30),
            Self::SouthernDeltaAquariids => ([(7, 12), (8, 23)], 128.0, (340.0, -16.0), 25),
            Self::Perseids => ([(7, 17), (8, 24)], 140.0, (48.0, 58.0), 110),
            Self::Orionids => ([(10, 2), (11, 7)], 208.0, (95.0, 16.0), 20),
            Self::Leonids => ([(11, 6), (11, 30)], 235.27, (152.0, 22.0), 15),
            Self::Geminids => ([(12, 4), (12, 20)], 262.2, (112.0, 33.0), 150),
        };

        Entry {
            active,
            peak_longitude,
            radiant,
            zenithal_rate,
        }
    }
}

/// The peaks of the year, in order.
pub fn peaks(year: &Year) -> Vec<ShowerPeak> {
    Shower::ALL
        .into_iter()
        .flat_map(|shower| {
            let longitude = shower.entry().peak_longitude.to_radians();
            let past_peak = |t| j2000_longitude(Body::Sun, t) - longitude;

            angle_zeros(past_peak, year.start(), year.end(), 10.0 * DAY)
                .into_iter()
                .map(move |instant| ShowerPeak { shower, instant })
        })
        .collect()
}

impl ShowerPeak {
    /// The hours a place has the Sun down and the radiant up, in the night
    /// closest to the peak. `None` near the poles, when no night begins and ends.
    pub fn night(&self, place: Place, clock: Clock) -> Option<Span> {
        let radiant = direction(self.shower.right_ascension(), self.shower.declination());
        let start = self.instant.plus(-1.5 * DAY);
        let end = self.instant.plus(1.5 * DAY);
        let height = |t| height_in_the_dark(radiant, place, clock, t);

        let turns = angle_zeros(height, start, end, NIGHT_STEP);
        let already_up = usize::from(height(start) > 0.0);

        turns
            .get(already_up..)?
            .as_chunks()
            .0
            .iter()
            .map(|&[start, end]| Span { start, end })
            .min_by(|a, b| {
                let off_peak = |span: &Span| (span.middle().0 - self.instant.0).abs();
                off_peak(a).total_cmp(&off_peak(b))
            })
    }
}

/// Positive while the radiant is above the horizon and the Sun is down.
fn height_in_the_dark(radiant: Vector, place: Place, clock: Clock, t: Instant) -> f64 {
    let observer = Observer::new(place, clock, t);
    let sun = observer.altitude(observer.sight(Body::Sun));

    observer
        .altitude(radiant)
        .min(SUNRISE_ALTITUDE.to_radians() - sun)
}
