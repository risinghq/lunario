//! The Moon's way through the shadow of the Earth.

use lunario::eclipses::{LunarEclipse, MoonBesideShadow};

use super::labels::Labels;
use super::{contacts, svg};

const WIDTH: f64 = 340.0;
const MARGIN: f64 = 16.0;
const UMBRA: &str = "#b4442e";
const PENUMBRA: &str = "#c9c9c9";

pub fn moon_in_shadow(eclipse: &LunarEclipse) -> String {
    let at = |instant| eclipse.moon_beside_shadow(instant);
    let contacts = contacts(eclipse);
    let maximum = at(eclipse.maximum);

    // The Moon at the first and the last contact is what reaches farthest.
    let reach = eclipse.penumbra_radius + 2.0 * maximum.radius;
    let scale = (WIDTH / 2.0 - MARGIN) / reach;
    let (top, bottom) = contacts.iter().map(|&(_, instant)| at(instant).north).fold(
        (eclipse.penumbra_radius, -eclipse.penumbra_radius),
        |(top, bottom), north| {
            (
                top.max(north + maximum.radius),
                bottom.min(north - maximum.radius),
            )
        },
    );
    let height = (top - bottom) * scale + 2.0 * MARGIN;
    // East is to the left, as in the sky with north up.
    let page =
        |[east, north]: [f64; 2]| [WIDTH / 2.0 - east * scale, MARGIN + (top - north) * scale];

    let circle = |centre: [f64; 2], radius: f64, style: &str| {
        let [x, y] = page(centre);
        format!(
            r#"<circle cx="{x:.2}" cy="{y:.2}" r="{:.2}" {style}/>"#,
            radius * scale
        )
    };
    let moon =
        |moon: MoonBesideShadow, style: &str| circle([moon.east, moon.north], moon.radius, style);
    let line = |ends: [[f64; 2]; 2], style: &str| {
        svg::path(&svg::lines(&[ends.map(page).to_vec()]), style)
    };

    let (north, east) = eclipse.ecliptic_tilt().sin_cos();
    let ends = [contacts[0], contacts[contacts.len() - 1]].map(|(_, instant)| {
        let moon = at(instant);
        [moon.east, moon.north]
    });
    let ecliptic = [
        [-reach * east, -reach * north],
        [reach * east, reach * north],
    ];
    let outlines: String = contacts
        .iter()
        .map(|&(_, instant)| {
            moon(
                at(instant),
                r##"fill="none" stroke="#333" stroke-width="0.6""##,
            )
        })
        .collect();
    let mut names = Labels::default();
    names.put(page([maximum.east, maximum.north]), 8.0, "#000", "Máximo");
    for &(name, instant) in &contacts {
        let moon = at(instant);
        names.put_if_free(page([moon.east, moon.north]), 8.0, "#000", name);
    }

    let body = [
        circle(
            [0.0; 2],
            eclipse.penumbra_radius,
            &format!(r#"fill="{PENUMBRA}""#),
        ),
        circle(
            [0.0; 2],
            eclipse.umbra_radius,
            &format!(r#"fill="{UMBRA}""#),
        ),
        line(
            ecliptic,
            r##"stroke="#333" stroke-width="0.6" stroke-dasharray="4 3""##,
        ),
        line(ends, r##"stroke="#333" stroke-width="0.6""##),
        moon(
            maximum,
            r##"fill="#fff" fill-opacity="0.75" stroke="#333" stroke-width="0.6""##,
        ),
        outlines,
        names.drawn,
        svg::label(
            page([0.97 * reach * east, 0.97 * reach * north]),
            8.0,
            "#000",
            "Eclíptica",
        ),
        compass(height),
    ]
    .concat();

    svg::document(WIDTH, height, &body)
}

fn compass(height: f64) -> String {
    [
        ([WIDTH / 2.0, MARGIN / 2.0], "N"),
        ([MARGIN / 2.0, height / 2.0], "E"),
        ([WIDTH / 2.0, height - MARGIN / 2.0], "S"),
        ([WIDTH - MARGIN / 2.0, height / 2.0], "O"),
    ]
    .map(|(at, name)| svg::label(at, 9.0, "#000", name))
    .concat()
}
