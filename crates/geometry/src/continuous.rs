//! Online polygonal searches and the polyline results shared with prepared maps.
//!
//! [`PolygonPathfinder`] takes a start and goal per request. For a fixed
//! source, [`crate::shortest_path_map`] reuses the same [`PolygonSearchResult`]
//! but validates the scene and source during preprocessing.

use crate::polygonal::{Point2, PolygonScene, PolygonSearchRequest};
use condor_core::{BudgetExhausted, SearchOutcome, SearchPathCost, SearchVisitStats};
use std::{error::Error, fmt};

/// Failure to construct a non-empty [`PolygonPath`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum PolygonPathBuildError {
    /// Caller supplied an empty vertex list; paths require at least one point.
    #[error("polygon paths must contain at least one point")]
    Empty,
}

/// Non-empty polyline in scene coordinates with a stored cost.
///
/// Solvers use Euclidean segment lengths. Neither constructor checks the
/// points or segments against a scene.
#[derive(Debug, Clone, PartialEq)]
pub struct PolygonPath {
    points: Vec<Point2>,
    cost: f64,
}

impl PolygonPath {
    /// Builds a path and sets cost to the sum of consecutive Euclidean segments.
    ///
    /// # Errors
    ///
    /// Returns [`PolygonPathBuildError::Empty`] when `points` is empty.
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

    /// Stores the supplied cost without checking it against the polyline.
    ///
    /// # Errors
    ///
    /// Returns [`PolygonPathBuildError::Empty`] when `points` is empty.
    pub fn from_points_with_cost(
        points: Vec<Point2>,
        cost: f64,
    ) -> Result<Self, PolygonPathBuildError> {
        if points.is_empty() {
            return Err(PolygonPathBuildError::Empty);
        }
        Ok(Self { points, cost })
    }

    /// Vertices in travel order, including both ends of the polyline.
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

/// Solver-specific work counts for a completed search.
///
/// Visibility search counts settled nodes. Fracture search counts candidate
/// pops plus nodes settled during the visibility search. A prepared map counts
/// nodes in the terminal scan, including those skipped before visibility testing.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct PolygonSearchStats {
    /// A one-point result or a direct fracture-search shortcut counts as one visit.
    pub visited_nodes: usize,
}

/// Endpoint rejection or budget exhaustion, distinct from [`SearchOutcome::NoPath`].
///
/// For a diagnosis of invalid scene geometry, use [`PolygonScene::validate`].
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PolygonSearchError {
    /// Start fails [`PolygonScene::is_walkable`].
    InvalidStart {
        /// Rejected start in scene coordinates.
        point: Point2,
    },
    /// Goal fails [`PolygonScene::is_walkable`]. Prepared maps also reject
    /// sealed goals when checking traversability.
    InvalidGoal {
        /// Rejected goal in scene coordinates.
        point: Point2,
    },
    /// Caller search budget was exhausted before found/no-path completed.
    BudgetExhausted(BudgetExhausted),
}

impl fmt::Display for PolygonSearchError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidStart { point } => write!(formatter, "invalid polygon start: {point:?}"),
            Self::InvalidGoal { point } => write!(formatter, "invalid polygon goal: {point:?}"),
            Self::BudgetExhausted(reason) => write!(formatter, "{reason}"),
        }
    }
}

impl Error for PolygonSearchError {}

/// Found or no-path outcome with visit counts, or a [`PolygonSearchError`].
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

impl SearchPathCost for PolygonPath {
    type Cost = f64;

    fn path_cost(&self) -> Self::Cost {
        self.cost()
    }
}

impl SearchVisitStats for PolygonSearchStats {
    fn visited_nodes(&self) -> usize {
        self.visited_nodes
    }
}

/// Searches a static polygon scene for a Euclidean route between two points.
///
/// The built-in online solvers check [`PolygonScene::is_walkable`] first.
/// If both points pass but static validation fails or an endpoint touches a
/// sealed edge, they return `NoPath` with zero visits. Call
/// [`PolygonScene::validate`] first to distinguish invalid input from an
/// unreachable goal.
pub trait PolygonPathfinder {
    /// Stable algorithm identifier for benchmarks, logs, and solver portfolios.
    fn name(&self) -> &'static str;

    /// Returns a non-empty path or [`SearchOutcome::NoPath`].
    ///
    /// The built-in solvers check budgets during expansion, not during scene
    /// validation. A goal settled at the expansion limit counts as found.
    ///
    /// # Errors
    ///
    /// Returns [`PolygonSearchError`] when an endpoint is non-walkable or the caller
    /// budget is exhausted before found/no-path completes.
    fn search(&self, scene: &PolygonScene, request: PolygonSearchRequest) -> PolygonSearchResult;
}

/// Maps a shared budget failure into [`PolygonSearchError::BudgetExhausted`].
#[doc(hidden)]
pub const fn budget_error(reason: BudgetExhausted) -> PolygonSearchError {
    PolygonSearchError::BudgetExhausted(reason)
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
