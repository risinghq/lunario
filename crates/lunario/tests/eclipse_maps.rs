//! What the eclipse maps are drawn from, against what single places see.

use lunario::eclipses::{self, LunarEclipse, SolarEclipse};
use lunario::{Clock, Place, Year, peru};

const UT: Clock = Clock::DeltaT(64.9);

/// The total eclipse of 29 March 2006.
fn solar() -> SolarEclipse {
    eclipses::solar(&Year::new(2006, UT).unwrap()).swap_remove(0)
}

fn lunar(year: i32) -> Vec<LunarEclipse> {
    eclipses::lunar(&Year::new(year, Clock::Utc).unwrap())
}

/// Angle between two places from the Earth's centre, without its flattening.
fn apart(a: Place, b: Place) -> f64 {
    let along = (a.longitude - b.longitude).cos();

    (a.latitude.sin() * b.latitude.sin() + a.latitude.cos() * b.latitude.cos() * along).acos()
}

#[test]
fn the_footprint_agrees_with_each_city() {
    let eclipse = solar();
    let footprint = eclipse.footprint(UT);

    for row in include_str!("data/eclipse_2006_cities.csv").lines().skip(1) {
        let fields: Vec<_> = row.split(',').collect();
        let number = |column: usize| fields[column].parse::<f64>().unwrap().to_radians();
        let place = Place {
            latitude: number(1),
            longitude: number(2),
        };
        let view = eclipse.seen_from(place, UT).unwrap();
        let standing = footprint.at(place);

        assert!(standing.seen > 0.0 && standing.sun_up > 0.0, "{row}");
        let late = standing.maximum.0 - view.best.0;
        assert!(late.abs() < 20.0, "{row}: {late} s");
        // Inside the path the view gives the ratio of the two diameters instead.
        if view.inside.is_none() {
            let more = standing.magnitude - view.magnitude;
            assert!(more.abs() < 0.001, "{row}: {more}");
        }
    }

    let lima = footprint.at(peru::LIMA.place);
    assert!(lima.seen < 0.0);
}

/// The Moon barely covers the Sun at the edge of the path.
#[test]
fn the_eclipse_stops_being_total_at_the_edges_of_the_path() {
    let eclipse = solar();
    let footprint = eclipse.footprint(UT);
    let path = eclipse.path(UT);

    for line in [&path.middle, &path.edges[0], &path.edges[1]] {
        assert!(line.len() > 100 && line.iter().all(|point| point.total));
        // It runs from where the Sun rises to where it sets.
        for end in [line[0], line[line.len() - 1]] {
            let up = footprint.at(end.place).sun_up.to_degrees();
            assert!(up.abs() < 1.5, "{end:?}: {up}");
        }
    }
    // The footprint samples every two minutes, which rounds off the sharp peak
    // of the magnitude near the path.
    for edge in path.edges.iter().flatten() {
        let off = footprint.at(edge.place).magnitude - 1.0;
        assert!(off.abs() < 0.003, "{edge:?}: {off}");
    }
}

#[test]
fn the_moon_touches_the_shadow_at_the_contacts() {
    for eclipse in lunar(2026) {
        let umbra = eclipse.umbra.unwrap();
        for (contacts, shadow) in [
            (eclipse.penumbra, eclipse.penumbra_radius),
            (umbra, eclipse.umbra_radius),
        ] {
            for instant in [contacts.touching.start, contacts.touching.end] {
                let moon = eclipse.moon_beside_shadow(instant);
                let gap = moon.east.hypot(moon.north) - moon.radius - shadow;
                // The shadow's radius is the one at the maximum, hours away.
                assert!(gap.to_degrees().abs() < 0.005, "{}", gap.to_degrees());
            }
        }
        let start = eclipse.moon_beside_shadow(eclipse.penumbra.touching.start);
        assert!(start.east < 0.0, "the Moon enters the shadow from the west");
    }
}

/// A city where the Moon rises or sets during the eclipse is on its horizon then.
#[test]
fn the_horizon_passes_through_a_city_as_the_moon_sets() {
    let mut cut = 0;

    for eclipse in (2020..2030).flat_map(lunar) {
        for city in &peru::CITIES {
            let Some(view) = eclipse.seen_from(city.place, Clock::Utc) else {
                continue;
            };
            for (seen, whole) in [
                (view.seen.start, view.eclipse.start),
                (view.seen.end, view.eclipse.end),
            ] {
                if seen == whole {
                    continue;
                }
                cut += 1;
                let horizon = eclipse.horizon(seen, Clock::Utc);
                let off = apart(city.place, horizon.zenith) - horizon.radius;
                assert!(off.to_degrees().abs() < 0.25, "{}", off.to_degrees());
            }
        }
    }
    assert!(cut > 0);
}
