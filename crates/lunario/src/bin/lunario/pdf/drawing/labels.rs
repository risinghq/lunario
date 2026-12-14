//! Labels that keep clear of one another.

use super::svg;

/// Far enough apart for two short labels, such as "16:30" and "0.40", or "P1"
/// and "Máximo".
const APART: [f64; 2] = [19.0, 8.5];

#[derive(Default)]
pub struct Labels {
    taken: Vec<[f64; 2]>,
    pub drawn: String,
}

impl Labels {
    /// Keeps later labels away from a point.
    pub fn avoid(&mut self, at: [f64; 2]) {
        self.taken.push(at);
    }

    pub fn put(&mut self, at: [f64; 2], size: f64, colour: &str, text: &str) {
        self.avoid(at);
        self.drawn += &svg::label(at, size, colour, text);
    }

    /// Leaves the label out when its place is taken.
    pub fn put_if_free(&mut self, at: [f64; 2], size: f64, colour: &str, text: &str) {
        if self.is_free(at) {
            self.put(at, size, colour, text);
        }
    }

    /// Puts the label on the free point of a line nearest to a fraction of its
    /// length, or at that fraction when the whole line is taken.
    pub fn put_along(
        &mut self,
        line: &[[f64; 2]],
        along: f64,
        size: f64,
        colour: &str,
        text: &str,
    ) {
        let wanted = (line.len() as f64 * along) as usize;
        let at = (0..line.len())
            .filter(|&at| self.is_free(line[at]))
            .min_by_key(|at| at.abs_diff(wanted))
            .unwrap_or(wanted);
        self.put(line[at], size, colour, text);
    }

    fn is_free(&self, [x, y]: [f64; 2]) -> bool {
        self.taken
            .iter()
            .all(|[a, b]| (a - x).abs() > APART[0] || (b - y).abs() > APART[1])
    }
}
