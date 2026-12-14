# Development

[mise](https://mise.jdx.dev) installs the toolchain and runs every task:

```bash
mise install
mise run check
```

`check` runs `lint` and `test`, as CI does. `mise tasks` lists the rest.

## Rebuilding the ephemeris file

`crates/lunario/data/de440.bin` holds the DE440 coefficients from July 1999 to
July 2061. To rebuild it, download the JPL kernel and cut it:

```bash
curl -O https://ssd.jpl.nasa.gov/ftp/eph/planets/bsp/de440s.bsp
mise run ephemeris de440s.bsp
```

[tools/ephemeris](../tools/ephemeris/src/main.rs) reads the kernel and documents
the file's layout.

## Working on the site

[site](../site) is a Svelte page that runs the crate in the browser through
WebAssembly. Build the crate first, and again after each change to `crates/`:

```bash
mise run wasm
mise run pdf
cd site
bun install
bun run dev
```

`mise run pdf` writes the almanacs the page offers for download. Without them the
page hides those links.

`bun run check` type-checks the page and `bun run build` writes `site/dist`. The
[site workflow](../.github/workflows/site.yml) runs both. A push to `master` that
changes the crates or the page also deploys it to
<https://opensource.rising.sh/lunario>.

## Adding to Google Calendar

The page asks Google for a token in the browser and writes the events itself.
There is no server, and the token is not stored.

- The OAuth client is `lunario`, in the Google Cloud project `teams-rising-sh`
  that the rising.sh apps share. Its ID is in
  [signin.ts](../site/src/signin.ts). It is public and has no use for a secret.
- It accepts `https://opensource.rising.sh` and `http://localhost:5173`, so test
  sign-in on the default port.
- The only scope is `calendar.app.created`: the page can write to calendars it
  created and no others. A broader scope puts the shared consent screen back into
  Google's review.
- That scope cannot list calendars, so the browser remembers the ID of the one it
  made for each place. Another browser makes a second calendar.
- [gcal.ts](../site/src/gcal.ts) gives each event an ID from its UID, so adding
  twice updates the events instead of duplicating them.

A change in what the page sends to Google also changes the
[privacy page](https://rising.sh/privacy/).

## Rebuilding the list of places

`site/public/places.txt` holds the cities a reader can pick. To rebuild it,
unpack two [GeoNames](https://www.geonames.org) files,
[cities15000](https://download.geonames.org/export/dump/cities15000.zip) and
[alternateNamesV2](https://download.geonames.org/export/dump/alternateNamesV2.zip),
in one folder and pass that folder:

```bash
cd site
bun run places FOLDER
```

[places.ts](../site/tools/places.ts) chooses the cities and documents the file's
columns.

## Data that gets revised

The crate computes every event and stores none, so a revision changes an input:

| Input | Where | Revised |
| --- | --- | --- |
| Leap seconds | `LEAP_SECONDS` in [time.rs](../crates/lunario/src/time.rs) | When [IERS Bulletin C](https://datacenter.iers.org/availableVersions.php?id=16) announces one. Bulletins come out in January and July. |
| Meteor showers | `entry` in [meteors.rs](../crates/lunario/src/meteors.rs) | Each year, in the IMO's [Meteor Shower Calendar](https://www.imo.net/resources/). |
| Planets and Moon | `data/de440.bin` | When JPL publishes a new ephemeris. |
| Stars | [star.rs](../crates/lunario/src/star.rs) | When a better catalogue covers these five bright stars. |
