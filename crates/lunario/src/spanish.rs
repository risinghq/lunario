//! The calendar's wording in Spanish.

use crate::calendar::{Event, Phenomenon, Season, subject_first};
use crate::eclipses::{LunarKind, SolarKind};
use crate::meteors::Shower;
use crate::moon::{ApsisKind, NotableFullMoon, Phase};
use crate::peru;
use crate::planets::{Direction, Side, SolarConjunction};
use crate::position::{Body, Object};
use crate::star::Star;
use crate::time::Year;

pub const MONTHS: [&str; 12] = [
    "enero",
    "febrero",
    "marzo",
    "abril",
    "mayo",
    "junio",
    "julio",
    "agosto",
    "septiembre",
    "octubre",
    "noviembre",
    "diciembre",
];

/// The title, and for an eclipse or an occultation whether Peru sees it.
pub fn describe(event: &Event, year: &Year) -> String {
    let title = title(event, year);
    let seen = match event.phenomenon {
        Phenomenon::SolarEclipse(eclipse) => peru::sees_solar(&eclipse, year.clock()),
        Phenomenon::LunarEclipse(eclipse) => peru::sees_lunar(&eclipse, year.clock()),
        Phenomenon::Occultation(occultation) => peru::sees_occultation(&occultation, year.clock()),
        _ => return title,
    };

    format!("{title}. {}", visibility(seen))
}

/// One line that says what happens, such as "Conjunción de Marte con la Luna".
pub fn title(event: &Event, year: &Year) -> String {
    match event.phenomenon {
        Phenomenon::Season(season) => season_name(season).to_owned(),
        Phenomenon::Perihelion(_) => "El Sol en el perihelio".to_owned(),
        Phenomenon::Aphelion(_) => "El Sol en el afelio".to_owned(),
        Phenomenon::OverheadSun(_) => "El Sol en el cenit al mediodía".to_owned(),
        Phenomenon::MoonPhase(event) => format!("La Luna en {}", phase_name(event.phase)),
        Phenomenon::NotableFullMoon(full_moon) => {
            format!("La Luna en fase llena y {}", rank(&full_moon, year))
        }
        Phenomenon::MoonApsis(apsis) => match apsis.kind {
            ApsisKind::Perigee => "La Luna en su perigeo".to_owned(),
            ApsisKind::Apogee => "La Luna en su apogeo".to_owned(),
        },
        Phenomenon::SolarEclipse(eclipse) => {
            format!("Eclipse {} de Sol", solar_kind(eclipse.kind))
        }
        Phenomenon::LunarEclipse(eclipse) => {
            format!("Eclipse {} de Luna", lunar_kind(eclipse.kind))
        }
        Phenomenon::Occultation(occultation) => {
            format!("Ocultación {} por la Luna", of(occultation.object))
        }
        Phenomenon::Conjunction { first, second, .. } => {
            let (subject, other) = subject_first(first, second);
            format!("Conjunción {} con {}", of(subject), the(other))
        }
        Phenomenon::SolarConjunction {
            planet,
            conjunction,
        } => solar_conjunction(planet, &conjunction),
        Phenomenon::Opposition { planet, .. } => format!("{} en oposición", body_name(planet)),
        Phenomenon::GreatestElongation { planet, elongation } => format!(
            "Máxima elongación {} de {}",
            direction(elongation.direction),
            body_name(planet)
        ),
        Phenomenon::ClosestApproach { first, second, .. } => {
            let (subject, other) = subject_first(first.into(), second.into());
            format!(
                "Máximo acercamiento entre {} y {}",
                the(subject),
                the(other)
            )
        }
        Phenomenon::MeteorShower(peak) => {
            format!("Máxima caída de meteoros {}", shower_name(peak.shower))
        }
    }
}

pub fn body_name(body: Body) -> &'static str {
    match body {
        Body::Sun => "Sol",
        Body::Moon => "Luna",
        Body::Mercury => "Mercurio",
        Body::Venus => "Venus",
        Body::Mars => "Marte",
        Body::Jupiter => "Júpiter",
        Body::Saturn => "Saturno",
        Body::Uranus => "Urano",
        Body::Neptune => "Neptuno",
    }
}

pub fn star_name(star: Star) -> &'static str {
    match star {
        Star::Aldebaran => "Aldebarán",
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
        Shower::Quadrantids => "Cuadrántidas",
        Shower::AprilLyrids => "Líridas",
        Shower::EtaAquariids => "η Acuáridas",
        Shower::DaytimeArietids => "Ariétidas",
        Shower::SouthernDeltaAquariids => "δ Acuáridas",
        Shower::Perseids => "Perseidas",
        Shower::Orionids => "Oriónidas",
        Shower::Leonids => "Leónidas",
        Shower::Geminids => "Gemínidas",
    }
}

pub fn phase_name(phase: Phase) -> &'static str {
    match phase {
        Phase::New => "fase nueva",
        Phase::FirstQuarter => "cuarto creciente",
        Phase::Full => "fase llena",
        Phase::LastQuarter => "cuarto menguante",
    }
}

pub fn season_name(season: Season) -> &'static str {
    match season {
        Season::MarchEquinox => "Equinoccio de marzo",
        Season::JuneSolstice => "Solsticio de junio",
        Season::SeptemberEquinox => "Equinoccio de septiembre",
        Season::DecemberSolstice => "Solsticio de diciembre",
    }
}

pub fn solar_kind(kind: SolarKind) -> &'static str {
    match kind {
        SolarKind::Partial => "parcial",
        SolarKind::Annular => "anular",
        SolarKind::Total => "total",
        SolarKind::Hybrid => "híbrido",
    }
}

pub fn lunar_kind(kind: LunarKind) -> &'static str {
    match kind {
        LunarKind::Penumbral => "penumbral",
        LunarKind::Partial => "parcial",
        LunarKind::Total => "total",
    }
}

pub fn direction(direction: Direction) -> &'static str {
    match direction {
        Direction::East => "este",
        Direction::West => "oeste",
    }
}

pub fn visibility(visible: bool) -> &'static str {
    if visible {
        "Visible en el Perú"
    } else {
        "No visible en el Perú"
    }
}

fn rank(full_moon: &NotableFullMoon, year: &Year) -> String {
    match (full_moon.near, full_moon.extreme) {
        (ApsisKind::Perigee, false) => "superluna".to_owned(),
        (ApsisKind::Apogee, false) => "microluna".to_owned(),
        (ApsisKind::Perigee, true) => {
            format!("mayor de las superlunas del {}", year.number())
        }
        (ApsisKind::Apogee, true) => {
            format!("menor de las microlunas del {}", year.number())
        }
    }
}

/// An outer planet only has superior conjunctions, so its line leaves the word
/// out.
fn solar_conjunction(planet: Body, conjunction: &SolarConjunction) -> String {
    let name = body_name(planet);

    match (planet, conjunction.side) {
        (Body::Mercury | Body::Venus, Side::Inferior) => {
            format!("Conjunción inferior de {name} con el Sol")
        }
        (Body::Mercury | Body::Venus, Side::Superior) => {
            format!("Conjunción superior de {name} con el Sol")
        }
        _ => format!("Conjunción de {name} con el Sol"),
    }
}

fn the(object: Object) -> String {
    match object {
        Object::Body(Body::Moon) => "la Luna".to_owned(),
        Object::Body(Body::Sun) => "el Sol".to_owned(),
        _ => object_name(object).to_owned(),
    }
}

fn of(object: Object) -> String {
    match object {
        Object::Body(Body::Sun) => "del Sol".to_owned(),
        _ => format!("de {}", the(object)),
    }
}
