//! Validated grid path with step sequence and traversal cost.

use crate::point::Point;
use std::{error::Error, fmt};

/// Error returned when path construction violates invariants.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PathBuildError {
    message: &'static str,
}

impl PathBuildError {
    const fn new(message: &'static str) -> Self {
        Self { message }
    }

    #[must_use]
    pub const fn message(self) -> &'static str {
        self.message
    }
}

impl fmt::Display for PathBuildError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.message)
    }
}

impl Error for PathBuildError {}

/// Non-empty sequence of grid points with an associated traversal cost.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Path {
    steps: Vec<Point>,
    cost: usize,
}

impl Path {
    /// Builds a path with cost equal to `steps.len() - 1`.
    pub fn from_steps(steps: Vec<Point>) -> Result<Self, PathBuildError> {
        if steps.is_empty() {
            return Err(PathBuildError::new("paths must contain at least one point"));
        }
        let cost = steps.len().saturating_sub(1);
        Ok(Self { steps, cost })
    }

    /// Builds a path with an explicit traversal cost.
    pub fn from_steps_with_cost(steps: Vec<Point>, cost: usize) -> Result<Self, PathBuildError> {
        if steps.is_empty() {
            return Err(PathBuildError::new("paths must contain at least one point"));
        }
        Ok(Self { steps, cost })
    }

    #[must_use]
    pub fn steps(&self) -> &[Point] {
        &self.steps
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.steps.len()
    }

    /// Always `false` for successfully constructed paths.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        false
    }

    #[must_use]
    pub fn cost(&self) -> usize {
        self.cost
    }

    #[must_use]
    pub fn start(&self) -> Point {
        self.steps[0]
    }

    #[must_use]
    pub fn goal(&self) -> Point {
        self.steps[self.steps.len() - 1]
    }
}
