# Method

Every event is geocentric: it is what an observer at the centre of the Earth
sees.

## Positions

[position.rs](../crates/lunario/src/position.rs) gives apparent right
ascension, declination and ecliptic longitude against the true equator and
equinox of date. It applies light time, aberration, and IAU 2006/2000A
precession and nutation. For the planets it also bends light around the Sun.

Distances join the two centres at one instant, without light time.

The ephemeris is JPL DE440. The Earth follows from the Earth-Moon barycentre
and the Moon.

## Time

`Clock` in [time.rs](../crates/lunario/src/time.rs) sets the scale of dates and
hours:

| Clock | Hours |
| --- | --- |
| `Clock::Utc` | Civil time, from the published leap seconds. After 2017 it assumes no new one. |
| `Clock::DeltaT(s)` | Universal Time, `s` seconds behind Terrestrial Time. |

## Events

| Event | Definition |
| --- | --- |
| Equinox, solstice | The Sun's apparent ecliptic longitude is 0°, 90°, 180° or 270°. |
| Perihelion, aphelion | The Earth's distance to the Sun is at its minimum or maximum. |
| Moon phase | The Moon's apparent ecliptic longitude is 0°, 90°, 180° or 270° past the Sun's. |
| Perigee, apogee | The Moon's distance is at a minimum or maximum. |
| Supermoon, micromoon | A full moon at least 90 % of the way from the nearest apogee to the nearest perigee, or the reverse (Espenak). |
| Zenith passage | The Sun's meridian transit nearest to the moment its declination equals the latitude. |
| Nadir passage | The same, for the opposite point of the Earth. |

The Moon's apparent diameter uses a radius of 1737.4 km.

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

The printed calendar gives the angle from the zenith at the rounded minute. The
crate gives it at the transit, so its angles are smaller, by up to 6′.
