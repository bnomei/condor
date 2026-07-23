//! Integer cell coordinates for discrete grid pathfinding.
//!
//! Continuous and polygonal lanes use [`condor_core::Point2`] instead.
//! Origin is top-left / lower-left depending only on map loaders; solvers treat
//! `x`/`y` as zero-based indices into [`crate::Grid`] storage.

/// A single grid cell address (`x` column, `y` row), zero-based.
///
/// Bounds are relative to a concrete [`crate::Grid`]; construction does not validate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Point {
    /// Column index (increasing to the right in standard maps).
    pub x: usize,
    /// Row index (increasing downward or upward depending only on map loaders).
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
