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
cd site
bun install
bun run dev
```

`bun run check` type-checks the page and `bun run build` writes `site/dist`. The
[site workflow](../.github/workflows/site.yml) runs both. A push to `master` that
changes the crates or the page also deploys it to
<https://opensource.rising.sh/lunario>.

## Rebuilding the list of places

`site/public/places.tsv` holds the cities a reader can pick. To rebuild it,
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
