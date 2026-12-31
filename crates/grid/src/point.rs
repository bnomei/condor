//! Zero-based cell coordinates for discrete grid search.
//!
//! A cell lies in `0..width` × `0..height`. Any-angle endpoints instead use
//! [`crate::Point2`] vertices, which can lie on the outer grid boundary.

/// A grid cell address ordered by column, then row.
///
/// This differs from the row-major order used by [`crate::Grid`]. Check
/// [`crate::Grid::contains`] for bounds or [`crate::Grid::is_walkable`] for an open cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Point {
    /// Zero-based column.
    pub x: usize,
    /// Zero-based row.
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
