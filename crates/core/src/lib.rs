//! Coordinates, search outcomes and budgets shared by Condor's solvers.
//!
//! A completed search reports statistics even when it returns no route.
//! Invalid requests and exhausted budgets are separate errors.
//!
//! ```
//! use condor_core::SearchOutcome;
//!
//! let outcome = SearchOutcome::<&str, usize>::no_path(4);
//! assert!(!outcome.is_found());
//! assert_eq!(outcome.path(), None);
//! assert_eq!(outcome.stats(), &4);
//! ```

#![forbid(unsafe_code)]

pub mod budget;
pub mod search;

pub use budget::{BudgetExhausted, BudgetWatch, SearchBudget};
pub use search::{SearchOutcome, SearchPathCost, SearchVisitStats};

/// A point in the coordinate system of a scene, navmesh or any-angle grid.
///
/// Equality compares each coordinate with `f64`'s `==` and applies no
/// tolerance. Signed zeros compare equal and NaN compares unequal to itself.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point2 {
    /// Horizontal coordinate.
    pub x: f64,
    /// Vertical coordinate.
    pub y: f64,
}

impl Point2 {
    /// Constructs a 2D point without additional validation.
    #[must_use]
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    /// Euclidean distance to `other`.
    #[must_use]
    pub fn distance_to(self, other: Self) -> f64 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        (dx * dx + dy * dy).sqrt()
    }
}

impl From<(f64, f64)> for Point2 {
    fn from((x, y): (f64, f64)) -> Self {
        Self::new(x, y)
    }
}
