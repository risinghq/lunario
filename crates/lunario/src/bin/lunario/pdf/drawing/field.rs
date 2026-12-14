//! Lines and regions of a value sampled over a rectangle.

use tidemap::contour;
use tidemap::grid::{Grid, Header};

pub type Line = Vec<[f64; 2]>;

/// A grid of points over a rectangle.
pub struct Sheet {
    grid: Grid,
}

impl Sheet {
    /// `x` and `y` are the ends of each side.
    pub fn new(x: [f64; 2], y: [f64; 2], [width, height]: [usize; 2]) -> Self {
        let header = Header {
            west: x[0],
            east: x[1],
            south: y[0],
            north: y[1],
            width,
            height,
            scale: 1.0,
            offset: 0.0,
            nodata: u16::MAX,
            unit: String::new(),
        };

        Self {
            grid: Grid {
                header,
                values: Vec::new(),
            },
        }
    }

    /// The value at each point, in the order that `lines` and `region` take.
    pub fn sample<T>(&self, value: impl Fn([f64; 2]) -> T) -> Vec<T> {
        let Header { width, height, .. } = self.grid.header;

        (0..height)
            .flat_map(|j| (0..width).map(move |i| (i, j)))
            .map(|(i, j)| value([self.grid.lon(i), self.grid.lat(j)]))
            .collect()
    }

    /// Where the values cross a level.
    pub fn lines(&self, values: impl Iterator<Item = f64>, level: f64) -> Vec<Line> {
        let mut grid = self.grid.clone();
        grid.values = values.map(|value| value as f32).collect();

        contour::trace(&grid, &[level])
            .into_iter()
            .map(|line| line.points)
            .collect()
    }

    /// Closed rings around the positive values, to fill with the even-odd rule.
    /// The outermost points count as negative, so every ring closes.
    pub fn region(&self, values: impl Iterator<Item = f64>) -> Vec<Line> {
        let Header { width, height, .. } = self.grid.header;
        let closed = values.enumerate().map(|(index, value)| {
            let (i, j) = (index % width, index / width);
            let edge = i == 0 || j == 0 || i == width - 1 || j == height - 1;

            if edge { -1.0 } else { value }
        });

        self.lines(closed, 0.0)
    }
}
