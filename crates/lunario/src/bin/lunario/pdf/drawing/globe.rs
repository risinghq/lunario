//! Where a solar eclipse is seen: the Earth from far above the place of the
//! greatest eclipse.

use lunario::eclipses::{Path, PathPoint, SolarEclipse, Standing};
use lunario::{Place, Year};
use tidemap::clip;
use tidemap::coast::{self, Part, Resolution, UNIT};

use super::field::{Line, Sheet};
use super::labels::Labels;
use super::svg::{self, FAINT, LAND, SEA};
use crate::pdf::data::minute;

const RADIUS: f64 = 140.0;
const MARGIN: f64 = 14.0;
const SIZE: f64 = 2.0 * (RADIUS + MARGIN);
const SAMPLES: usize = 240;
const HALF_HOUR: f64 = 1_800.0;

const SEEN: &str = "#67d3e0";
const MAGNITUDE: &str = "#0e7490";
const TIME: &str = "#15803d";
const ANNULAR: &str = "#dc2626";
const TOTAL: &str = "#1d4ed8";

pub fn solar_map(year: &Year, eclipse: &SolarEclipse) -> String {
    let clock = year.clock();
    let greatest = eclipse.nearest_place(eclipse.maximum, clock);
    let globe = Globe::above(greatest);

    let footprint = eclipse.footprint(clock);
    let side = 1.0 + 4.0 / SAMPLES as f64;
    let sheet = Sheet::new([-side, side], [-side, side], [SAMPLES, SAMPLES]);
    let standings = sheet.sample(|point| footprint.at(globe.place(point)));
    let region = |value: fn(&Standing) -> f64| {
        svg::rings(&on_page(sheet.region(standings.iter().map(value))))
    };
    let seen = region(|standing| standing.seen);
    let with_maximum = region(maximum_seen);

    let mut labels = Labels::default();
    labels.avoid(page([0.0, 0.0]));
    for (name, instant) in [
        ("P1", eclipse.penumbra.touching.start),
        ("P4", eclipse.penumbra.touching.end),
    ] {
        if let Some(at) = globe.point(eclipse.nearest_place(instant, clock)) {
            labels.put(page(at), 8.0, "#000", name);
        }
    }

    // The longest part of each line that the reader can see carries its label.
    let mut labelled = |lines: Vec<Line>, text: &str, colour: &str, along: f64| {
        let visible = |point: &[f64; 2]| {
            point[0].hypot(point[1]) < 0.97
                && maximum_seen(&footprint.at(globe.place(*point))) > 0.02
        };
        let longest = lines
            .iter()
            .map(|line| line.iter().copied().filter(visible).map(page).collect())
            .max_by_key(Line::len)
            .filter(|line| line.len() > 8);
        if let Some(line) = longest {
            labels.put_along(&line, along, 6.5, colour, text);
        }

        svg::path(
            &svg::lines(&on_page(lines)),
            &format!(r#"stroke="{colour}" stroke-width="0.6" fill="none""#),
        )
    };
    let mut curves = String::new();
    for level in [0.2, 0.4, 0.6, 0.8] {
        let lines = sheet.lines(standings.iter().map(|standing| standing.magnitude), level);
        curves += &labelled(lines, &format!("{level:.2}"), MAGNITUDE, 0.5);
    }
    for instant in half_hours(year, eclipse) {
        let late = standings
            .iter()
            .map(|standing| standing.maximum.0 - instant.0);
        curves += &labelled(sheet.lines(late, 0.0), &minute(year, instant), TIME, 0.2);
    }

    let disc = format!(r#"cx="{0}" cy="{0}" r="{RADIUS}""#, SIZE / 2.0);
    let body = [
        format!(r#"<defs><clipPath id="disc"><circle {disc}/></clipPath><clipPath id="maximum"><path d="{with_maximum}" clip-rule="evenodd"/></clipPath></defs>"#),
        format!(r#"<circle {disc} fill="{SEA}"/><g clip-path="url(#disc)">"#),
        svg::path(&globe.land(), &format!(r#"fill="{LAND}" fill-rule="evenodd""#)),
        svg::path(
            &svg::lines(&globe.graticule()),
            r##"stroke="#b9c0c6" stroke-width="0.3" fill="none""##,
        ),
        svg::path(
            &seen,
            &format!(r#"fill="{SEEN}" fill-opacity="0.35" fill-rule="evenodd" stroke="{MAGNITUDE}" stroke-width="0.9""#),
        ),
        format!(r#"<g clip-path="url(#maximum)">{curves}</g>"#),
        umbra(&globe, &eclipse.path(clock)),
        "</g>".to_owned(),
        format!(r#"<circle {disc} fill="none" stroke="{FAINT}" stroke-width="0.6"/>"#),
        labels.drawn,
        svg::asterisk(page([0.0, 0.0])),
        compass(),
    ]
    .concat();

    svg::document(SIZE, SIZE, &body)
}

/// Positive where the maximum comes with the Sun up and the discs touching.
fn maximum_seen(standing: &Standing) -> f64 {
    standing.magnitude.min(standing.sun_up)
}

/// Every half hour of the clock while the penumbra touches the Earth.
fn half_hours(year: &Year, eclipse: &SolarEclipse) -> Vec<lunario::Instant> {
    let touching = eclipse.penumbra.touching;
    let start = year.clock().date_time(touching.start);
    let past = f64::from(start.minute % 30) * 60.0 + start.second;

    (1..)
        .map(|count| touching.start.plus(f64::from(count) * HALF_HOUR - past))
        .take_while(|instant| instant.0 < touching.end.0)
        .collect()
}

/// The path of the umbra, filled between its edges and with a line along its
/// middle, which shows even where the path is narrower than the line. The middle
/// also stands in for an edge that misses the Earth.
fn umbra(globe: &Globe, path: &Path) -> String {
    let edge = |side: usize| {
        let edge = &path.edges[side];
        parts(globe, if edge.is_empty() { &path.middle } else { edge })
    };
    let bands = edge(0)
        .into_iter()
        .zip(edge(1))
        .map(|((colour, left), (_, right))| {
            let outline = left.into_iter().chain(right.into_iter().rev()).collect();
            svg::path(
                &svg::rings(&[outline]),
                &format!(r#"fill="{colour}" fill-opacity="0.55""#),
            )
        });
    let middles = parts(globe, &path.middle)
        .into_iter()
        .map(|(colour, line)| {
            svg::path(
                &svg::lines(&[line]),
                &format!(r#"stroke="{colour}" stroke-width="0.8" fill="none""#),
            )
        });

    bands.chain(middles).collect()
}

/// The total and the annular parts of a line of the path, on the page, each with
/// its colour.
fn parts(globe: &Globe, line: &[PathPoint]) -> Vec<(&'static str, Line)> {
    line.chunk_by(|a, b| a.total == b.total)
        .map(|part| {
            let colour = if part[0].total { TOTAL } else { ANNULAR };
            let points = part.iter().filter_map(|point| globe.point(point.place));

            (colour, points.map(page).collect())
        })
        .collect()
}

fn compass() -> String {
    let (middle, far) = (SIZE / 2.0, SIZE - MARGIN / 2.0);

    [
        ([middle, MARGIN / 2.0], "N"),
        ([far, middle], "E"),
        ([middle, far], "S"),
        ([MARGIN / 2.0, middle], "O"),
    ]
    .map(|(at, name)| svg::label(at, 9.0, "#000", name))
    .concat()
}

/// From the globe, with a radius of one and north up, to the page.
fn page([x, y]: [f64; 2]) -> [f64; 2] {
    [SIZE / 2.0 + RADIUS * x, SIZE / 2.0 - RADIUS * y]
}

fn on_page(lines: Vec<Line>) -> Vec<Line> {
    lines
        .into_iter()
        .map(|line| line.into_iter().map(page).collect())
        .collect()
}

/// The half of the Earth around a place, without perspective.
struct Globe {
    centre: Place,
}

impl Globe {
    fn above(centre: Place) -> Self {
        Self { centre }
    }

    /// To the east, to the north and towards the viewer.
    fn turned(&self, place: Place) -> [f64; 3] {
        let (sine, cosine) = place.latitude.sin_cos();
        let (centre_sine, centre_cosine) = self.centre.latitude.sin_cos();
        let (east, along) = (place.longitude - self.centre.longitude).sin_cos();

        [
            cosine * east,
            centre_cosine * sine - centre_sine * cosine * along,
            centre_sine * sine + centre_cosine * cosine * along,
        ]
    }

    /// Where a place is drawn, unless it lies on the far side.
    fn point(&self, place: Place) -> Option<[f64; 2]> {
        let [x, y, towards] = self.turned(place);

        (towards > 0.0).then_some([x, y])
    }

    /// The place drawn at a point. A point off the globe takes the nearest place
    /// on its edge, which lets lines run past the edge.
    fn place(&self, [x, y]: [f64; 2]) -> Place {
        let off = x.hypot(y).max(1.0);
        let (x, y) = (x / off, y / off);
        let towards = (1.0 - x * x - y * y).max(0.0).sqrt();
        let (sine, cosine) = self.centre.latitude.sin_cos();

        Place {
            latitude: (y * cosine + towards * sine).clamp(-1.0, 1.0).asin(),
            longitude: self.centre.longitude + x.atan2(towards * cosine - y * sine),
        }
    }

    /// Path data of the land, to fill with the even-odd rule.
    fn land(&self) -> String {
        let land = &coast::embedded(Resolution::Coarse).land;
        let mut rings: Vec<Line> = land.iter().filter_map(|ring| self.ring(ring)).collect();

        // The rings tell sea from land by counting from the far side of the globe.
        // When land lies there, the whole disc is one ring more.
        let far = [
            self.centre.longitude.to_degrees() + 180.0,
            -self.centre.latitude.to_degrees(),
        ];
        let far = [(far[0] + 180.0).rem_euclid(360.0) - 180.0, far[1]];
        let around = land
            .iter()
            .filter(|ring| clip::contains(&in_degrees(ring), far))
            .count();
        if around % 2 == 1 {
            rings.push(arc([1.0, 0.0], std::f64::consts::TAU));
        }

        svg::rings(&on_page(rings))
    }

    /// A ring with its hidden points moved straight out to the edge of the globe.
    /// Nothing of it is drawn when it is all hidden, unless it goes around the far
    /// side.
    fn ring(&self, ring: &Part) -> Option<Line> {
        let mut drawn: Line = Vec::new();
        let mut last_hidden: Option<[f64; 2]> = None;

        for [longitude, latitude] in in_degrees(ring) {
            let [x, y, towards] = self.turned(Place {
                latitude: latitude.to_radians(),
                longitude: longitude.to_radians(),
            });
            if towards >= 0.0 {
                last_hidden = None;
                let near = |&[a, b]: &[f64; 2]| (a - x).hypot(b - y) * RADIUS < 0.3;
                if !drawn.last().is_some_and(near) {
                    drawn.push([x, y]);
                }
                continue;
            }

            let off = x.hypot(y).max(f64::MIN_POSITIVE);
            let edge = [x / off, y / off];
            if let Some([a, b]) = last_hidden {
                let sweep = f64::atan2(a * edge[1] - b * edge[0], a * edge[0] + b * edge[1]);
                if sweep.abs() < 0.02 {
                    continue;
                }
                drawn.extend(arc([a, b], sweep));
            } else {
                drawn.push(edge);
            }
            last_hidden = Some(edge);
        }

        (drawn.len() > 2).then_some(drawn)
    }

    /// Meridians and parallels every 30°, cut at the edge of the globe.
    fn graticule(&self) -> Vec<Line> {
        let line = |place: &dyn Fn(f64) -> [f64; 2], from: i32, to: i32| {
            let points: Vec<_> = (from..=to)
                .step_by(2)
                .map(|degree| {
                    let [longitude, latitude] = place(f64::from(degree));
                    self.point(Place {
                        latitude: latitude.to_radians(),
                        longitude: longitude.to_radians(),
                    })
                })
                .collect();
            points
                .split(Option::is_none)
                .map(|part| part.iter().flatten().copied().map(page).collect::<Line>())
                .filter(|part| part.len() > 1)
                .collect::<Vec<_>>()
        };
        let meridians = (-180..180)
            .step_by(30)
            .flat_map(|longitude| line(&|at| [f64::from(longitude), at], -90, 90));
        let parallels = (-60..=60)
            .step_by(30)
            .flat_map(|latitude| line(&|at| [at, f64::from(latitude)], -180, 180));

        meridians.chain(parallels).collect()
    }
}

fn in_degrees(ring: &Part) -> Line {
    ring.iter()
        .map(|point| point.map(|value| f64::from(value) * UNIT))
        .collect()
}

/// Points along the edge of the globe, after `start` and up to the whole sweep.
fn arc([x, y]: [f64; 2], sweep: f64) -> Line {
    let count = (sweep.abs() / 0.05).ceil().max(1.0);

    (1..=count as u32)
        .map(|i| {
            let (sine, cosine) = (sweep * f64::from(i) / count).sin_cos();
            [x * cosine - y * sine, x * sine + y * cosine]
        })
        .collect()
}
