# Output files

```bash
lunario 2027
lunario 2027 -o calendar.ics -o events.csv
```

Without `-o`, `lunario` writes `lunario-2027.pdf` to the current folder. With
it, the name's extension picks the format. Repeat `-o` to write several files in
one run. An existing file is replaced.

| Extension | Holds | Hours |
| --- | --- | --- |
| `.pdf` | The whole calendar in Spanish: tables by subject, maps of the eclipses, then every day of the year | UTC and Peru time |
| `.json` | The whole calendar as data | UTC |
| `.csv` | The list of events, described in Spanish | UTC and Peru time |
| `.ics` | What Lima sees, for a phone or a calendar app: each event it can watch, with where to look, and the days that are only a date | UTC, which the app shows in its own time zone |

Peru time is UTC−5 all year.

## CSV

```csv
fecha_ut,hora_ut,fecha_peru,hora_peru,fenomeno
2027-01-01,01:13,2026-12-31,20:13,Conjunción de la Luna con Spica
```

The file starts with a UTF-8 byte order mark, so Excel reads the accents.

## JSON

| Key | Holds |
| --- | --- |
| `year` | The year |
| `sun` | The Sun at 00:00 UTC of each day |
| `overhead` | For Iquitos, Trujillo, Lima, Cusco and Tacna, when the Sun passes closest to the zenith and the nadir |
| `events` | Every event of the year, in order |

Every event has `utc`, `kind` and `description`. Its kind adds the rest:

```json
{
  "utc": "2027-01-01T01:12:40Z",
  "kind": "conjunction",
  "description": "Conjunción de la Luna con Spica",
  "first": "moon",
  "second": "spica",
  "right_ascension": 201.65598,
  "offset": 2.782561
}
```

An eclipse lists under `cities` the five cities that see it, each with its own
hours:

```json
{
  "city": "Lima",
  "eclipse": ["2027-02-06T14:32:36Z", "2027-02-06T16:04:29Z"],
  "seen": ["2027-02-06T14:32:36Z", "2027-02-06T16:04:29Z"],
  "best": "2027-02-06T15:17:26Z",
  "magnitude": 0.0661,
  "altitude": 59.556373,
  "inside": null
}
```

`seen` is shorter than `eclipse` when the Sun or the Moon rises or sets
meanwhile. `magnitude` and `altitude` are those at `best`, the deepest moment
that the city sees. `inside` holds the hours of the total or annular stage. A
solar eclipse also has `greatest`, the place that sees the most of it. A lunar
eclipse has `zenith`, the place with the Moon overhead at the maximum.

An occultation has its `object`, and in `span` the hours it lasts over the whole
Earth. Its `cities` are those with the object above the horizon when it vanishes
or comes back, by day or by night:

```json
{
  "city": "Iquitos",
  "disappearance": {
    "utc": "2027-02-28T04:46:27Z",
    "altitude": 0.239245,
    "sun_altitude": -77.26937
  },
  "reappearance": {
    "utc": "2027-02-28T05:04:58Z",
    "altitude": 4.386266,
    "sun_altitude": -78.194919
  }
}
```

`visible_from_peru` is true when one of them sees it with the Sun down.

Angles are in degrees, right ascension included. The `offset` of a conjunction
is positive when the second object is north of the first. With the Sun, it is
positive when the planet is north. [method.md](method.md) defines the events.
