# lunario

`lunario` writes the astronomical calendar of any year from 2000 to 2060: the
seasons, the Moon's phases, eclipses, meteor showers, and when the Moon, the
planets and the bright stars meet in the sky. It makes a PDF in Spanish for
readers in Peru, and JSON, CSV and iCalendar files. It is a command and a Rust
library. JPL's DE440 ephemeris and the fonts are built in, so it needs no
download and no network.

The [site](https://opensource.rising.sh/lunario) shows the calendar of any city,
in Spanish or English, on a globe, a map of the solar system and a year view.
Google Calendar, Apple Calendar and Outlook can subscribe to the dates of a
city. The site also saves them as iCalendar and offers the PDF of 2026 to 2030.

## Install

```bash
cargo install --git https://github.com/risinghq/lunario lunario
```

## Use

```bash
lunario 2027
lunario 2027 -o calendar.ics -o events.csv -o calendar.json
```

The first command writes `lunario-2027.pdf`. The second picks each format from
the file's extension. [docs/output.md](docs/output.md) describes the files.

As a library, without the command's dependencies:

```toml
[dependencies]
lunario = { git = "https://github.com/risinghq/lunario", default-features = false }
```

```rust
use lunario::{Clock, Year, calendar, spanish};

let year = Year::new(2027, Clock::Utc)?;
for event in calendar::events(&year) {
    let at = year.clock().date_time(event.instant);
    println!("{}/{} {}", at.day, at.month, spanish::describe(&event, &year));
}
```

## What it computes

- The Sun at 0h of each day: right ascension, declination and distance.
- Equinoxes, solstices, perihelion and aphelion.
- The days the Sun passes closest to the zenith or nadir of a place.
- Moon phases, perigees and apogees, with the Moon's distance and apparent
  diameter.
- Supermoons and micromoons.
- Solar and lunar eclipses: their kind, their maximum, the contacts of the
  shadow, the hours a place sees them, and maps of where they are seen.
- Conjunctions between the Moon, the planets from Mercury to Neptune, and
  Aldebaran, Pollux, Regulus, Spica and Antares.
- Occultations: when the Moon hides a planet or one of those stars, and when a
  place sees it vanish and come back.
- Closest approaches between the Moon and the planets.
- Conjunctions with the Sun, oppositions, and the greatest elongations of
  Mercury and Venus.
- The peaks of the nine strongest meteor showers, and the hours a place can watch
  each one.
- For any place on Earth, the hours it can watch an event and where to look.
- The apparent position of the Sun, the Moon, the planets and those stars at
  any instant, and the angle between any two of them.

The library names each event in Spanish and in English.

## More

- [docs/output.md](docs/output.md): the files the command writes.
- [docs/method.md](docs/method.md): how each event is defined, and how the
  results were checked.
- [docs/development.md](docs/development.md): the checks, the site and the data
  files.

The method follows Vera Cervantes, Fabián Vásquez and Gonzales Quevedo,
*Revista de Investigación de Física* 29(1), 2026,
[doi:10.15381/rif.29i1.31971](https://doi.org/10.15381/rif.29i1.31971).
The meteor showers come from the International Meteor Organization's
[Meteor Shower Calendar](https://www.imo.net/files/meteor-shower/cal2027.pdf).
The coasts on the maps come from [Natural Earth](https://www.naturalearthdata.com).
