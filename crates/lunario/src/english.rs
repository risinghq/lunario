//! The calendar's wording in English.

use crate::calendar::{Event, Phenomenon, Season, subject_first};
use crate::eclipses::{LunarKind, SolarKind};
use crate::meteors::Shower;
use crate::moon::{ApsisKind, Phase};
use crate::planets::{Direction, Side};
use crate::position::{Body, Object};
use crate::star::Star;
use crate::time::Year;

/// One line that says what happens, such as "Conjunction of Mars and the Moon".
pub fn title(event: &Event, year: &Year) -> String {
    match event.phenomenon {
        Phenomenon::Season(season) => season_name(season).to_owned(),
        Phenomenon::Perihelion(_) => "Earth at perihelion".to_owned(),
        Phenomenon::Aphelion(_) => "Earth at aphelion".to_owned(),
        Phenomenon::OverheadSun(_) => "Sun overhead at noon".to_owned(),
        Phenomenon::MoonPhase(event) => phase_name(event.phase).to_owned(),
        Phenomenon::NotableFullMoon(full_moon) => match (full_moon.near, full_moon.extreme) {
            (ApsisKind::Perigee, false) => "Full Moon, a supermoon".to_owned(),
            (ApsisKind::Apogee, false) => "Full Moon, a micromoon".to_owned(),
            (ApsisKind::Perigee, true) => {
                format!("Full Moon, the largest supermoon of {}", year.number())
            }
            (ApsisKind::Apogee, true) => {
                format!("Full Moon, the smallest micromoon of {}", year.number())
            }
        },
        Phenomenon::MoonApsis(apsis) => match apsis.kind {
            ApsisKind::Perigee => "Moon at perigee".to_owned(),
            ApsisKind::Apogee => "Moon at apogee".to_owned(),
        },
        Phenomenon::SolarEclipse(eclipse) => match eclipse.kind {
            SolarKind::Partial => "Partial solar eclipse",
            SolarKind::Annular => "Annular solar eclipse",
            SolarKind::Total => "Total solar eclipse",
            SolarKind::Hybrid => "Hybrid solar eclipse",
        }
        .to_owned(),
        Phenomenon::LunarEclipse(eclipse) => match eclipse.kind {
            LunarKind::Penumbral => "Penumbral lunar eclipse",
            LunarKind::Partial => "Partial lunar eclipse",
            LunarKind::Total => "Total lunar eclipse",
        }
        .to_owned(),
        Phenomenon::Occultation(occultation) => {
            format!("Occultation of {} by the Moon", the(occultation.object))
        }
        Phenomenon::Conjunction { first, second, .. } => {
            let (subject, other) = subject_first(first, second);
            format!("Conjunction of {} and {}", the(subject), the(other))
        }
        Phenomenon::SolarConjunction {
            planet,
            conjunction,
        } => {
            let name = body_name(planet);
            match (planet, conjunction.side) {
                (Body::Mercury | Body::Venus, Side::Inferior) => {
                    format!("Inferior conjunction of {name} with the Sun")
                }
                (Body::Mercury | Body::Venus, Side::Superior) => {
                    format!("Superior conjunction of {name} with the Sun")
                }
                _ => format!("Conjunction of {name} with the Sun"),
            }
        }
        Phenomenon::Opposition { planet, .. } => format!("{} at opposition", body_name(planet)),
        Phenomenon::GreatestElongation { planet, elongation } => format!(
            "Greatest {} elongation of {}",
            match elongation.direction {
                Direction::East => "eastern",
                Direction::West => "western",
            },
            body_name(planet)
        ),
        Phenomenon::ClosestApproach { first, second, .. } => {
            let (subject, other) = subject_first(first.into(), second.into());
            format!("Closest approach of {} and {}", the(subject), the(other))
        }
        Phenomenon::MeteorShower(peak) => format!("Peak of the {}", shower_name(peak.shower)),
    }
}

pub fn body_name(body: Body) -> &'static str {
    match body {
        Body::Sun => "Sun",
        Body::Moon => "Moon",
        Body::Mercury => "Mercury",
        Body::Venus => "Venus",
        Body::Mars => "Mars",
        Body::Jupiter => "Jupiter",
        Body::Saturn => "Saturn",
        Body::Uranus => "Uranus",
        Body::Neptune => "Neptune",
    }
}

pub fn star_name(star: Star) -> &'static str {
    match star {
        Star::Aldebaran => "Aldebaran",
        Star::Pollux => "Pollux",
        Star::Regulus => "Regulus",
        Star::Spica => "Spica",
        Star::Antares => "Antares",
    }
}

pub fn object_name(object: Object) -> &'static str {
    match object {
        Object::Body(body) => body_name(body),
        Object::Star(star) => star_name(star),
    }
}

pub fn shower_name(shower: Shower) -> &'static str {
    match shower {
        Shower::Quadrantids => "Quadrantids",
        Shower::AprilLyrids => "Lyrids",
        Shower::EtaAquariids => "η Aquariids",
        Shower::DaytimeArietids => "Daytime Arietids",
        Shower::SouthernDeltaAquariids => "Southern δ Aquariids",
        Shower::Perseids => "Perseids",
        Shower::Orionids => "Orionids",
        Shower::Leonids => "Leonids",
        Shower::Geminids => "Geminids",
    }
}

fn phase_name(phase: Phase) -> &'static str {
    match phase {
        Phase::New => "New Moon",
        Phase::FirstQuarter => "First quarter Moon",
        Phase::Full => "Full Moon",
        Phase::LastQuarter => "Last quarter Moon",
    }
}

fn season_name(season: Season) -> &'static str {
    match season {
        Season::MarchEquinox => "March equinox",
        Season::JuneSolstice => "June solstice",
        Season::SeptemberEquinox => "September equinox",
        Season::DecemberSolstice => "December solstice",
    }
}

fn the(object: Object) -> String {
    match object {
        Object::Body(body @ (Body::Sun | Body::Moon)) => format!("the {}", body_name(body)),
        _ => object_name(object).to_owned(),
    }
}
