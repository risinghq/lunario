//! The few SVG elements the figures use.

use super::field::Line;

pub const FAINT: &str = "#8a8a8a";
pub const LAND: &str = "#d8d3c6";
pub const SEA: &str = "#f3f6f8";
pub const HIGHLIGHT: &str = "#c2410c";

/// A document whose unit is one point of the page.
pub fn document(width: f64, height: f64, body: &str) -> String {
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}pt" height="{height}pt" viewBox="0 0 {width} {height}" font-family="Libertinus Serif">{body}</svg>"#
    )
}

/// The path data of several lines.
pub fn lines(lines: &[Line]) -> String {
    lines.iter().map(|line| points(line)).collect()
}

/// The path data of several closed rings.
pub fn rings(rings: &[Line]) -> String {
    rings
        .iter()
        .map(|ring| format!("{}Z", points(ring)))
        .collect()
}

fn points(line: &[[f64; 2]]) -> String {
    line.iter()
        .zip(std::iter::once("M").chain(std::iter::repeat("L")))
        .map(|([x, y], command)| format!("{command}{x:.2} {y:.2}"))
        .collect()
}

pub fn path(data: &str, style: &str) -> String {
    format!(r#"<path d="{data}" {style}/>"#)
}

/// Text centred on a point, with a white edge that keeps it apart from lines.
pub fn label([x, y]: [f64; 2], size: f64, colour: &str, text: &str) -> String {
    let baseline = y + 0.32 * size;

    format!(
        r##"<text x="{x:.2}" y="{baseline:.2}" font-size="{size}" text-anchor="middle" fill="{colour}" stroke="#fff" stroke-width="2" stroke-linejoin="round" paint-order="stroke">{text}</text>"##
    )
}

pub fn asterisk([x, y]: [f64; 2]) -> String {
    let arms: String = (0..3)
        .map(|arm| {
            let (sine, cosine) = (f64::from(arm) * 60.0 + 30.0).to_radians().sin_cos();
            let (dx, dy) = (4.0 * cosine, 4.0 * sine);
            format!("M{:.2} {:.2}L{:.2} {:.2}", x - dx, y - dy, x + dx, y + dy)
        })
        .collect();

    path(
        &arms,
        r##"stroke="#fff" stroke-width="3" stroke-linecap="round""##,
    ) + &path(
        &arms,
        &format!(r#"stroke="{HIGHLIGHT}" stroke-width="1.3""#),
    )
}
