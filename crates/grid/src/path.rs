//! Cell sequences and costs returned by discrete grid searches.

use crate::point::Point;

/// Failure to construct a non-empty [`Path`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum PathBuildError {
    /// No starting cell was supplied.
    #[error("paths must contain at least one point")]
    Empty,
}

/// Non-empty sequence of grid cells with an associated traversal cost.
///
/// Construction checks only that the sequence is non-empty. Use
/// [`crate::Grid::path_is_walkable`] to check the cells and moves against
/// a map. Neither check verifies the stored cost.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Path {
    steps: Vec<Point>,
    cost: usize,
}

impl Path {
    /// Counts one hop per consecutive pair, so a single cell costs zero.
    ///
    /// # Errors
    ///
    /// Returns [`PathBuildError::Empty`] when `steps` is empty.
    pub fn from_steps(steps: Vec<Point>) -> Result<Self, PathBuildError> {
        if steps.is_empty() {
            return Err(PathBuildError::Empty);
        }
        let cost = steps.len().saturating_sub(1);
        Ok(Self { steps, cost })
    }

    /// Stores `cost` unchanged, even when it differs from the hop count.
    ///
    /// # Errors
    ///
    /// Returns [`PathBuildError::Empty`] when `steps` is empty.
    pub fn from_steps_with_cost(steps: Vec<Point>, cost: usize) -> Result<Self, PathBuildError> {
        if steps.is_empty() {
            return Err(PathBuildError::Empty);
        }
        Ok(Self { steps, cost })
    }

    /// Ordered cell sequence from start through goal (inclusive).
    #[must_use]
    pub fn steps(&self) -> &[Point] {
        &self.steps
    }

    /// Number of cells including both endpoints, one more than the hop count.
    #[must_use]
    pub fn len(&self) -> usize {
        self.steps.len()
    }

    /// Always `false` for successfully constructed paths.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        false
    }

    /// Hop count from [`Self::from_steps`] or the value supplied to
    /// [`Self::from_steps_with_cost`]. Editing the grid does not update it.
    #[must_use]
    pub fn cost(&self) -> usize {
        self.cost
    }

    /// First cell, also the goal for a one-cell path.
    #[must_use]
    pub fn start(&self) -> Point {
        self.steps[0]
    }

    /// Last cell, also the start for a one-cell path.
    #[must_use]
    pub fn goal(&self) -> Point {
        self.steps[self.steps.len() - 1]
    }
}
