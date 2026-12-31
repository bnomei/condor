//! Euclidean paths between grid vertices, with turns at visible waypoints.
//!
//! [`crate::ThetaStar`] and [`crate::LazyThetaStar`] extend local moves with
//! line-of-sight shortcuts. [`crate::Anya`] searches the visibility graph over
//! all grid vertices; [`crate::PreparedAnyAngleGrid`] stores it for repeated
//! queries. [`shortcut_waypoints`] only removes stops from an existing route.

mod bends;
pub use bends::{ShortcutError, WaypointShortcut, shortcut_waypoints};

pub(crate) mod geometry;

use std::{error::Error, fmt};

use condor_core::{BudgetExhausted, Point2, SearchBudget};

use crate::{
    grid::Grid,
    search::{SearchOutcome, SearchPathCost, SearchVisitStats},
};

/// Start and goal endpoints for an any-angle grid search.
///
/// At search time, each coordinate must be finite, nonnegative and within
/// `1e-9` of an integer. The snapped vertex may lie on the outer boundary
/// (`0..=width`, `0..=height`) or touch only blocked cells.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AnyAngleSearchRequest {
    /// First vertex of the route, before snapping.
    pub start: Point2,
    /// Last vertex of the route, before snapping.
    pub goal: Point2,
    /// Expansion and time limits for [`AnyAnglePathfinder::search`], unlimited
    /// by default. Prepared queries and [`crate::Anya::inspect`] ignore them.
    pub budget: SearchBudget,
}

impl AnyAngleSearchRequest {
    /// Creates an unlimited request without validating the endpoints.
    #[must_use]
    pub fn new(start: Point2, goal: Point2) -> Self {
        Self {
            start,
            goal,
            budget: SearchBudget::UNLIMITED,
        }
    }

    /// Returns a copy of this request with the given budget.
    #[must_use]
    pub const fn with_budget(mut self, budget: SearchBudget) -> Self {
        self.budget = budget;
        self
    }
}

/// Non-empty polyline in grid coordinates with a stored traversal cost.
///
/// Neither constructor checks grid bounds or line of sight. Search results
/// use the Euclidean length of the polyline, independent of cell costs.
#[derive(Debug, Clone, PartialEq)]
pub struct AnyAnglePath {
    points: Vec<Point2>,
    cost: f64,
}

/// Error returned when any-angle path construction violates invariants.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum AnyAnglePathBuildError {
    /// `from_points*` require at least one vertex.
    #[error("any-angle paths must contain at least one point")]
    Empty,
}

impl AnyAnglePath {
    /// Builds a path and sets cost to the sum of consecutive Euclidean segments.
    ///
    /// # Errors
    ///
    /// Returns [`AnyAnglePathBuildError::Empty`] when `points` is empty.
    pub fn from_points(points: Vec<Point2>) -> Result<Self, AnyAnglePathBuildError> {
        if points.is_empty() {
            return Err(AnyAnglePathBuildError::Empty);
        }
        let cost = points
            .windows(2)
            .map(|pair| pair[0].distance_to(pair[1]))
            .sum();
        Ok(Self { points, cost })
    }

    /// Builds a path with an explicit cost (callers must ensure consistency with geometry).
    ///
    /// # Errors
    ///
    /// Returns [`AnyAnglePathBuildError::Empty`] when `points` is empty.
    pub fn from_points_with_cost(
        points: Vec<Point2>,
        cost: f64,
    ) -> Result<Self, AnyAnglePathBuildError> {
        if points.is_empty() {
            return Err(AnyAnglePathBuildError::Empty);
        }
        Ok(Self { points, cost })
    }

    /// Ordered continuous vertices from start through goal (inclusive).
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
        self.points[0]
    }

    /// Last vertex.
    ///
    /// # Panics
    ///
    /// Panics if the path is empty (cannot occur for values built via `from_points*`).
    #[must_use]
    pub fn goal(&self) -> Point2 {
        self.points[self.points.len() - 1]
    }

    /// Euclidean polyline length, or the explicit value from `from_points_with_cost`.
    #[must_use]
    pub const fn cost(&self) -> f64 {
        self.cost
    }
}

/// Solver-specific work counts for a completed query.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct AnyAngleSearchStats {
    /// Counted frontier pops for the Theta* solvers or settled visibility-graph
    /// vertices for Anya and prepared searches. Direct returns count one visit.
    pub visited_nodes: usize,
}

/// Invalid any-angle search request or budget hard stop.
///
/// Budget exhaustion stops the search without establishing reachability.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AnyAngleSearchError {
    /// The start does not snap to an in-bounds grid vertex.
    InvalidStart { point: Point2 },
    /// The goal does not snap to an in-bounds grid vertex.
    InvalidGoal { point: Point2 },
    /// An expansion or time limit stopped the search before completion.
    BudgetExhausted(BudgetExhausted),
}

impl fmt::Display for AnyAngleSearchError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidStart { point } => write!(formatter, "invalid any-angle start: {point:?}"),
            Self::InvalidGoal { point } => write!(formatter, "invalid any-angle goal: {point:?}"),
            Self::BudgetExhausted(reason) => write!(formatter, "{reason}"),
        }
    }
}

impl Error for AnyAngleSearchError {}

/// Separates completed searches from endpoint and budget errors.
pub type AnyAngleSearchResult =
    Result<SearchOutcome<AnyAnglePath, AnyAngleSearchStats>, AnyAngleSearchError>;

pub(crate) const fn found(path: AnyAnglePath, visited_nodes: usize) -> AnyAngleSearchResult {
    Ok(SearchOutcome::found(
        path,
        AnyAngleSearchStats { visited_nodes },
    ))
}

pub(crate) const fn not_found(visited_nodes: usize) -> AnyAngleSearchResult {
    Ok(SearchOutcome::no_path(AnyAngleSearchStats {
        visited_nodes,
    }))
}

impl SearchPathCost for AnyAnglePath {
    type Cost = f64;

    fn path_cost(&self) -> Self::Cost {
        self.cost()
    }
}

impl SearchVisitStats for AnyAngleSearchStats {
    fn visited_nodes(&self) -> usize {
        self.visited_nodes
    }
}

/// Searches a grid without retaining a prepared graph between queries.
///
/// Each returned leg must satisfy [`has_line_of_sight`]. The Theta* solvers
/// require an open cell for local moves, so they can return
/// [`SearchOutcome::NoPath`] even when the visibility graph has a route.
pub trait AnyAnglePathfinder {
    /// Stable algorithm identifier for benchmarks, logs, and solver portfolios.
    fn name(&self) -> &'static str;

    /// Returns a non-empty path or [`SearchOutcome::NoPath`] for this solver.
    ///
    /// # Errors
    ///
    /// Returns [`AnyAngleSearchError`] for invalid endpoints or an exhausted
    /// budget. The built-in solvers check limits after each counted non-goal visit.
    fn search(&self, grid: &Grid, request: AnyAngleSearchRequest) -> AnyAngleSearchResult;
}

/// Maps a shared budget failure into [`AnyAngleSearchError::BudgetExhausted`].
#[doc(hidden)]
pub const fn budget_error(reason: BudgetExhausted) -> AnyAngleSearchError {
    AnyAngleSearchError::BudgetExhausted(reason)
}

/// Returns whether `start` and `end` are mutually visible on `grid`.
///
/// Returns `false` for invalid [`AnyAngleSearchRequest`] endpoints. A segment
/// may follow a grid line even between two blocked cells, but may not enter
/// a blocked cell's interior. A sloped segment may start or end at a diagonal
/// pinch (two opposite blocked cells), but may not pass through it.
#[must_use]
pub fn has_line_of_sight(grid: &Grid, start: Point2, end: Point2) -> bool {
    geometry::sampling_segment_is_legal(grid, start, end)
}

/// Hidden exports for correctness tests and offline oracle capture.
#[doc(hidden)]
pub mod exact_oracle_v0 {
    pub use crate::algorithms::any_angle_visibility_graph::{
        AnyAngleOracleDiagnostics, AnyAngleSamplingReferenceOracle, AnyAngleVisibilityGraphOracle,
    };
    pub use crate::any_angle::geometry::{
        approximately_equal, canonicalize_grid_vertex, extract_boundary_edges, is_endpoint_valid,
        recompute_path_cost, retained_visibility_vertices, sampling_segment_is_legal,
        segment_is_legal, validate_path, validate_sampling_path,
    };
}
