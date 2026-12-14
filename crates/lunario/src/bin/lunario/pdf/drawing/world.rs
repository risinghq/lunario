//! Where a lunar eclipse is seen: the whole Earth, darker where the Moon is
//! below the horizon at more of the contacts.

use lunario::Year;
use lunario::eclipses::{Horizon, LunarEclipse};
use tidemap::coast::{self, Resolution, UNIT};

use super::contacts;
use super::field::{Line, Sheet};
use super::labels::Labels;
use super::svg::{self, FAINT, HIGHLIGHT, LAND};

const SCALE: f64 = 1.25;
const LEFT: f64 = 24.0;
const TOP: f64 = 6.0;
const WIDTH: f64 = 360.0 * SCALE;
const HEIGHT: f64 = 180.0 * SCALE;

pub fn lunar_map(year: &Year, eclipse: &LunarEclipse) -> String {
    let horizon = |instant| eclipse.horizon(instant, year.clock());
    let zenith = horizon(eclipse.maximum).zenith;
    let world = World {
        middle: zenith.longitude.to_degrees(),
    };

    let contacts = contacts(eclipse);
    let opacity = 1.0 - 0.3_f64.powf(1.0 / contacts.len() as f64);
    let (mut shades, mut names) = (String::new(), Labels::default());
    for (name, instant) in contacts {
        let horizon = horizon(instant);
        shades += &svg::path(
            &svg::rings(&world.below(&horizon)),
            &format!(
                r##"fill="#1f2937" fill-opacity="{opacity:.3}" fill-rule="evenodd" stroke="{HIGHLIGHT}" stroke-width="0.6""##
            ),
        );
        for line in world.beside_equator(&horizon) {
            names.put_along(&line, 0.75, 7.5, HIGHLIGHT, name);
        }
    }

    let zones: String = [
        (0.0, ["Eclipse visible", ""]),
        (-90.0, ["Visible a la", "salida de la Luna"]),
        (90.0, ["Visible a la", "puesta de la Luna"]),
        (-180.0, ["El eclipse", "no es visible"]),
        (180.0, ["El eclipse", "no es visible"]),
    ]
    .iter()
    .flat_map(|&(east, text)| {
        // The names at both ends stay inside the frame.
        let [x, y] = spot([f64::clamp(east, -156.0, 156.0), 33.0]);
        text.into_iter()
            .zip([0.0, 9.0])
            .map(move |(line, down)| svg::label([x, y + down], 8.0, "#000", line))
    })
    .collect();

    let frame = format!(r#"x="{LEFT}" y="{TOP}" width="{WIDTH}" height="{HEIGHT}""#);
    let body = [
        format!(r#"<defs><clipPath id="frame"><rect {frame}/></clipPath></defs>"#),
        format!(r##"<rect {frame} fill="#fff"/><g clip-path="url(#frame)">"##),
        svg::path(
            &svg::rings(&world.land()),
            &format!(r#"fill="{LAND}" fill-rule="evenodd""#),
        ),
        shades,
        "</g>".to_owned(),
        format!(r#"<rect {frame} fill="none" stroke="{FAINT}" stroke-width="0.6"/>"#),
        names.drawn,
        zones,
        svg::asterisk(spot([0.0, zenith.latitude.to_degrees()])),
        world.scales(),
    ]
    .concat();

    svg::document(LEFT + WIDTH + 12.0, TOP + HEIGHT + 24.0, &body)
}

/// The world on a plain grid of degrees.
struct World {
    /// Longitude at the middle of the map.
    middle: f64,
}

impl World {
    /// The places that have the Moon below the horizon.
    fn below(&self, horizon: &Horizon) -> Vec<Line> {
        let (sine, cosine) = horizon.zenith.latitude.sin_cos();
        // Past the poles the formula goes on smoothly, so the region reaches the
        // frame on every side.
        let sheet = Sheet::new([-184.0, 184.0], [-94.0, 94.0], [184, 94]);
        let values = sheet.sample(|[east, latitude]| {
            let latitude = latitude.to_radians();
            let from_zenith = (self.middle + east).to_radians() - horizon.zenith.longitude;
            let height = sine * latitude.sin() + cosine * latitude.cos() * from_zenith.cos();

            horizon.radius.cos() - height
        });

        sheet
            .region(values.into_iter())
            .into_iter()
            .map(|ring| ring.into_iter().map(spot).collect())
            .collect()
    }

    /// The horizon to the west and to the east of the zenith, from 45° S to 15° N.
    /// The equator is at three quarters of each line, and the names of the zones
    /// lie farther north.
    fn beside_equator(&self, horizon: &Horizon) -> [Line; 2] {
        let (sine, cosine) = horizon.zenith.latitude.sin_cos();

        [-1.0, 1.0].map(|side| {
            (-45..=15)
                .map(|latitude| {
                    let latitude = f64::from(latitude);
                    let (up, along) = latitude.to_radians().sin_cos();
                    let away = (horizon.radius.cos() - sine * up) / (cosine * along);
                    let east = horizon.zenith.longitude + side * away.acos();

                    spot([wrapped(east.to_degrees() - self.middle), latitude])
                })
                .collect()
        })
    }

    fn land(&self) -> Vec<Line> {
        let around = [-360.0, 0.0, 360.0];

        coast::embedded(Resolution::Coarse)
            .land
            .iter()
            .flat_map(|ring| around.map(|turn| (ring, turn)))
            .filter_map(|(ring, turn)| {
                let mut drawn: Line = Vec::new();
                for [longitude, latitude] in ring {
                    let [x, y] = spot([
                        f64::from(*longitude) * UNIT + turn - self.middle,
                        f64::from(*latitude) * UNIT,
                    ]);
                    let near = |&[a, b]: &[f64; 2]| (a - x).hypot(b - y) < 0.3;
                    if !drawn.last().is_some_and(near) {
                        drawn.push([x, y]);
                    }
                }
                let inside = drawn
                    .iter()
                    .any(|&[x, _]| (LEFT..=LEFT + WIDTH).contains(&x));
                (inside && drawn.len() > 2).then_some(drawn)
            })
            .collect()
    }

    fn scales(&self) -> String {
        let bottom = TOP + HEIGHT;
        let longitudes = (-180..180).step_by(30).map(|longitude| {
            let [x, _] = spot([wrapped(f64::from(longitude) - self.middle), 0.0]);
            let name = angle(longitude, "E", "O");
            svg::label([x, bottom + 7.0], 7.0, "#000", &name)
        });
        let latitudes = (-60..=60).step_by(30).map(|latitude| {
            let [_, y] = spot([0.0, f64::from(latitude)]);
            svg::label([LEFT - 11.0, y], 7.0, "#000", &angle(latitude, "N", "S"))
        });

        longitudes
            .chain(latitudes)
            .chain([svg::label(
                [LEFT + WIDTH / 2.0, bottom + 18.0],
                8.0,
                "#000",
                "Longitud",
            )])
            .collect()
    }
}

fn angle(degrees: i32, positive: &str, negative: &str) -> String {
    let side = match degrees {
        0 | -180 => "",
        1.. => positive,
        _ => negative,
    };

    format!("{}°{side}", degrees.abs())
}

/// Degrees from the middle of the map, to the page.
fn spot([east, north]: [f64; 2]) -> [f64; 2] {
    [LEFT + (180.0 + east) * SCALE, TOP + (90.0 - north) * SCALE]
}

fn wrapped(east: f64) -> f64 {
    (east + 180.0).rem_euclid(360.0) - 180.0
}
