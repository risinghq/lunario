//! What to tell a reader at one place about an event: whether it can be seen,
//! when and where to look.

use crate::calendar::{Event, Phenomenon};
use crate::observer::Place;
use crate::sighting::Sighting;
use crate::time::{Clock, DateTime, Instant, Year};
use crate::{english, spanish};

/// Below this, in degrees, the object is at the horizon.
const LOW: f64 = 5.0;
/// Above this it is overhead.
const HIGH: f64 = 80.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    Spanish,
    English,
}

impl Language {
    pub fn title(self, event: &Event, year: &Year) -> String {
        match self {
            Self::Spanish => spanish::title(event, year),
            Self::English => english::title(event, year),
        }
    }
}

/// Who is reading. The crate has no time zones, so the caller reads the local
/// time.
#[derive(Clone, Copy)]
pub struct Reader<'a> {
    pub place: Place,
    /// The name of the place in the reader's language.
    pub name: &'a str,
    pub language: Language,
    pub local: &'a dyn Fn(Instant) -> DateTime,
}

impl Reader<'_> {
    /// The sentences that go with an event. `sighting` is what
    /// [`Event::seen_from`] returns for this place.
    pub fn advice(&self, event: &Event, sighting: Option<&Sighting>, clock: Clock) -> String {
        let name = self.name;
        let spanish = self.language == Language::Spanish;

        if matches!(event.phenomenon, Phenomenon::OverheadSun(_)) {
            return if spanish {
                format!(
                    "Ese día, al mediodía solar, el Sol pasa por encima de {name} y las cosas \
                     verticales no hacen sombra."
                )
            } else {
                format!(
                    "At solar noon that day the Sun passes straight over {name}, and upright \
                     things cast no shadow."
                )
            };
        }
        if event.phenomenon.is_date_only() {
            return if spanish {
                "Es una fecha del calendario: no hay nada especial que ver en el cielo.".to_owned()
            } else {
                "This is a date in the calendar, with nothing special to see in the sky.".to_owned()
            };
        }
        let Some(sighting) = sighting else {
            return if spanish {
                format!("No se ve desde {name}.")
            } else {
                format!("Not visible from {name}.")
            };
        };

        let when = self.hours(event, sighting);
        let best = (self.local)(sighting.best);
        let time = clock_time(best);
        let place_in_sky = self.where_to_look(sighting);
        let covered = self.covered(event, clock);

        if spanish {
            let article = if best.hour == 1 { "a la" } else { "a las" };
            format!(
                "Desde {name} se ve {when}. La mejor hora es {article} {time}, \
                 {place_in_sky}.{covered}"
            )
        } else {
            format!("Visible from {name} {when}. The best time is {time}, {place_in_sky}.{covered}")
        }
    }

    /// The hours a place sees it, with the date when they start on another day.
    fn hours(&self, event: &Event, sighting: &Sighting) -> String {
        let [start, end, maximum] =
            [sighting.span.start, sighting.span.end, event.instant].map(self.local);
        let date = ((start.month, start.day) != (maximum.month, maximum.day))
            .then(|| self.short_date(start));
        let (from, to) = (clock_time(start), clock_time(end));

        match (self.language, date) {
            (Language::Spanish, Some(date)) => format!("el {date} de {from} a {to}"),
            (Language::Spanish, None) => format!("de {from} a {to}"),
            (Language::English, Some(date)) => format!("on {date} from {from} to {to}"),
            (Language::English, None) => format!("from {from} to {to}"),
        }
    }

    fn short_date(&self, date: DateTime) -> String {
        let months = match self.language {
            Language::Spanish => [
                "ene", "feb", "mar", "abr", "may", "jun", "jul", "ago", "sept", "oct", "nov", "dic",
            ],
            Language::English => [
                "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
            ],
        };

        format!("{} {}", date.day, months[date.month as usize - 1])
    }

    fn where_to_look(&self, sighting: &Sighting) -> String {
        let altitude = sighting.altitude.to_degrees();
        let height = altitude.round();
        let eighth = (sighting.azimuth.to_degrees() / 45.0).round() as i64;
        let directions = match self.language {
            Language::Spanish => [
                "norte", "noreste", "este", "sureste", "sur", "suroeste", "oeste", "noroeste",
            ],
            Language::English => [
                "north",
                "northeast",
                "east",
                "southeast",
                "south",
                "southwest",
                "west",
                "northwest",
            ],
        };
        let direction = directions[eighth.rem_euclid(8) as usize];

        match self.language {
            Language::Spanish if altitude > HIGH => "casi sobre tu cabeza".to_owned(),
            Language::Spanish if altitude < LOW => {
                format!("muy cerca del horizonte, hacia el {direction}")
            }
            Language::Spanish => format!("a {height}° de altura, hacia el {direction}"),
            Language::English if altitude > HIGH => "almost straight up".to_owned(),
            Language::English if altitude < LOW => {
                format!("close to the horizon in the {direction}")
            }
            Language::English => format!("{height}° high in the {direction}"),
        }
    }

    /// How much of the Sun or the Moon an eclipse covers.
    fn covered(&self, event: &Event, clock: Clock) -> String {
        let (solar, view) = match event.phenomenon {
            Phenomenon::SolarEclipse(it) => (true, it.seen_from(self.place, clock)),
            Phenomenon::LunarEclipse(it) => (false, it.seen_from(self.place, clock)),
            _ => return String::new(),
        };
        let Some(part) = view.map(|view| view.magnitude).filter(|&part| part > 0.0) else {
            return String::new();
        };
        let share = format!("{:.0}%", part.min(1.0) * 100.0);

        match (self.language, solar) {
            (Language::Spanish, true) => format!(
                " La Luna tapa hasta el {share} del diámetro del Sol. Nunca mires el Sol sin \
                 lentes para eclipses."
            ),
            (Language::English, true) => format!(
                " The Moon covers up to {share} of the Sun's diameter. Never look at the Sun \
                 without eclipse glasses."
            ),
            (Language::Spanish, false) => {
                format!(" La sombra de la Tierra cubre hasta el {share} del diámetro de la Luna.")
            }
            (Language::English, false) => {
                format!(" The Earth's shadow covers up to {share} of the Moon's diameter.")
            }
        }
    }
}

fn clock_time(time: DateTime) -> String {
    format!("{}:{:02}", time.hour, time.minute)
}
