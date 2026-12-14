//! Print the seasons and supermoons of a year: `cargo run --example year 2027`.

use lunario::{Clock, Instant, Year, moon, sun};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let number = std::env::args().nth(1).ok_or("give a year")?.parse()?;
    let year = Year::new(number, Clock::Utc)?;
    let seasons = sun::seasons(&year);
    let show = |name: &str, instant: Instant| {
        // Half a minute more, so that cutting the seconds rounds to the minute.
        let at = year.clock().date_time(instant.plus(30.0));
        println!(
            "{}-{:02}-{:02} {:02}:{:02} UTC  {name}",
            at.year, at.month, at.day, at.hour, at.minute
        );
    };

    show("March equinox", seasons.march_equinox);
    show("June solstice", seasons.june_solstice);
    show("September equinox", seasons.september_equinox);
    show("December solstice", seasons.december_solstice);
    for moon in moon::notable_full_moons(&year) {
        let name = match moon.near {
            moon::ApsisKind::Perigee => "Supermoon",
            moon::ApsisKind::Apogee => "Micromoon",
        };
        show(name, moon.full_moon.instant);
    }
    Ok(())
}
