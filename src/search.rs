//! Shared request, result, and [`Pathfinder`] trait for discrete grid search.
//!
//! This module is the contract boundary for online grid algorithms: callers supply
//! a [`SearchRequest`], algorithms return [`SearchResult`] (validation errors vs
//! found/no-path outcomes with [`SearchStats`]). Other problem models use parallel
//! traits (`PolygonPathfinder`, `NavmeshPathfinder`, prepared builders) rather than
//! this trait.

use std::{error::Error, fmt};

use crate::{grid::Grid, path::Path, point::Point};

/// Start and goal cell endpoints for a single grid search.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SearchRequest {
    pub start: Point,
    pub goal: Point,
}

impl SearchRequest {
    /// Pairs start and goal cells; walkability is checked at search time, not here.
    #[must_use]
    pub const fn new(start: Point, goal: Point) -> Self {
        Self { start, goal }
    }
}

/// Work counters produced by a grid search (algorithm-defined node visits).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SearchStats {
    pub visited_nodes: usize,
}

/// Successful search computation, separate from request validation failures.
///
/// `Found` and `NoPath` both carry stats so callers can compare effort even when
/// no route exists. Input validation uses [`GridSearchError`] instead.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SearchOutcome<P, S> {
    Found { path: P, stats: S },
    NoPath { stats: S },
}

impl<P, S> SearchOutcome<P, S> {
    /// Successful route with work stats (not a validation error).
    #[must_use]
    pub const fn found(path: P, stats: S) -> Self {
        Self::Found { path, stats }
    }

    /// Exhaustive search found no route; still carries work stats for comparison.
    ///
    /// Distinct from request validation: invalid endpoints are outer `Err`, not `NoPath`.
    #[must_use]
    pub const fn no_path(stats: S) -> Self {
        Self::NoPath { stats }
    }

    /// Whether this outcome is [`Self::Found`] (validation failures are outer `Err`).
    #[must_use]
    pub const fn is_found(&self) -> bool {
        matches!(self, Self::Found { .. })
    }

    /// Path when found; `None` for [`Self::NoPath`].
    #[must_use]
    pub const fn path(&self) -> Option<&P> {
        match self {
            Self::Found { path, .. } => Some(path),
            Self::NoPath { .. } => None,
        }
    }

    /// Work stats from either branch (`Found` and `NoPath` both always carry stats).
    #[must_use]
    pub const fn stats(&self) -> &S {
        match self {
            Self::Found { stats, .. } | Self::NoPath { stats } => stats,
        }
    }
}

/// Failure to execute a grid search request (request validation or hard stop).
///
/// Unreachable but valid endpoints produce [`SearchOutcome::NoPath`], not these variants.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GridSearchError {
    /// Start is out of bounds or not walkable.
    InvalidStart { point: Point },
    /// Goal is out of bounds or not walkable.
    InvalidGoal { point: Point },
    /// Bounded search stopped after `max_steps` steps without reaching the goal.
    StepLimitReached { max_steps: usize, reached: Point },
}

impl fmt::Display for GridSearchError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidStart { point } => write!(formatter, "invalid start point: {point:?}"),
            Self::InvalidGoal { point } => write!(formatter, "invalid goal point: {point:?}"),
            Self::StepLimitReached { max_steps, reached } => write!(
                formatter,
                "search stopped after {max_steps} steps at {reached:?} before reaching the goal"
            ),
        }
    }
}

impl Error for GridSearchError {}

/// Grid search return type: validation error, or found/no-path with stats.
pub type SearchResult = Result<SearchOutcome<Path, SearchStats>, GridSearchError>;

pub(crate) const fn found(path: Path, visited_nodes: usize) -> SearchResult {
    Ok(SearchOutcome::found(path, SearchStats { visited_nodes }))
}

pub(crate) const fn not_found(visited_nodes: usize) -> SearchResult {
    Ok(SearchOutcome::no_path(SearchStats { visited_nodes }))
}

pub(crate) fn validate_request(grid: &Grid, request: SearchRequest) -> Result<(), GridSearchError> {
    if !grid.is_walkable(request.start) {
        return Err(GridSearchError::InvalidStart {
            point: request.start,
        });
    }
    if !grid.is_walkable(request.goal) {
        return Err(GridSearchError::InvalidGoal {
            point: request.goal,
        });
    }
    Ok(())
}

impl SearchOutcome<Path, SearchStats> {
    /// Algorithm-defined visit count from either found or no-path stats.
    #[must_use]
    pub const fn visited_nodes(&self) -> usize {
        self.stats().visited_nodes
    }

    /// Path cost when found; `None` for no-path outcomes.
    #[must_use]
    pub fn cost(&self) -> Option<usize> {
        self.path().map(Path::cost)
    }
}

/// Online algorithm entrypoint for static 4-connected grid search.
///
/// Implementations must validate endpoints (walkable start/goal) and never panic
/// on in-bounds grids.
pub trait Pathfinder {
    /// Stable algorithm identifier for benchmarks, logs, and solver portfolios.
    fn name(&self) -> &'static str;

    /// Runs one search on `grid` for `request`.
    ///
    /// Returns `Err` for invalid endpoints, `Ok(NoPath)` when no route exists,
    /// and `Ok(Found)` with a non-empty path and stats when a route is found.
    fn search(&self, grid: &Grid, request: SearchRequest) -> SearchResult;
}
