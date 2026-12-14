//! Every phenomenon of the year in one list, in time order.

use crate::eclipses::{self, LunarEclipse, SolarEclipse};
use crate::meteors::{self, ShowerPeak};
use crate::moon::{self, NotableFullMoon, PhaseEvent};
use crate::occultations::{self, Occultation};
use crate::planets::{self, Approach, Conjunction, Elongation, Opposition, SolarConjunction};
use crate::position::{Body, Object};
use crate::star::Star;
use crate::sun;
use crate::time::{Instant, Year};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phenomenon {
    Season(Season),
    Perihelion(sun::Apsis),
    Aphelion(sun::Apsis),
    /// Depends on the place, so [`events`] has none. See
    /// [`overhead`](crate::topic::overhead).
    OverheadSun(sun::Passage),
    /// Any phase but the full moons that are a [`Phenomenon::NotableFullMoon`].
    MoonPhase(PhaseEvent),
    NotableFullMoon(NotableFullMoon),
    MoonApsis(moon::Apsis),
    SolarEclipse(SolarEclipse),
    LunarEclipse(LunarEclipse),
    Occultation(Occultation),
    /// Between the Moon, the planets and the stars. The Sun has its own.
    Conjunction {
        first: Object,
        second: Object,
        conjunction: Conjunction,
    },
    SolarConjunction {
        planet: Body,
        conjunction: SolarConjunction,
    },
    Opposition {
        planet: Body,
        opposition: Opposition,
    },
    GreatestElongation {
        planet: Body,
        elongation: Elongation,
    },
    ClosestApproach {
        first: Body,
        second: Body,
        approach: Approach,
    },
    MeteorShower(ShowerPeak),
}

impl Phenomenon {
    /// What the event is about, besides the Earth. Empty for a meteor shower.
    pub fn objects(&self) -> Vec<Object> {
        match *self {
            Self::Season(_) | Self::Perihelion(_) | Self::Aphelion(_) | Self::OverheadSun(_) => {
                vec![Body::Sun.into()]
            }
            Self::MoonPhase(_) | Self::NotableFullMoon(_) | Self::MoonApsis(_) => {
                vec![Body::Moon.into()]
            }
            Self::SolarEclipse(_) | Self::LunarEclipse(_) => {
                vec![Body::Moon.into(), Body::Sun.into()]
            }
            Self::Occultation(occultation) => vec![Body::Moon.into(), occultation.object],
            Self::Conjunction { first, second, .. } => vec![first, second],
            Self::SolarConjunction { planet, .. } => vec![planet.into(), Body::Sun.into()],
            Self::Opposition { planet, .. } | Self::GreatestElongation { planet, .. } => {
                vec![planet.into()]
            }
            Self::ClosestApproach { first, second, .. } => vec![first.into(), second.into()],
            Self::MeteorShower(_) => Vec::new(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Season {
    MarchEquinox,
    JuneSolstice,
    SeptemberEquinox,
    DecemberSolstice,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Event {
    /// The maximum, for an eclipse, an occultation or a meteor shower.
    pub instant: Instant,
    pub phenomenon: Phenomenon,
}

/// The events of the year in time order. Each pair of objects comes once, with
/// the Moon first and then the planets outward from the Sun.
pub fn events(year: &Year) -> Vec<Event> {
    let mut events = sun_events(year);
    events.extend(moon_events(year));
    events.extend(eclipse_events(year));
    events.extend(occultation_events(year));
    for planet in planets::ALL {
        events.extend(planet_events(year, planet));
    }
    events.extend(meetings(year));
    events.extend(meteors::peaks(year).into_iter().map(|peak| Event {
        instant: peak.instant,
        phenomenon: Phenomenon::MeteorShower(peak),
    }));

    events.sort_by(|a, b| a.instant.0.total_cmp(&b.instant.0));
    events
}

/// The order to name a pair in: a planet before the Moon, and the Moon before a
/// star.
pub(crate) fn subject_first(first: Object, second: Object) -> (Object, Object) {
    match (first, second) {
        (Object::Body(Body::Moon), Object::Body(_)) => (second, first),
        _ => (first, second),
    }
}

fn sun_events(year: &Year) -> Vec<Event> {
    let seasons = sun::seasons(year);
    let (perihelion, aphelion) = (sun::perihelion(year), sun::aphelion(year));

    [
        (
            seasons.march_equinox,
            Phenomenon::Season(Season::MarchEquinox),
        ),
        (
            seasons.june_solstice,
            Phenomenon::Season(Season::JuneSolstice),
        ),
        (
            seasons.september_equinox,
            Phenomenon::Season(Season::SeptemberEquinox),
        ),
        (
            seasons.december_solstice,
            Phenomenon::Season(Season::DecemberSolstice),
        ),
        (perihelion.instant, Phenomenon::Perihelion(perihelion)),
        (aphelion.instant, Phenomenon::Aphelion(aphelion)),
    ]
    .map(|(instant, phenomenon)| Event {
        instant,
        phenomenon,
    })
    .to_vec()
}

fn moon_events(year: &Year) -> Vec<Event> {
    let notable = moon::notable_full_moons(year);
    let phases = moon::phases(year).into_iter().map(|phase| {
        let full_moon = notable.iter().find(|notable| notable.full_moon == phase);
        Event {
            instant: phase.instant,
            phenomenon: full_moon.map_or(Phenomenon::MoonPhase(phase), |&full_moon| {
                Phenomenon::NotableFullMoon(full_moon)
            }),
        }
    });
    let apsides = moon::apsides(year).into_iter().map(|apsis| Event {
        instant: apsis.instant,
        phenomenon: Phenomenon::MoonApsis(apsis),
    });

    phases.chain(apsides).collect()
}

fn eclipse_events(year: &Year) -> Vec<Event> {
    let solar = eclipses::solar(year).into_iter().map(|eclipse| Event {
        instant: eclipse.maximum,
        phenomenon: Phenomenon::SolarEclipse(eclipse),
    });
    let lunar = eclipses::lunar(year).into_iter().map(|eclipse| Event {
        instant: eclipse.maximum,
        phenomenon: Phenomenon::LunarEclipse(eclipse),
    });

    solar.chain(lunar).collect()
}

fn occultation_events(year: &Year) -> impl Iterator<Item = Event> {
    let planets = planets::ALL.map(Object::from);
    let stars = Star::ALL.map(Object::from);

    planets
        .into_iter()
        .chain(stars)
        .flat_map(|object| occultations::of(year, object))
        .map(|occultation| Event {
            instant: occultation.maximum,
            phenomenon: Phenomenon::Occultation(occultation),
        })
}

/// What a planet does with respect to the Sun.
fn planet_events(year: &Year, planet: Body) -> Vec<Event> {
    let conjunctions = planets::solar_conjunctions(year, planet)
        .into_iter()
        .map(|conjunction| Event {
            instant: conjunction.conjunction.instant,
            phenomenon: Phenomenon::SolarConjunction {
                planet,
                conjunction,
            },
        });
    let oppositions = planets::oppositions(year, planet)
        .into_iter()
        .map(|opposition| Event {
            instant: opposition.instant,
            phenomenon: Phenomenon::Opposition { planet, opposition },
        });
    let elongations = planets::greatest_elongations(year, planet)
        .into_iter()
        .map(|elongation| Event {
            instant: elongation.instant,
            phenomenon: Phenomenon::GreatestElongation { planet, elongation },
        });

    conjunctions.chain(oppositions).chain(elongations).collect()
}

/// Conjunctions and closest approaches of the Moon and the planets with each
/// other, and their conjunctions with the stars.
fn meetings(year: &Year) -> Vec<Event> {
    let wanderers = [&[Body::Moon], planets::ALL.as_slice()].concat();
    let mut events = Vec::new();

    for (index, &first) in wanderers.iter().enumerate() {
        for &second in &wanderers[index + 1..] {
            events.extend(conjunctions(year, first.into(), second.into()));
            events.extend(approaches(year, first, second));
        }
        for star in Star::ALL {
            events.extend(conjunctions(year, first.into(), star.into()));
        }
    }
    events
}

fn conjunctions(year: &Year, first: Object, second: Object) -> impl Iterator<Item = Event> {
    planets::conjunctions(year, first, second)
        .into_iter()
        .map(move |conjunction| Event {
            instant: conjunction.instant,
            phenomenon: Phenomenon::Conjunction {
                first,
                second,
                conjunction,
            },
        })
}

fn approaches(year: &Year, first: Body, second: Body) -> impl Iterator<Item = Event> {
    planets::closest_approaches(year, first, second)
        .into_iter()
        .map(move |approach| Event {
            instant: approach.instant,
            phenomenon: Phenomenon::ClosestApproach {
                first,
                second,
                approach,
            },
        })
}
