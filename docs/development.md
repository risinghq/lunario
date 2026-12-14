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
