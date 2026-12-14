//! How events are grouped, named in a link and chosen for a subscription.

use crate::calendar::{Event, Phenomenon};
use crate::english;
use crate::moon::Phase;
use crate::observer::Place;
use crate::sun;
use crate::time::Year;

/// The groups a reader filters by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Category {
    Eclipses,
    Meteors,
    Moon,
    Encounters,
    Planets,
    Sun,
}

/// The groups a reader subscribes to. Finer than [`Category`], so the frequent
/// events can be left out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Topic {
    Eclipses,
    Meteors,
    /// New and full moons.
    Moons,
    /// Oppositions and greatest elongations.
    Planets,
    /// Equinoxes, solstices, the Earth's apsides and the Sun overhead.
    Seasons,
    Occultations,
    Conjunctions,
    /// Quarter moons, perigee and apogee.
    LunarDetails,
    SolarConjunctions,
}

impl Topic {
    pub const ALL: [Self; 9] = [
        Self::Eclipses,
        Self::Meteors,
        Self::Moons,
        Self::Planets,
        Self::Seasons,
        Self::Occultations,
        Self::Conjunctions,
        Self::LunarDetails,
        Self::SolarConjunctions,
    ];

    /// What a subscription holds until the reader chooses.
    pub const HIGHLIGHTS: [Self; 6] = [
        Self::Eclipses,
        Self::Meteors,
        Self::Moons,
        Self::Planets,
        Self::Seasons,
        Self::Occultations,
    ];

    /// The name in a link.
    pub fn slug(self) -> &'static str {
        match self {
            Self::Eclipses => "eclipses",
            Self::Meteors => "meteors",
            Self::Moons => "moons",
            Self::Planets => "planets",
            Self::Seasons => "seasons",
            Self::Occultations => "occultations",
            Self::Conjunctions => "conjunctions",
            Self::LunarDetails => "lunar-details",
            Self::SolarConjunctions => "solar-conjunctions",
        }
    }

    pub fn from_slug(slug: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|topic| topic.slug() == slug)
    }
}

impl Phenomenon {
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Season(_) => "season",
            Self::Perihelion(_) | Self::Aphelion(_) => "earth_apsis",
            Self::OverheadSun(_) => "overhead_sun",
            Self::MoonPhase(_) | Self::NotableFullMoon(_) => "moon_phase",
            Self::MoonApsis(_) => "moon_apsis",
            Self::SolarEclipse(_) => "solar_eclipse",
            Self::LunarEclipse(_) => "lunar_eclipse",
            Self::Occultation(_) => "occultation",
            Self::Conjunction { .. } => "conjunction",
            Self::SolarConjunction { .. } => "solar_conjunction",
            Self::Opposition { .. } => "opposition",
            Self::GreatestElongation { .. } => "greatest_elongation",
            Self::ClosestApproach { .. } => "closest_approach",
            Self::MeteorShower(_) => "meteor_shower",
        }
    }

    pub fn category(&self) -> Category {
        match self {
            Self::SolarEclipse(_) | Self::LunarEclipse(_) => Category::Eclipses,
            Self::MeteorShower(_) => Category::Meteors,
            Self::MoonPhase(_) | Self::NotableFullMoon(_) | Self::MoonApsis(_) => Category::Moon,
            Self::Conjunction { .. } | Self::ClosestApproach { .. } | Self::Occultation(_) => {
                Category::Encounters
            }
            Self::Opposition { .. }
            | Self::GreatestElongation { .. }
            | Self::SolarConjunction { .. } => Category::Planets,
            Self::Season(_) | Self::Perihelion(_) | Self::Aphelion(_) | Self::OverheadSun(_) => {
                Category::Sun
            }
        }
    }

    /// `None` for a closest approach, which repeats a conjunction.
    pub fn topic(&self) -> Option<Topic> {
        Some(match self {
            Self::SolarEclipse(_) | Self::LunarEclipse(_) => Topic::Eclipses,
            Self::MeteorShower(_) => Topic::Meteors,
            Self::MoonPhase(phase) if matches!(phase.phase, Phase::New | Phase::Full) => {
                Topic::Moons
            }
            Self::NotableFullMoon(_) => Topic::Moons,
            Self::MoonPhase(_) | Self::MoonApsis(_) => Topic::LunarDetails,
            Self::Opposition { .. } | Self::GreatestElongation { .. } => Topic::Planets,
            Self::Season(_) | Self::Perihelion(_) | Self::Aphelion(_) | Self::OverheadSun(_) => {
                Topic::Seasons
            }
            Self::Occultation(_) => Topic::Occultations,
            Self::Conjunction { .. } => Topic::Conjunctions,
            Self::SolarConjunction { .. } => Topic::SolarConjunctions,
            Self::ClosestApproach { .. } => return None,
        })
    }

    /// A date in the calendar with nothing to watch, so it has no time of day
    /// and no place misses it.
    pub fn is_date_only(&self) -> bool {
        match self {
            Self::Season(_)
            | Self::Perihelion(_)
            | Self::Aphelion(_)
            | Self::OverheadSun(_)
            | Self::SolarConjunction { .. } => true,
            Self::MoonPhase(phase) => phase.phase == Phase::New,
            _ => false,
        }
    }
}

impl Event {
    /// A name for the event that does not change with the language or the place,
    /// such as `2027-08-02-solar-eclipse-moon-sun`.
    pub fn id(&self, year: &Year) -> String {
        let date = year.clock().date_time(self.instant);
        let subject = match self.phenomenon {
            Phenomenon::MeteorShower(peak) => english::shower_name(peak.shower)
                .rsplit(' ')
                .next()
                .unwrap_or_default()
                .to_lowercase(),
            _ => self
                .phenomenon
                .objects()
                .into_iter()
                .map(|object| english::object_name(object).to_lowercase())
                .collect::<Vec<_>>()
                .join("-"),
        };

        format!(
            "{:04}-{:02}-{:02}-{}-{subject}",
            date.year,
            date.month,
            date.day,
            self.phenomenon.kind().replace('_', "-"),
        )
    }
}

/// The year's events as one place reads them: without the closest approaches,
/// and with the noons that have the Sun overhead there.
pub fn for_place(events: &[Event], year: &Year, place: Place) -> Vec<Event> {
    let mut read: Vec<Event> = events
        .iter()
        .filter(|event| event.phenomenon.topic().is_some())
        .copied()
        .collect();
    read.extend(overhead(year, place));
    read.sort_by(|a, b| a.instant.0.total_cmp(&b.instant.0));
    read
}

/// The noons of the year with the Sun over a place between the tropics.
pub fn overhead(year: &Year, place: Place) -> impl Iterator<Item = Event> {
    sun::zenith_passages(year, place)
        .into_iter()
        .map(|passage| Event {
            instant: passage.instant,
            phenomenon: Phenomenon::OverheadSun(passage),
        })
}
