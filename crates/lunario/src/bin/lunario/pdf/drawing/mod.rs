//! The figures of the eclipse chapter, as SVG.

use lunario::Instant;
use lunario::eclipses::LunarEclipse;

mod field;
mod globe;
mod labels;
mod shadow;
mod svg;
mod world;

pub use globe::solar_map;
pub use shadow::moon_in_shadow;
pub use world::lunar_map;

/// The contacts that happen, in order.
fn contacts(eclipse: &LunarEclipse) -> Vec<(&'static str, Instant)> {
    let (penumbra, umbra) = (eclipse.penumbra.touching, eclipse.umbra);
    let touching = umbra.map(|umbra| umbra.touching);
    let inside = umbra.and_then(|umbra| umbra.inside);

    [
        ("P1", Some(penumbra.start)),
        ("U1", touching.map(|span| span.start)),
        ("U2", inside.map(|span| span.start)),
        ("U3", inside.map(|span| span.end)),
        ("U4", touching.map(|span| span.end)),
        ("P4", Some(penumbra.end)),
    ]
    .into_iter()
    .filter_map(|(name, instant)| Some((name, instant?)))
    .collect()
}
