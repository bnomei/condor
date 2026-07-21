//! Continuous polygonal path types and the [`PolygonPathfinder`] search trait.
//!
//! Exact polygonal solvers (visibility graph, topological fracture search) share
//! this lane: free-space geometry in a [`PolygonScene`](crate::PolygonScene), Euclidean polyline cost,
//! and the same found/no-path outcome shape as grid search via [`SearchOutcome`].

use crate::{
    polygonal::{Point2, PolygonScene, PolygonSearchRequest},
    search::SearchOutcome,
};
use std::{error::Error, fmt};

/// Polygon path construction failed (empty polyline or invariant violation).
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum PolygonPathBuildError {
    #[error("polygon paths must contain at least one point")]
    Empty,
}

/// Non-empty free-space polyline in scene coordinates with Euclidean cost.
#[derive(Debug, Clone, PartialEq)]
pub struct PolygonPath {
    points: Vec<Point2>,
    cost: f64,
}

impl PolygonPath {
    /// Builds a path and sets cost to the sum of consecutive Euclidean segments.
    pub fn from_points(points: Vec<Point2>) -> Result<Self, PolygonPathBuildError> {
        if points.is_empty() {
            return Err(PolygonPathBuildError::Empty);
        }
        let cost = points
            .windows(2)
            .map(|pair| pair[0].distance_to(pair[1]))
            .sum();
        Ok(Self { points, cost })
    }

    /// Builds a path with an explicit cost (callers must ensure consistency).
    pub fn from_points_with_cost(
        points: Vec<Point2>,
        cost: f64,
    ) -> Result<Self, PolygonPathBuildError> {
        if points.is_empty() {
            return Err(PolygonPathBuildError::Empty);
        }
        Ok(Self { points, cost })
    }

    /// Ordered free-space vertices from start through goal (inclusive).
    #[must_use]
    pub fn points(&self) -> &[Point2] {
        &self.points
    }

    /// Vertex count (always ≥ 1 for constructed paths).
    #[must_use]
    pub fn len(&self) -> usize {
        self.points.len()
    }

    /// Always `false` for successfully constructed paths (`from_points*` reject empty).
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.points.is_empty()
    }

    /// First vertex.
    ///
    /// # Panics
    ///
    /// Panics if the path is empty (cannot occur for values built via `from_points*`).
    #[must_use]
    pub fn start(&self) -> Point2 {
        self.points
            .first()
            .copied()
            .expect("polygon paths must contain at least one point")
    }

    /// Last vertex.
    ///
    /// # Panics
    ///
    /// Panics if the path is empty (cannot occur for values built via `from_points*`).
    #[must_use]
    pub fn goal(&self) -> Point2 {
        self.points
            .last()
            .copied()
            .expect("polygon paths must contain at least one point")
    }

    /// Euclidean polyline length, or the explicit value from `from_points_with_cost`.
    #[must_use]
    pub const fn cost(&self) -> f64 {
        self.cost
    }
}

/// Work counters for polygonal search (typically expanded graph vertices).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct PolygonSearchStats {
    pub visited_nodes: usize,
}

/// Request rejected before search: start or goal is not in free space.
///
/// Unreachable but valid free-space endpoints produce
/// [`SearchOutcome::NoPath`], not these variants.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PolygonSearchError {
    /// Start is outside free space for the scene.
    InvalidStart { point: Point2 },
    /// Goal is outside free space for the scene.
    InvalidGoal { point: Point2 },
}

impl fmt::Display for PolygonSearchError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidStart { point } => write!(formatter, "invalid polygon start: {point:?}"),
            Self::InvalidGoal { point } => write!(formatter, "invalid polygon goal: {point:?}"),
        }
    }
}

impl Error for PolygonSearchError {}

/// Polygonal search return type: validation error, or found/no-path with stats.
pub type PolygonSearchResult =
    Result<SearchOutcome<PolygonPath, PolygonSearchStats>, PolygonSearchError>;

pub(crate) const fn found(path: PolygonPath, visited_nodes: usize) -> PolygonSearchResult {
    Ok(SearchOutcome::found(
        path,
        PolygonSearchStats { visited_nodes },
    ))
}

pub(crate) const fn not_found(visited_nodes: usize) -> PolygonSearchResult {
    Ok(SearchOutcome::no_path(PolygonSearchStats { visited_nodes }))
}

impl SearchOutcome<PolygonPath, PolygonSearchStats> {
    /// Algorithm-defined visit count from either found or no-path stats.
    #[must_use]
    pub const fn visited_nodes(&self) -> usize {
        self.stats().visited_nodes
    }

    /// Path cost when found; `None` for no-path outcomes.
    #[must_use]
    pub fn cost(&self) -> Option<f64> {
        self.path().map(PolygonPath::cost)
    }
}

/// Online exact pathfinder over a static polygonal obstacle scene.
///
/// Implementations must reject non-free-space endpoints with [`PolygonSearchError`]
/// and otherwise return found/no-path outcomes with Euclidean polyline cost.
pub trait PolygonPathfinder {
    /// Stable algorithm identifier for benchmarks, logs, and solver portfolios.
    fn name(&self) -> &'static str;

    /// Runs one search on `scene` for `request`.
    ///
    /// Returns `Err` for endpoints not in free space, `Ok(NoPath)` when no route
    /// exists, and `Ok(Found)` with a non-empty polyline when a route is found.
    fn search(&self, scene: &PolygonScene, request: PolygonSearchRequest) -> PolygonSearchResult;
}

#[cfg(test)]
mod tests {
    use super::PolygonPath;
    use crate::polygonal::Point2;

    #[test]
    fn polygon_path_computes_euclidean_cost_from_points() {
        let path = PolygonPath::from_points(vec![
            Point2::new(1.0, 1.0),
            Point2::new(4.0, 5.0),
            Point2::new(7.0, 5.0),
        ])
        .expect("polygon path contains at least one point");

        assert_eq!(path.start(), Point2::new(1.0, 1.0));
        assert_eq!(path.goal(), Point2::new(7.0, 5.0));
        assert!((path.cost() - 8.0).abs() <= 1e-9);
        assert_eq!(path.len(), 3);
        assert!(!path.is_empty());
    }
}
