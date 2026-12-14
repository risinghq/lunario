# lunario

`lunario` computes a yearly astronomical calendar in Rust, for any year from
2000 to 2060. It finds the seasons, the Moon's phases, perigees and apogees,
supermoons, eclipses, the days the Sun passes overhead at a place, and when the
Moon, the planets and the bright stars meet in the sky. Positions come from
JPL's DE440 ephemeris, which is built into the crate, so it needs no download
and no network.

## Use

Print the seasons and the notable full moons of a year:

```console
$ cargo run --example year 2027
2027-03-20 20:25 UTC  March equinox
2027-06-21 14:11 UTC  June solstice
2027-09-23 06:02 UTC  September equinox
2027-12-22 02:42 UTC  December solstice
2027-01-22 12:17 UTC  Supermoon
2027-02-20 23:24 UTC  Supermoon
2027-06-19 00:44 UTC  Micromoon
2027-07-18 15:45 UTC  Micromoon
2027-08-17 07:29 UTC  Micromoon
```

[examples/year.rs](crates/lunario/examples/year.rs) is the whole program.

## What it computes

- The Sun at 0h of each day: right ascension, declination and distance.
- Equinoxes, solstices, perihelion and aphelion.
- The days the Sun passes closest to the zenith or nadir of a place.
- Moon phases, perigees and apogees, with the Moon's distance and apparent
  diameter.
- Supermoons and micromoons.
- Solar and lunar eclipses: their kind, their maximum, the contacts of the
  shadow, and whether a place sees them.
- Conjunctions and closest approaches between the Moon, the planets from Mercury
  to Saturn, and Aldebaran, Pollux, Regulus, Spica and Antares.
- Conjunctions with the Sun, oppositions, and the greatest elongations of
  Mercury and Venus.
- The peaks of the nine strongest meteor showers, and the hours a place can watch
  each one.
- The apparent position of the Sun, the Moon, the planets and those stars at
  any instant, and the angle between any two of them.

[docs/method.md](docs/method.md) defines each event.
[docs/development.md](docs/development.md) covers the checks and the ephemeris
file.

The method follows Vera Cervantes, Fabián Vásquez and Gonzales Quevedo,
*Revista de Investigación de Física* 29(1), 2026,
[doi:10.15381/rif.29i1.31971](https://doi.org/10.15381/rif.29i1.31971).
The meteor showers come from the International Meteor Organization's
[Meteor Shower Calendar](https://www.imo.net/files/meteor-shower/cal2027.pdf).
