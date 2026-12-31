//! Requests, budgets and outcomes for four-way grid search.
//!
//! [`Pathfinder`] queries the current grid. [`crate::PreparedGridSearch`] reuses
//! a static snapshot, while [`crate::GridReplanner`] accepts edits between queries.

use std::{error::Error, fmt};

use crate::{grid::Grid, path::Path, point::Point};

pub use condor_core::{
    BudgetExhausted, BudgetWatch, SearchBudget, SearchOutcome, SearchPathCost, SearchVisitStats,
};

/// Endpoints and work limits for one discrete grid search.
///
/// Construction does not consult a grid. [`Pathfinder::search`] checks that
/// both cells are open, even when the start and goal coincide.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SearchRequest {
    /// Inclusive path start cell.
    pub start: Point,
    /// Inclusive path goal cell.
    pub goal: Point,
    /// Expansion and wall-clock limits, checked at solver-specific intervals.
    pub budget: SearchBudget,
}

impl SearchRequest {
    /// Creates a request with no expansion or time limit.
    #[must_use]
    pub const fn new(start: Point, goal: Point) -> Self {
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

/// Work reported by a completed search, including one that found no path.
///
/// Visits are solver-specific. For example, [`crate::JumpPointSearch`] can
/// cross several cells in one jump without counting each as a visit.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SearchStats {
    /// Number of visits, which can be zero if an index rules out a route.
    pub visited_nodes: usize,
}

/// Why a grid query could not complete.
///
/// Unlike [`SearchOutcome::NoPath`], [`Self::BudgetExhausted`] leaves the
/// search unfinished. It says nothing about connectivity.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GridSearchError {
    /// Start is out of bounds or not walkable.
    InvalidStart { point: Point },
    /// Goal is out of bounds or not walkable.
    InvalidGoal { point: Point },
    /// A search stopped at an expansion or time limit.
    BudgetExhausted(BudgetExhausted),
    /// Counting or listing optimal paths could not reserve search or output storage.
    Capacity,
    /// [`crate::PreparedFlowField::sample_path_limited`] stopped at `reached`
    /// after `max_steps` moves. This limit counts edges, not search expansions.
    StepLimitReached { max_steps: usize, reached: Point },
}

impl fmt::Display for GridSearchError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidStart { point } => write!(formatter, "invalid start point: {point:?}"),
            Self::InvalidGoal { point } => write!(formatter, "invalid goal point: {point:?}"),
            Self::BudgetExhausted(reason) => write!(formatter, "{reason}"),
            Self::Capacity => formatter.write_str("could not reserve space for optimal paths"),
            Self::StepLimitReached { max_steps, reached } => write!(
                formatter,
                "search stopped after {max_steps} steps at {reached:?} before reaching the goal"
            ),
        }
    }
}

impl Error for GridSearchError {}

/// A completed [`SearchOutcome`] with visit statistics, or a [`GridSearchError`].
pub type SearchResult = Result<SearchOutcome<Path, SearchStats>, GridSearchError>;

#[doc(hidden)]
pub const fn found(path: Path, visited_nodes: usize) -> SearchResult {
    Ok(SearchOutcome::found(path, SearchStats { visited_nodes }))
}

#[doc(hidden)]
pub const fn not_found(visited_nodes: usize) -> SearchResult {
    Ok(SearchOutcome::no_path(SearchStats { visited_nodes }))
}

/// Checks the start first so it takes precedence when both endpoints are invalid.
#[doc(hidden)]
pub fn validate_request(grid: &Grid, request: SearchRequest) -> Result<(), GridSearchError> {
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

impl SearchPathCost for Path {
    type Cost = usize;

    fn path_cost(&self) -> Self::Cost {
        self.cost()
    }
}

impl SearchVisitStats for SearchStats {
    fn visited_nodes(&self) -> usize {
        self.visited_nodes
    }
}

/// Searches a borrowed grid using horizontal and vertical moves.
///
/// The solver determines the cost model and tie order. [`crate::Bfs`] counts
/// hops. [`crate::AStar`] and [`crate::Dijkstra`] sum [`Grid::traversal_cost`]
/// for every cell after the start, including the goal. They skip totals above
/// `usize::MAX`, so even connected endpoints can yield [`SearchOutcome::NoPath`].
pub trait Pathfinder {
    /// Stable algorithm identifier for benchmarks, logs, and solver portfolios.
    fn name(&self) -> &'static str;

    /// [`SearchOutcome::Found`] includes both endpoints in the path. Equal
    /// open endpoints give a one-cell path of cost zero. If no route qualifies
    /// under the solver's cost model, the result is [`SearchOutcome::NoPath`].
    /// Both outcomes include [`SearchStats`].
    ///
    /// # Errors
    ///
    /// Check the start before the goal. For blocked or out-of-bounds cells,
    /// return [`GridSearchError::InvalidStart`] or [`GridSearchError::InvalidGoal`]
    /// rather than panicking. A budget stop returns [`GridSearchError::BudgetExhausted`],
    /// not a partial path.
    fn search(&self, grid: &Grid, request: SearchRequest) -> SearchResult;
}

#[doc(hidden)]
pub const fn budget_error(reason: BudgetExhausted) -> GridSearchError {
    GridSearchError::BudgetExhausted(reason)
}
