use std::fmt;

use sofars::cal::{cal2jd, jd2cal};

pub(crate) const DAY: f64 = 86_400.0;
pub(crate) const HOUR: f64 = 3_600.0;
const J2000_MJD: f64 = 51_544.5;
pub(crate) const J2000_JD: f64 = 2_451_545.0;
const J2000_UNIX: f64 = 946_728_000.0;
const TT_MINUS_TAI: f64 = 32.184;

/// TAI - UTC from each date on, as a Modified Julian Date. No leap second has
/// been announced after 2017.
const LEAP_SECONDS: [(f64, f64); 6] = [
    (57_754.0, 37.0),
    (57_204.0, 36.0),
    (56_109.0, 35.0),
    (54_832.0, 34.0),
    (53_736.0, 33.0),
    (51_179.0, 32.0),
];

/// A moment in Terrestrial Time, in seconds past J2000.
///
/// The ephemeris runs on Barycentric Dynamical Time, which stays within 2 ms of
/// Terrestrial Time. The crate takes them as equal.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct Instant(pub f64);

impl Instant {
    pub fn plus(self, seconds: f64) -> Self {
        Self(self.0 + seconds)
    }

    /// Days past J2000.
    pub(crate) fn days(self) -> f64 {
        self.0 / DAY
    }
}

/// The time from one instant to a later one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Span {
    pub start: Instant,
    pub end: Instant,
}

impl Span {
    pub fn seconds(&self) -> f64 {
        self.end.0 - self.start.0
    }

    pub(crate) fn middle(&self) -> Instant {
        self.start.plus(self.seconds() / 2.0)
    }

    /// Both ends and the instants between them, at most `step` seconds apart.
    pub(crate) fn instants(self, step: f64) -> impl Iterator<Item = Instant> {
        let count = (self.seconds() / step).ceil().max(1.0);

        (0..=count as u32).map(move |i| self.start.plus(self.seconds() * f64::from(i) / count))
    }
}

/// The scale that calendar dates and hours are read in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Clock {
    /// Civil time, from the published leap seconds.
    Utc,
    /// Universal Time a fixed number of seconds behind Terrestrial Time.
    DeltaT(f64),
}

/// A Gregorian date and hour on some [`Clock`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DateTime {
    pub year: i32,
    pub month: i32,
    pub day: i32,
    pub hour: u32,
    pub minute: u32,
    pub second: f64,
}

impl Clock {
    /// The instant at 0h on a Gregorian date, or `None` if the date does not exist.
    pub fn midnight(self, year: i32, month: i32, day: i32) -> Option<Instant> {
        let (_, mjd) = cal2jd(year, month, day).ok()?;

        Some(self.instant((mjd - J2000_MJD) * DAY))
    }

    pub fn date_time(self, instant: Instant) -> DateTime {
        let seconds = self.seconds(instant);
        let days = (seconds / DAY + 0.5).floor();
        let seconds_of_day = seconds - (days - 0.5) * DAY;

        let (year, month, day, _) = jd2cal(J2000_JD - 0.5, days)
            .expect("the ephemeris only covers dates the calendar can express");
        let whole_minutes = (seconds_of_day / 60.0) as u32;

        DateTime {
            year,
            month,
            day,
            hour: whole_minutes / 60,
            minute: whole_minutes % 60,
            second: seconds_of_day - f64::from(whole_minutes) * 60.0,
        }
    }

    /// Seconds past 1970, as Unix time counts them when the clock is UTC.
    pub fn unix_seconds(self, instant: Instant) -> f64 {
        self.seconds(instant) + J2000_UNIX
    }

    /// The instant when this clock reads `seconds` past 1970.
    pub fn at_unix_seconds(self, seconds: f64) -> Instant {
        self.instant(seconds - J2000_UNIX)
    }

    /// Seconds past J2000 as this clock reads them.
    pub(crate) fn seconds(self, instant: Instant) -> f64 {
        let mjd = J2000_MJD + instant.days();
        let offset = self.offset(mjd - self.offset(mjd) / DAY);

        instant.0 - offset
    }

    /// The instant when this clock reads `seconds` past J2000.
    pub(crate) fn instant(self, seconds: f64) -> Instant {
        Instant(seconds + self.offset(J2000_MJD + seconds / DAY))
    }

    /// Terrestrial Time minus this clock, on a date given on this clock.
    fn offset(self, mjd: f64) -> f64 {
        match self {
            Clock::DeltaT(seconds) => seconds,
            Clock::Utc => {
                let (_, leap) = LEAP_SECONDS
                    .into_iter()
                    .find(|&(since, _)| mjd >= since)
                    .unwrap_or(LEAP_SECONDS[LEAP_SECONDS.len() - 1]);
                leap + TT_MINUS_TAI
            }
        }
    }
}

/// A calendar year the ephemeris covers, read on one clock.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Year {
    number: i32,
    clock: Clock,
    start: Instant,
    end: Instant,
}

impl Year {
    pub const FIRST: i32 = 2000;
    pub const LAST: i32 = 2060;

    pub fn new(number: i32, clock: Clock) -> Result<Self, YearOutOfRange> {
        if !(Self::FIRST..=Self::LAST).contains(&number) {
            return Err(YearOutOfRange(number));
        }
        let new_year = |y| clock.midnight(y, 1, 1).ok_or(YearOutOfRange(number));

        Ok(Self {
            number,
            clock,
            start: new_year(number)?,
            end: new_year(number + 1)?,
        })
    }

    pub fn number(&self) -> i32 {
        self.number
    }

    pub fn clock(&self) -> Clock {
        self.clock
    }

    /// 0h on 1 January.
    pub fn start(&self) -> Instant {
        self.start
    }

    /// 0h on 1 January of the next year.
    pub fn end(&self) -> Instant {
        self.end
    }
}

/// The year is outside the years the built-in ephemeris covers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct YearOutOfRange(pub i32);

impl fmt::Display for YearOutOfRange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "year {} is outside {}-{}, the years the ephemeris covers",
            self.0,
            Year::FIRST,
            Year::LAST
        )
    }
}

impl std::error::Error for YearOutOfRange {}
