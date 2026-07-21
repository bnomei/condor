//! Integer cell coordinates for discrete grid pathfinding.
//!
//! Continuous and polygonal lanes use [`crate::polygonal::Point2`] instead.
//! Origin is top-left / lower-left depending only on map loaders; solvers treat
//! `x`/`y` as zero-based indices into [`crate::Grid`] storage.

/// A single grid cell address (`x` column, `y` row), zero-based.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Point {
    pub x: usize,
    pub y: usize,
}

impl Point {
    /// Constructs a cell address without bounds checking against a grid.
    #[must_use]
    pub const fn new(x: usize, y: usize) -> Self {
        Self { x, y }
    }
}

impl From<(usize, usize)> for Point {
    fn from((x, y): (usize, usize)) -> Self {
        Self::new(x, y)
    }
}
