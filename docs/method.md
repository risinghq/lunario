# Method

Events are geocentric: they are what an observer at the centre of the Earth
sees. Zenith and nadir passages belong to a place. [Sightings](#sightings) tell
when a place can watch each of the others.

## Positions

[position.rs](../crates/lunario/src/position.rs) gives apparent right
ascension, declination and ecliptic longitude against the true equator and
equinox of date. It applies light time, aberration, and IAU 2006/2000A
precession and nutation. For the planets and stars it also bends light around
the Sun.

[star.rs](../crates/lunario/src/star.rs) holds the stars' coordinates, from van
Leeuwen's 2007 reduction of the Hipparcos data. It applies their proper motion
and parallax.

Distances join the two centres at one instant, without light time.

The ephemeris file is an extract that this project made from JPL's DE440. It
keeps JPL's coefficients for the bodies and years the calendar needs, rounded to
10 cm. The rounding moves a body by less than a meter on each axis.
[development.md](development.md) tells how to rebuild the file. The Earth follows
from the Earth-Moon barycentre and the Moon.

## Time

`Clock` in [time.rs](../crates/lunario/src/time.rs) sets the scale of dates and
hours:

| Clock | Hours |
| --- | --- |
| `Clock::Utc` | Civil time, from the published leap seconds. After 2017 it assumes no new one. |
| `Clock::DeltaT(s)` | Universal Time, `s` seconds behind Terrestrial Time. |

## Events

[calendar.rs](../crates/lunario/src/calendar.rs) lists a year's events in order,
and every output file reads that list.

| Event | Definition |
| --- | --- |
| Equinox, solstice | The Sun's apparent ecliptic longitude is 0°, 90°, 180° or 270°. |
| Perihelion, aphelion | The Earth's distance to the Sun is at its minimum or maximum. |
| Moon phase | The Moon's apparent ecliptic longitude is 0°, 90°, 180° or 270° past the Sun's. |
| Perigee, apogee | The Moon's distance is at a minimum or maximum. |
| Supermoon, micromoon | A full moon at least 90 % of the way from the nearest apogee to the nearest perigee, or the reverse (Espenak). |
| Zenith passage | The Sun's meridian transit nearest to the moment its declination equals the latitude. |
| Nadir passage | The same, for the opposite point of the Earth. |
| Conjunction | Two objects have the same apparent right ascension. With the Sun it is inferior when the planet is nearer than the Sun, and superior when it is farther. |
| Opposition | The planet's apparent right ascension is 12 h from the Sun's. |
| Greatest elongation | The angle between the Sun and Mercury or Venus is at a maximum. |
| Closest approach | The angle between two objects is at a minimum, and at most 10°. |

The Moon's apparent diameter uses a radius of 1737.4 km.

## Eclipses

[eclipses.rs](../crates/lunario/src/eclipses.rs) finds them.

| Term | Definition |
| --- | --- |
| Maximum, solar | The axis of the Moon's shadow passes closest to the Earth's centre. |
| Maximum, lunar | The Moon's centre passes closest to the axis of the Earth's shadow. |
| Gamma | The distance from the axis to the Earth's centre at a solar maximum, in equatorial radii of the Earth. North is positive. |
| Contacts | The penumbra or the umbra first and last touches its target, and first and last lies inside it. |
| Hybrid | The umbra reaches the ground at the maximum, but not at an end of its path. |
| Greatest eclipse | The place on the ground closest to the axis of the Moon's shadow, at the solar maximum. |
| Magnitude, solar | The part of the Sun's diameter that the Moon covers. In the total or annular stage, the Moon's apparent diameter over the Sun's. |
| Magnitude, lunar | The part of the Moon's diameter in the umbra, or in the penumbra. |
| Width of the path | The width of the umbra's path on the ground at the greatest eclipse, across the way the shadow moves. |
| Seen from a place | The part of the eclipse with the centre of the Sun or the Moon higher than 0.833° below the horizon, as at sunrise and moonrise. For the Moon, the umbra counts, or the penumbra when the Moon misses the umbra. |

Places are at sea level.

| Radius | Value |
| --- | --- |
| Sun | 696 000 km |
| Moon, for the penumbra | 0.2725076 equatorial radii of the Earth |
| Moon, for the umbra | 0.272281 equatorial radii of the Earth |
| Earth | WGS 84 ellipsoid |

Air darkens the edge of the Earth's shadow. The crate raises the edge by 87 km,
which Herald and Sinnott measured from crater timings ("Analysis of Lunar Crater
Timings, 1842–2011", *Journal of the British Astronomical Association*, 2014).
The shadow is as flattened as the Earth. The crate reports its radii along the
equator and measures contacts and magnitudes towards the Moon.

[eclipse_catalogue.rs](../crates/lunario/tests/eclipse_catalogue.rs) compares
all 270 eclipses from 2001 to 2060 with NASA's Five Millennium Catalogs. Every
kind matches, and every maximum is within 5 seconds. Gamma is within 0.0005. The
catalogue takes a round Earth and a lower layer of air, which changes the lunar
magnitudes by a known amount. After that correction they are within 0.002.

The greatest eclipse of each solar eclipse is compared too. Its magnitude is
within 0.0006, the width of its path within 3 km and its duration within 0.7 s.
Its place and the Sun's altitude agree with the whole degrees of the catalogue.

[eclipse_from_cities.rs](../crates/lunario/tests/eclipse_from_cities.rs)
compares the total eclipse of 29 March 2006 with NASA's tables for seven cities.
The contacts and the maximum are within 1.5 s, and the magnitudes within 0.001.
NASA's sunrise is about two minutes later than the crate's.

### Maps

[map.rs](../crates/lunario/src/eclipses/map.rs) computes what the maps show, and
[drawing](../crates/lunario/src/bin/lunario/pdf/drawing/mod.rs) draws it.

| Figure | Shows |
| --- | --- |
| Solar eclipse | The Earth from far above the greatest eclipse, with the zone that sees the eclipse. Lines join the places with the same greatest magnitude, and those with the maximum at the same time. Both lines stop where the maximum comes with the Sun down. |
| Path of the umbra | The ground between the two edges of the umbra, from sunrise to sunset, in one colour where the eclipse is total and another where it is annular. |
| Moon in the shadow | The Moon at each contact and at the maximum, with north up and east to the left. |
| Lunar eclipse | The places with the Moon on the horizon at each contact. The middle of the map is the longitude with the Moon overhead at the maximum. |

## Occultations

[occultations.rs](../crates/lunario/src/occultations.rs) finds when the Moon
hides a planet or a star.

| Term | Definition |
| --- | --- |
| Maximum | The line from the object through the Moon passes closest to the Earth's centre. |
| Span | Some place on the Earth has the object's centre behind the Moon. |
| Disappearance, reappearance | The Moon's edge crosses the object's centre, as a place sees it. |
| Visible | The object is higher than 0.567° below the horizon at one of the two, with the Sun's centre more than 0.833° below it. |

The Moon is a smooth ball with a radius of 0.2725076 equatorial radii of the
Earth. Its mountains and valleys move a real contact by some seconds.

[occultations.rs](../crates/lunario/tests/occultations.rs) compares the results
with three sources. For Regulus on 29 March 2026, the contacts in 12 British
cities are within 15 s of the British Astronomical Association's. For Antares in
2025, the first and last contacts of ten occultations are within 5 minutes of
in-the-sky.org's. In 2027 the Moon hides Antares at each of its 14 passes, and
Espenak's almanac lists 13 of those days.

## Meteor showers

[meteors.rs](../crates/lunario/src/meteors.rs) holds the showers that the
International Meteor Organization lists with 15 meteors per hour or more. Their
active days, radiants and rates come from its 2027 Meteor Shower Calendar.

| Term | Definition |
| --- | --- |
| Peak | The Sun's apparent ecliptic longitude, for the equinox of J2000, is the one the organization gives for the shower. |
| Rate | Meteors per hour under a dark sky with the radiant overhead (ZHR). |
| Night | The hours a place has the radiant above the horizon and the Sun's centre more than 0.833° below it, in the night closest to the peak. |

[meteor_showers.rs](../crates/lunario/tests/meteor_showers.rs) compares the
peaks with the 2026 and 2027 calendars. Every peak is on the printed day, and
within 15 minutes of the hour where the calendar prints one.

## Sightings

`Event::seen_from` in [sighting.rs](../crates/lunario/src/sighting.rs) gives the
hours a place can watch an event, the best moment, and where in the sky to look
then.

| Event | Hours | Best moment |
| --- | --- | --- |
| Eclipse | The part seen from the place. | The deepest moment it sees. |
| Occultation | From the disappearance to the reappearance. | The first of the two that is visible. |
| Meteor shower | The night. | The radiant is highest. |
| Others | The stretch closest to the event with every object more than 5° above the horizon and the Sun's centre more than 6° below it. | The lowest of the objects is highest. |

The last row searches one day to each side of the event. A stretch longer than a
day, which happens near the poles, is cut to 12 hours on each side. New moons,
seasons, perihelion, aphelion and conjunctions with the Sun have no sighting.

## Agreement with the 2026 calendar

[notes_2026.rs](../crates/lunario/tests/notes_2026.rs) compares the results with
the printed *Calendario Astronómico 2026*, which uses `Clock::DeltaT(73.8)`.

| Quantity | Tolerance |
| --- | --- |
| Sun, right ascension | 0.002 s |
| Sun, declination | 0.02″ |
| Sun, distance | 3 × 10⁻⁹ AU |
| Seasons, perihelion, aphelion, phases | 1 minute |
| Perigee and apogee | 2 minutes, 2 m |
| Sun's angle from the zenith or nadir | 2″ |
| Conjunctions, oppositions | 1 minute, 0.1 s of right ascension |
| Closest approaches, greatest elongations | 2 minutes |
| Angle between two objects | 0.01° |
| Eclipse maxima | 3 s |
| Eclipse contacts | 4 s |
| Radii of the Earth's shadow | 0.0005° |
| Place of the greatest eclipse | 0.005° of latitude, 0.015° of longitude |
| Sun's altitude and azimuth there | 0.1° |
| Width of the path and duration there | 3.5 km, 0.2 s |
| Start of a meteor shower's night in Lima | 18 minutes |

The printed calendar has wrong or missing rows among its conjunctions and
closest approaches. The test lists each one with its corrected value, which an
independent calculation with Skyfield confirms.

It also prints the maximum of the March 3 eclipse 3 minutes early, and the
umbral contacts of the August 12 eclipse in Terrestrial Time. The test corrects
both.

The printed calendar gives the angle from the zenith at the rounded minute. The
crate gives it at the transit, so its angles are smaller, by up to 6′.
