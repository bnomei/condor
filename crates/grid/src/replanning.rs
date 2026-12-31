//! Replanning on a grid snapshot after walkability or traversal-cost edits.
//!
//! Both interfaces store a snapshot and request. Later changes to the caller's
//! grid are not observed: apply edits to the replanner in order, then call
//! `replan`. Reusing a snapshot does not imply reusing search labels.
//!
//! - [`GridReplanner`] fixes both [`Point`] cells. [D* Lite](crate::algorithms::d_star_lite::DStarLite)
//!   and [LPA*](crate::algorithms::lifelong_planning_astar::LifelongPlanningAStar)
//!   repair labels after edits.
//! - [`InterpolatedGridReplanner`] uses fractional [`Point2`] coordinates.
//!   [Field D*](crate::algorithms::field_d_star::FieldDStar) rebuilds the
//!   center graph and can return partial or fallback paths.
//!
//! For a static grid, see [`crate::Pathfinder`] or [`crate::preprocessed_grid`].

use condor_core::Point2;
use serde::{Deserialize, Serialize};
use std::{collections::VecDeque, error::Error, fmt};

use crate::{
    grid::{Cell, Grid, GridEditError},
    point::Point,
    search::{SearchOutcome, SearchRequest, SearchResult},
};

const INTERPOLATED_EPSILON: f64 = 1e-9;

/// Replans between fixed grid cells after edits to an owned snapshot.
///
/// Call `initialize` again to move either endpoint. Edits apply in order:
/// blocking a cell preserves its cost, but the cell must be reopened before
/// that cost can change. A blocked endpoint is an error, not `NoPath`.
pub trait GridReplanner {
    /// Stable algorithm label for capture reports and solver identity.
    fn name(&self) -> &'static str;

    /// Starts a new search. D* Lite and LPA* validate the start, then the
    /// goal, before replacing any previous snapshot and search state.
    fn initialize(&mut self, grid: &Grid, request: SearchRequest) -> SearchResult;

    /// Change walkability on the snapshot; out-of-bounds edits are ignored.
    fn update_cell(&mut self, point: Point, cell: Cell);

    /// Set the cost of entering an open cell on the snapshot.
    ///
    /// # Errors
    ///
    /// Returns [`GridEditError`] for a zero cost, an out-of-bounds point or
    /// a blocked cell. A rejected edit leaves the snapshot unchanged.
    fn update_cost(&mut self, point: Point, cost: usize) -> Result<(), GridEditError>;

    /// Returns the route or `NoPath` for the edited snapshot, or an error
    /// for invalid endpoints. Before the first successful initialization,
    /// D* Lite and LPA* return `NoPath` with zero visits.
    fn replan(&mut self) -> SearchResult;
}

/// Cost model for continuous polylines over a discrete weighted grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum InterpolatedTraversalCostModel {
    /// Sum Euclidean length inside each cell times that cell's traversal cost.
    /// Unlike a discrete step, a segment can incur cost in its starting cell.
    CellLengthWeightedV0,
}

/// Fractional start/goal coordinates for interpolated grid search.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InterpolatedSearchRequest {
    /// Continuous-space start (mapped onto a discrete cell by floor).
    pub start: Point2,
    /// Continuous-space goal (mapped onto a discrete cell by floor).
    pub goal: Point2,
}

impl InterpolatedSearchRequest {
    /// Creates a fractional start/goal pair without validating grid membership.
    #[must_use]
    pub const fn new(start: Point2, goal: Point2) -> Self {
        Self { start, goal }
    }
}

/// Continuous polyline over a grid with an associated traversal cost.
///
/// Construct via [`Self::from_points`] (trusted cost) or
/// [`Self::from_points_on_grid`] (validated geometry + derived cost).
#[derive(Debug, Clone, PartialEq)]
pub struct InterpolatedPath {
    points: Vec<Point2>,
    cost: f64,
}

/// Interpolated path construction failed.
#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum InterpolatedPathBuildError {
    /// Path had no vertices.
    #[error("interpolated paths must contain at least one point")]
    Empty,
    /// A vertex was NaN or infinite.
    #[error("interpolated path point {index} is not finite: {point:?}")]
    NonFinitePoint { index: usize, point: Point2 },
    /// A vertex fell outside the grid AABB.
    #[error("interpolated path point {index} is outside the {width}x{height} grid: {point:?}")]
    PointOutOfGrid {
        index: usize,
        point: Point2,
        width: usize,
        height: usize,
    },
    /// A vertex landed in a blocked cell.
    #[error("interpolated path point {index} is in blocked cell {cell:?}: {point:?}")]
    PointNotWalkable {
        index: usize,
        point: Point2,
        cell: Point,
    },
    /// A segment crossed non-walkable space under the cost probe.
    #[error("interpolated path segment {index} is not walkable from {start:?} to {end:?}")]
    SegmentNotWalkable {
        index: usize,
        start: Point2,
        end: Point2,
    },
    /// Segment cost was non-finite under the selected model.
    #[error("interpolated path segment {index} produced a non-finite cost under {cost_model:?}")]
    NonFiniteCost {
        index: usize,
        cost_model: InterpolatedTraversalCostModel,
    },
}

impl InterpolatedPath {
    /// Builds a path from vertices and a precomputed cost without grid checks.
    ///
    /// Prefer [`Self::from_points_on_grid`] when geometry and cost must be
    /// validated against a concrete grid.
    ///
    /// # Errors
    ///
    /// Returns [`InterpolatedPathBuildError::Empty`] when `points` is empty.
    pub fn from_points(points: Vec<Point2>, cost: f64) -> Result<Self, InterpolatedPathBuildError> {
        if points.is_empty() {
            return Err(InterpolatedPathBuildError::Empty);
        }
        Ok(Self { points, cost })
    }

    /// Constructs a validated interpolated path and derives its cost from `grid`.
    ///
    /// # Errors
    ///
    /// Returns [`InterpolatedPathBuildError`] when `points` is empty, a point is
    /// non-finite, outside the grid, or blocked, a segment crosses non-walkable
    /// space, or the selected cost model produces a non-finite cost.
    pub fn from_points_on_grid(
        grid: &Grid,
        points: Vec<Point2>,
        cost_model: InterpolatedTraversalCostModel,
    ) -> Result<Self, InterpolatedPathBuildError> {
        if points.is_empty() {
            return Err(InterpolatedPathBuildError::Empty);
        }

        for (index, &point) in points.iter().enumerate() {
            if !point.x.is_finite() || !point.y.is_finite() {
                return Err(InterpolatedPathBuildError::NonFinitePoint { index, point });
            }
            if point.x < 0.0
                || point.y < 0.0
                || point.x >= grid.width() as f64
                || point.y >= grid.height() as f64
            {
                return Err(InterpolatedPathBuildError::PointOutOfGrid {
                    index,
                    point,
                    width: grid.width(),
                    height: grid.height(),
                });
            }

            let cell = Point::new(point.x.floor() as usize, point.y.floor() as usize);
            if !grid.is_walkable(cell) {
                return Err(InterpolatedPathBuildError::PointNotWalkable { index, point, cell });
            }
        }

        let mut cost = 0.0;
        for (index, pair) in points.windows(2).enumerate() {
            let segment_cost = interpolated_segment_cost(grid, pair[0], pair[1], cost_model)
                .ok_or(InterpolatedPathBuildError::SegmentNotWalkable {
                    index,
                    start: pair[0],
                    end: pair[1],
                })?;
            if !segment_cost.is_finite() || !(cost + segment_cost).is_finite() {
                return Err(InterpolatedPathBuildError::NonFiniteCost { index, cost_model });
            }
            cost += segment_cost;
        }

        Self::from_points(points, cost)
    }

    /// Ordered continuous vertices from start through the path end (inclusive).
    #[must_use]
    pub fn points(&self) -> &[Point2] {
        &self.points
    }

    /// First path vertex (request start for well-formed outcomes).
    #[must_use]
    pub fn start(&self) -> Point2 {
        self.points[0]
    }

    /// Last path vertex (goal, partial target, or fallback endpoint).
    #[must_use]
    pub fn goal(&self) -> Point2 {
        self.points[self.points.len() - 1]
    }

    /// Stored cost, either supplied to [`Self::from_points`] or derived at
    /// construction time. Later grid edits do not reprice the path.
    #[must_use]
    pub const fn cost(&self) -> f64 {
        self.cost
    }
}

/// Work counters for one interpolated search or replan (solver-local).
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize)]
pub struct InterpolatedSearchStats {
    /// Nodes expanded or visited during the search/replan step.
    pub visited_nodes: usize,
}

/// Distinguishes a goal-reaching path from a partial or fallback path.
/// All three count as found in [`SearchOutcome`]; only [`Self::Found`]
/// reaches the requested goal.
#[derive(Debug, Clone, PartialEq)]
pub enum InterpolatedPathOutcome {
    /// Continuous path reaches the goal.
    Found(InterpolatedPath),
    /// Goal unreachable; path ends at the best partial target cell.
    PartialPath(InterpolatedPath),
    /// Degenerate partial path (typically start-only) used as last resort.
    Fallback(InterpolatedPath),
}

/// Failure to validate endpoints, access a stored request or build a path.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum InterpolatedSearchError {
    /// Start does not map to a walkable in-bounds cell.
    InvalidStart { point: Point2 },
    /// Goal does not map to a walkable in-bounds cell.
    InvalidGoal { point: Point2 },
    /// `replan` has no stored grid and request to search.
    NotInitialized,
    /// Path materialization failed after a search candidate was produced.
    PathBuild { source: InterpolatedPathBuildError },
}

impl fmt::Display for InterpolatedSearchError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidStart { point } => {
                write!(formatter, "invalid interpolated start: {point:?}")
            }
            Self::InvalidGoal { point } => {
                write!(formatter, "invalid interpolated goal: {point:?}")
            }
            Self::NotInitialized => {
                formatter.write_str("interpolated replanner is not initialized")
            }
            Self::PathBuild { source } => write!(formatter, "interpolated path build: {source}"),
        }
    }
}

impl Error for InterpolatedSearchError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::PathBuild { source } => Some(source),
            Self::InvalidStart { .. } | Self::InvalidGoal { .. } | Self::NotInitialized => None,
        }
    }
}

impl From<InterpolatedPathBuildError> for InterpolatedSearchError {
    fn from(source: InterpolatedPathBuildError) -> Self {
        Self::PathBuild { source }
    }
}

/// Grid-owned adapter for an interpolated found/no-path outcome.
///
/// The shared [`SearchOutcome::is_found`] is true even for partial and
/// fallback paths. Check [`Self::path_outcome`] for the path kind before
/// treating its endpoint as the requested goal.
#[repr(transparent)]
#[derive(Debug, Clone, PartialEq)]
pub struct InterpolatedSearchOutcome(
    SearchOutcome<InterpolatedPathOutcome, InterpolatedSearchStats>,
);
/// Interpolated outcome or an initialization, endpoint or path construction error.
pub type InterpolatedSearchResult = Result<InterpolatedSearchOutcome, InterpolatedSearchError>;

/// Discriminant for [`InterpolatedPathOutcome`] without owning the path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InterpolatedPathOutcomeKind {
    /// Full path to the goal.
    Found,
    /// Best reachable approach toward an unreachable goal.
    PartialPath,
    /// Start-only or otherwise degenerate fallback path.
    Fallback,
}

/// Borrowed view of a successful interpolated path plus its stats.
///
/// Produced by [`InterpolatedSearchOutcome::path_outcome`]; never constructed
/// for `NoPath` outcomes.
#[derive(Debug, Clone, Copy)]
pub struct InterpolatedPathOutcomeRef<'a> {
    kind: InterpolatedPathOutcomeKind,
    path: &'a InterpolatedPath,
    stats: &'a InterpolatedSearchStats,
}

impl<'a> InterpolatedPathOutcomeRef<'a> {
    /// Returns the path-quality discriminant.
    #[must_use]
    pub const fn kind(&self) -> InterpolatedPathOutcomeKind {
        self.kind
    }

    /// Maps this outcome onto the fixture/oracle expected-kind enum.
    ///
    /// Never returns [`InterpolatedExpectedKind::NoPath`] or the invalid
    /// endpoint kinds; those apply only to full search outcomes.
    #[must_use]
    pub fn expected_kind(&self) -> InterpolatedExpectedKind {
        match self.kind {
            InterpolatedPathOutcomeKind::Found => InterpolatedExpectedKind::Found,
            InterpolatedPathOutcomeKind::PartialPath => InterpolatedExpectedKind::PartialPath,
            InterpolatedPathOutcomeKind::Fallback => InterpolatedExpectedKind::Fallback,
        }
    }

    /// Borrows the path regardless of whether it reaches the requested goal.
    #[must_use]
    pub const fn path(&self) -> &'a InterpolatedPath {
        self.path
    }

    /// Returns the work counters for the search/replan that produced this path.
    #[must_use]
    pub const fn stats(&self) -> &'a InterpolatedSearchStats {
        self.stats
    }

    /// Reprices the same geometry on `grid` without changing its stored cost.
    ///
    /// Returns `None` if a vertex or segment is no longer walkable.
    #[must_use]
    pub fn derived_cost(
        &self,
        grid: &Grid,
        cost_model: InterpolatedTraversalCostModel,
    ) -> Option<f64> {
        interpolated_path_cost(grid, self.path.points(), cost_model)
    }

    /// Returns the number of continuous vertices on the path (witness length).
    #[must_use]
    pub fn witness_points(&self) -> usize {
        self.path.points().len()
    }
}

impl InterpolatedPathOutcome {
    /// Returns the path-quality discriminant without cloning the path.
    #[must_use]
    pub const fn kind(&self) -> InterpolatedPathOutcomeKind {
        match self {
            Self::Found(_) => InterpolatedPathOutcomeKind::Found,
            Self::PartialPath(_) => InterpolatedPathOutcomeKind::PartialPath,
            Self::Fallback(_) => InterpolatedPathOutcomeKind::Fallback,
        }
    }

    /// Returns the path for any successful quality kind.
    #[must_use]
    pub const fn path(&self) -> &InterpolatedPath {
        match self {
            Self::Found(path) | Self::PartialPath(path) | Self::Fallback(path) => path,
        }
    }
}

/// Found outcome with a goal-reaching continuous path.
pub(crate) fn interpolated_found(
    path: InterpolatedPath,
    visited_nodes: usize,
) -> InterpolatedSearchResult {
    Ok(InterpolatedSearchOutcome::found(
        InterpolatedPathOutcome::Found(path),
        InterpolatedSearchStats { visited_nodes },
    ))
}

/// Path-bearing partial outcome (best incomplete route toward the goal).
pub(crate) fn interpolated_partial(
    path: InterpolatedPath,
    visited_nodes: usize,
) -> InterpolatedSearchResult {
    Ok(InterpolatedSearchOutcome::found(
        InterpolatedPathOutcome::PartialPath(path),
        InterpolatedSearchStats { visited_nodes },
    ))
}

/// Start-only fallback when the start cell is the best reachable target.
pub(crate) fn interpolated_fallback(
    path: InterpolatedPath,
    visited_nodes: usize,
) -> InterpolatedSearchResult {
    Ok(InterpolatedSearchOutcome::found(
        InterpolatedPathOutcome::Fallback(path),
        InterpolatedSearchStats { visited_nodes },
    ))
}

/// Valid request for which the search produced no path of any quality.
pub(crate) const fn interpolated_not_found(visited_nodes: usize) -> InterpolatedSearchResult {
    Ok(InterpolatedSearchOutcome::no_path(
        InterpolatedSearchStats { visited_nodes },
    ))
}

impl InterpolatedSearchOutcome {
    /// Creates a path-bearing interpolated outcome.
    #[must_use]
    pub const fn found(path: InterpolatedPathOutcome, stats: InterpolatedSearchStats) -> Self {
        Self(SearchOutcome::found(path, stats))
    }

    /// Creates an interpolated outcome where no path was available.
    #[must_use]
    pub const fn no_path(stats: InterpolatedSearchStats) -> Self {
        Self(SearchOutcome::no_path(stats))
    }

    /// Borrows the underlying shared search outcome.
    #[must_use]
    pub const fn as_search_outcome(
        &self,
    ) -> &SearchOutcome<InterpolatedPathOutcome, InterpolatedSearchStats> {
        &self.0
    }

    /// Consumes this adapter and returns the underlying shared search outcome.
    #[must_use]
    pub fn into_search_outcome(
        self,
    ) -> SearchOutcome<InterpolatedPathOutcome, InterpolatedSearchStats> {
        self.0
    }

    /// Returns the path cost when a path outcome is present.
    #[must_use]
    pub fn cost(&self) -> Option<f64> {
        self.path().map(|outcome| outcome.path().cost())
    }

    /// Maps this search outcome onto the fixture/oracle expected-kind enum.
    ///
    /// `NoPath` becomes [`InterpolatedExpectedKind::NoPath`]; found outcomes
    /// preserve found / partial / fallback quality.
    #[must_use]
    pub fn expected_kind(&self) -> InterpolatedExpectedKind {
        match self.path() {
            Some(path) => match path {
                InterpolatedPathOutcome::Found(_) => InterpolatedExpectedKind::Found,
                InterpolatedPathOutcome::PartialPath(_) => InterpolatedExpectedKind::PartialPath,
                InterpolatedPathOutcome::Fallback(_) => InterpolatedExpectedKind::Fallback,
            },
            None => InterpolatedExpectedKind::NoPath,
        }
    }

    /// Borrows the path outcome when the search found a path of any quality.
    #[must_use]
    pub fn path_outcome(&self) -> Option<InterpolatedPathOutcomeRef<'_>> {
        self.path().map(|path| InterpolatedPathOutcomeRef {
            kind: path.kind(),
            path: path.path(),
            stats: self.stats(),
        })
    }
}

impl std::ops::Deref for InterpolatedSearchOutcome {
    type Target = SearchOutcome<InterpolatedPathOutcome, InterpolatedSearchStats>;

    fn deref(&self) -> &Self::Target {
        self.as_search_outcome()
    }
}

impl From<SearchOutcome<InterpolatedPathOutcome, InterpolatedSearchStats>>
    for InterpolatedSearchOutcome
{
    fn from(outcome: SearchOutcome<InterpolatedPathOutcome, InterpolatedSearchStats>) -> Self {
        Self(outcome)
    }
}

impl From<InterpolatedSearchOutcome>
    for SearchOutcome<InterpolatedPathOutcome, InterpolatedSearchStats>
{
    fn from(outcome: InterpolatedSearchOutcome) -> Self {
        outcome.into_search_outcome()
    }
}

/// Replans between fractional endpoints after edits to discrete cells.
///
/// Cell and cost edits leave the endpoints fixed. Implementations of
/// [`InterpolatedMovingGoalReplanner`] also accept goal changes between
/// searches. Inspect [`InterpolatedPathOutcome`] before treating a returned
/// path as a route to the goal.
pub trait InterpolatedGridReplanner {
    /// Stable algorithm label for capture reports and solver identity.
    fn name(&self) -> &'static str;

    /// Starts a new search. Field D* stores the snapshot and request before
    /// validation, so an endpoint error does not restore the previous request.
    fn initialize(
        &mut self,
        grid: &Grid,
        request: InterpolatedSearchRequest,
    ) -> InterpolatedSearchResult;

    /// Changes walkability without moving either endpoint. Field D* ignores
    /// out-of-bounds edits.
    fn update_cell(&mut self, point: Point, cell: Cell);

    /// Set the cost per unit length inside an open cell on the snapshot.
    ///
    /// # Errors
    ///
    /// On an initialized snapshot, returns [`GridEditError`] for a zero cost,
    /// an out-of-bounds point or a blocked cell.
    fn update_cost(&mut self, point: Point, cost: usize) -> Result<(), GridEditError>;

    /// Revalidates both endpoints and searches the edited snapshot. Without
    /// a stored grid and request, returns [`InterpolatedSearchError::NotInitialized`].
    fn replan(&mut self) -> InterpolatedSearchResult;
}

/// Changes the fractional goal without discarding edits to the grid snapshot.
///
/// The next [`InterpolatedGridReplanner::replan`] validates the latest goal
/// against the edited grid. The start stays fixed until reinitialization.
pub trait InterpolatedMovingGoalReplanner: InterpolatedGridReplanner {
    /// Replaces the stored goal. Only the last update is used by the next replan.
    fn update_goal(&mut self, goal: Point2);
}

/// Connectivity probe for fractional endpoints mapped onto discrete cells.
///
/// Produced by [`query_interpolated_grid`]; does not construct a continuous path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InterpolatedQueryResult {
    /// Both endpoints map to walkable cells that are 4-connected.
    Connected { start_cell: Point, goal_cell: Point },
    /// Both endpoints map, but no 4-connected discrete path exists.
    NoPath { start_cell: Point, goal_cell: Point },
    /// Start is non-finite, out of bounds, or blocked.
    InvalidStart,
    /// Goal is non-finite, out of bounds, or blocked.
    InvalidGoal,
}

/// Maps fractional start/goal onto cells and tests 4-connected reachability.
#[must_use]
pub fn query_interpolated_grid(
    grid: &Grid,
    request: InterpolatedSearchRequest,
) -> InterpolatedQueryResult {
    let Some(start_cell) = interpolated_point_to_cell(grid, request.start) else {
        return InterpolatedQueryResult::InvalidStart;
    };
    let Some(goal_cell) = interpolated_point_to_cell(grid, request.goal) else {
        return InterpolatedQueryResult::InvalidGoal;
    };

    if interpolated_cells_connected(grid, start_cell, goal_cell) {
        InterpolatedQueryResult::Connected {
            start_cell,
            goal_cell,
        }
    } else {
        InterpolatedQueryResult::NoPath {
            start_cell,
            goal_cell,
        }
    }
}

/// Sums segment costs in path order. A single walkable point costs zero;
/// an empty path, invalid point or invalid segment returns `None`.
#[must_use]
pub fn interpolated_path_cost(
    grid: &Grid,
    points: &[Point2],
    cost_model: InterpolatedTraversalCostModel,
) -> Option<f64> {
    if points.is_empty() {
        return None;
    }
    if points.len() == 1 {
        return interpolated_point_to_cell(grid, points[0]).map(|_| 0.0);
    }

    points.windows(2).try_fold(0.0, |acc, pair| {
        interpolated_segment_cost(grid, pair[0], pair[1], cost_model).map(|cost| acc + cost)
    })
}

/// Prices a segment by splitting it at grid lines in travel order.
///
/// Both endpoints and each interval midpoint must map to walkable cells or
/// the result is `None`. A corner touch adds no interval in either side cell;
/// this is not a test of 4-connected reachability.
#[must_use]
pub fn interpolated_segment_cost(
    grid: &Grid,
    start: Point2,
    end: Point2,
    cost_model: InterpolatedTraversalCostModel,
) -> Option<f64> {
    match cost_model {
        InterpolatedTraversalCostModel::CellLengthWeightedV0 => {
            interpolated_segment_cost_cell_length_weighted_v0(grid, start, end)
        }
    }
}

/// Expected outcome kind asserted by interpolated replan fixtures and oracles.
///
/// Encodes [`InterpolatedPathOutcome`], `NoPath` and invalid endpoints.
/// Initialization and path construction errors have no corresponding kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum InterpolatedExpectedKind {
    /// Full continuous path to the goal.
    Found,
    /// Best partial path toward an unreachable goal.
    PartialPath,
    /// Degenerate fallback path.
    Fallback,
    /// No path of any quality was produced.
    NoPath,
    /// Start failed discrete mapping / walkability checks.
    InvalidStart,
    /// Goal failed discrete mapping / walkability checks.
    InvalidGoal,
}

/// Routes toward a disconnected goal using a shortest-hop cell path.
///
/// The target is the reachable cell center nearest the fractional goal.
/// For distances within `1e-9`, fewer hops win, then row-major order.
/// Traversal costs affect the reported cost, not route selection. If the
/// start cell wins, the path contains only the fractional start. Connected
/// pairs return `Ok(None)`.
///
/// # Errors
///
/// Returns [`InterpolatedSearchError`] when an endpoint is invalid or the selected
/// partial route cannot be represented as a valid interpolated path.
pub fn best_partial_interpolated_path(
    grid: &Grid,
    request: InterpolatedSearchRequest,
    cost_model: InterpolatedTraversalCostModel,
) -> Result<Option<InterpolatedPath>, InterpolatedSearchError> {
    let Some(start_cell) = interpolated_point_to_cell(grid, request.start) else {
        return Err(InterpolatedSearchError::InvalidStart {
            point: request.start,
        });
    };
    let Some(goal_cell) = interpolated_point_to_cell(grid, request.goal) else {
        return Err(InterpolatedSearchError::InvalidGoal {
            point: request.goal,
        });
    };
    if interpolated_cells_connected(grid, start_cell, goal_cell) {
        return Ok(None);
    }

    partial_path_from_cell(grid, request, start_cell, cost_model)
}

/// Partial or start-only result for endpoints that the caller has validated and
/// found disconnected. It always reports zero visits.
pub(crate) fn disconnected_interpolated_outcome(
    grid: &Grid,
    request: InterpolatedSearchRequest,
    start_cell: Point,
    cost_model: InterpolatedTraversalCostModel,
) -> InterpolatedSearchResult {
    match partial_path_from_cell(grid, request, start_cell, cost_model)? {
        Some(path) if path.points().len() == 1 => interpolated_fallback(path, 0),
        Some(path) => interpolated_partial(path, 0),
        None => interpolated_not_found(0),
    }
}

fn partial_path_from_cell(
    grid: &Grid,
    request: InterpolatedSearchRequest,
    start_cell: Point,
    cost_model: InterpolatedTraversalCostModel,
) -> Result<Option<InterpolatedPath>, InterpolatedSearchError> {
    // A sealed start has no other partial target. Keep its fractional position.
    let mut isolated = true;
    grid.for_each_neighbor4(start_cell, |_, _| isolated = false);
    if isolated {
        return Ok(Some(InterpolatedPath::from_points(
            vec![request.start],
            0.0,
        )?));
    }

    let (parents, lengths) = reachable_interpolated_cells(grid, start_cell);
    let Some(mut cursor) = select_partial_target(grid, request, &lengths) else {
        return Ok(None);
    };

    let mut points = Vec::with_capacity(lengths[cursor]);
    while lengths[cursor] > 1 {
        points.push(interpolated_cell_center(grid.point_from_index(cursor)));
        cursor = parents[cursor];
    }
    points.push(request.start);
    points.reverse();
    points.dedup_by(|a, b| same_interpolated_point(*a, *b));

    InterpolatedPath::from_points_on_grid(grid, points, cost_model)
        .map(Some)
        .map_err(Into::into)
}

/// Returns the start-only result of [`best_partial_interpolated_path`], if any.
/// The start cell can be the closest target even when other cells are reachable.
///
/// # Errors
///
/// Returns [`InterpolatedSearchError`] when an endpoint is invalid or partial-path
/// construction fails.
pub fn best_fallback_interpolated_path(
    grid: &Grid,
    request: InterpolatedSearchRequest,
    cost_model: InterpolatedTraversalCostModel,
) -> Result<Option<InterpolatedPath>, InterpolatedSearchError> {
    let Some(path) = best_partial_interpolated_path(grid, request, cost_model)? else {
        return Ok(None);
    };
    Ok((path.points().len() == 1).then_some(path))
}

// Even a half-cell crossing must remain distinct under the interval merge rule.
pub(crate) fn distinct_center_crossings(grid: &Grid) -> bool {
    (grid.width().max(grid.height()) as f64) * INTERPOLATED_EPSILON < 0.25
}

// Read prices in travel order, including both half-cells. Keep the same
// normalized intervals as the general segment probe so rounding agrees.
pub(crate) fn center_segment_cost(
    length: usize,
    mut price: impl FnMut() -> Option<usize>,
) -> Option<f64> {
    let total_length = length as f64;
    let mut cost = 0.0;
    let mut start_t = 0.0;
    // All half-integer crossings are exact within distinct_center_crossings.
    let mut crossing = 0.5;
    for _ in 0..length {
        let end_t = crossing / total_length;
        cost += total_length * (end_t - start_t) * price()? as f64;
        start_t = end_t;
        crossing += 1.0;
    }
    Some(cost + total_length * (1.0 - start_t) * price()? as f64)
}

pub(crate) fn axis_center_cost(grid: &Grid, from: Point, to: Point) -> Option<f64> {
    // The validated endpoints bound every index along this row or column.
    debug_assert!(from.x == to.x || from.y == to.y);
    let mut index = from.y * grid.width() + from.x;
    let stride = if from.y == to.y {
        to.x.cmp(&from.x) as isize
    } else {
        to.y.cmp(&from.y) as isize * grid.width() as isize
    };
    center_segment_cost(from.x.abs_diff(to.x) + from.y.abs_diff(to.y), || {
        let price = grid.traversal_cost_at_index(index);
        index = index.wrapping_add_signed(stride);
        price
    })
}

fn interpolated_segment_cost_cell_length_weighted_v0(
    grid: &Grid,
    start: Point2,
    end: Point2,
) -> Option<f64> {
    let from = interpolated_point_to_cell(grid, start)?;
    let to = interpolated_point_to_cell(grid, end)?;

    let total_length = start.distance_to(end);
    if total_length <= INTERPOLATED_EPSILON {
        return Some(0.0);
    }

    // Center-to-center axis edges cross one cell per interval.
    if distinct_center_crossings(grid)
        && (start.x == end.x || start.y == end.y)
        && start == interpolated_cell_center(from)
        && end == interpolated_cell_center(to)
    {
        return axis_center_cost(grid, from, to);
    }

    // If both endpoints lie in one row or column, one crossing stream is
    // empty. Otherwise the streams must be merged in travel order.
    let xs = axis_crossings(start.x, end.x, from.x, to.x);
    let ys = axis_crossings(start.y, end.y, from.y, to.y);
    let mut start_t = 0.0;
    let mut cost = 0.0;
    let mut add_interval = |end_t: f64| {
        // Keep the first parameter in each epsilon group, including corners.
        if end_t - start_t > INTERPOLATED_EPSILON {
            let midpoint = interpolate_segment(start, end, (start_t + end_t) / 2.0);
            // Validated endpoints bound the midpoint to nonnegative coordinates.
            let cell = Point::new(midpoint.x as usize, midpoint.y as usize);
            let traversal_cost = grid.traversal_cost(cell)? as f64;
            cost += total_length * (end_t - start_t) * traversal_cost;
            start_t = end_t;
        }
        Some(())
    };
    if from.x == to.x || from.y == to.y {
        xs.chain(ys).try_for_each(&mut add_interval)?;
    } else {
        let mut xs = xs.peekable();
        let mut ys = ys.peekable();
        while let (Some(&tx), Some(&ty)) = (xs.peek(), ys.peek()) {
            add_interval(tx.min(ty))?;
            if tx <= ty {
                xs.next();
            }
            if ty <= tx {
                ys.next();
            }
        }
        xs.chain(ys).try_for_each(&mut add_interval)?;
    }
    add_interval(1.0)?;
    Some(cost)
}

fn axis_crossings(start: f64, end: f64, from: usize, to: usize) -> impl Iterator<Item = f64> {
    let delta = end - start;
    let count = if delta.abs() > INTERPOLATED_EPSILON {
        from.abs_diff(to)
    } else {
        0
    };
    (0..count).filter_map(move |i| {
        let boundary = if from < to { from + i + 1 } else { from - i };
        let t = (boundary as f64 - start) / delta;
        (t > INTERPOLATED_EPSILON && t < 1.0 - INTERPOLATED_EPSILON).then_some(t)
    })
}

pub(crate) fn interpolated_point_to_cell(grid: &Grid, point: Point2) -> Option<Point> {
    if !point.x.is_finite() || !point.y.is_finite() {
        return None;
    }
    if point.x < 0.0
        || point.y < 0.0
        || point.x >= grid.width() as f64
        || point.y >= grid.height() as f64
    {
        return None;
    }

    let cell = Point::new(point.x.floor() as usize, point.y.floor() as usize);
    grid.is_walkable(cell).then_some(cell)
}

fn reachable_interpolated_cells(grid: &Grid, start: Point) -> (Vec<usize>, Vec<usize>) {
    let mut parents = vec![0; grid.cell_count()];
    // Path lengths count the start, so zero marks an undiscovered cell.
    let mut lengths = vec![0; grid.cell_count()];
    let mut queue = VecDeque::from([start]);
    let start_index = grid
        .index_of(start)
        .expect("start point should index into the grid");
    lengths[start_index] = 1;

    while let Some(point) = queue.pop_front() {
        let point_index = grid
            .index_of(point)
            .expect("reachable point should index into the grid");
        let length = lengths[point_index];
        grid.for_each_neighbor4(point, |neighbor, neighbor_index| {
            if lengths[neighbor_index] == 0 {
                parents[neighbor_index] = point_index;
                lengths[neighbor_index] = length + 1;
                queue.push_back(neighbor);
            }
        });
    }

    (parents, lengths)
}

fn select_partial_target(
    grid: &Grid,
    request: InterpolatedSearchRequest,
    lengths: &[usize],
) -> Option<usize> {
    let mut best = None;
    let mut best_distance = f64::INFINITY;
    let mut best_length = usize::MAX;

    // BFS only discovers walkable cells. Row-major order breaks equal-length ties.
    for (index, &length) in lengths.iter().enumerate() {
        if length == 0 {
            continue;
        }
        let point = grid.point_from_index(index);
        let distance = interpolated_cell_center(point).distance_to(request.goal);
        if distance + INTERPOLATED_EPSILON < best_distance
            || ((distance - best_distance).abs() <= INTERPOLATED_EPSILON && length < best_length)
        {
            best = Some(index);
            best_distance = distance;
            best_length = length;
        }
    }

    best
}

fn interpolated_cell_center(point: Point) -> Point2 {
    Point2::new(point.x as f64 + 0.5, point.y as f64 + 0.5)
}

fn same_interpolated_point(left: Point2, right: Point2) -> bool {
    (left.x - right.x).abs() <= INTERPOLATED_EPSILON
        && (left.y - right.y).abs() <= INTERPOLATED_EPSILON
}

/// Tests 4-connected reachability between two cells the caller knows are
/// walkable, such as results of `interpolated_point_to_cell`.
pub(crate) fn interpolated_cells_connected(grid: &Grid, start: Point, goal: Point) -> bool {
    if start == goal {
        return true;
    }
    // Without an index is_reachable defaults to true. Only a rejection is final.
    if !grid.is_reachable(start, goal) {
        return false;
    }

    // An open row followed by an open column proves four-way connectivity.
    // Walk from the start so even a long blocked corridor can fail early.
    let dx = goal.x.cmp(&start.x) as isize;
    let dy = goal.y.cmp(&start.y) as isize;
    let mut cell = start;
    while cell != goal {
        if cell.x != goal.x {
            cell.x = cell.x.wrapping_add_signed(dx);
        } else {
            cell.y = cell.y.wrapping_add_signed(dy);
        }
        if !grid.is_walkable(cell) {
            break;
        }
    }
    if cell == goal {
        return true;
    }
    if grid.width() == 1 || grid.height() == 1 {
        return false;
    }

    let mut seen = vec![false; grid.cell_count()];
    let mut frontier = VecDeque::from([start]);
    let start_index = (start.y * grid.width()) + start.x;
    seen[start_index] = true;

    while let Some(cell) = frontier.pop_front() {
        if cell == goal {
            return true;
        }

        grid.for_each_neighbor4(cell, |neighbor, index| {
            if !seen[index] {
                seen[index] = true;
                frontier.push_back(neighbor);
            }
        });
    }

    false
}

fn interpolate_segment(start: Point2, end: Point2, t: f64) -> Point2 {
    Point2::new(
        start.x + ((end.x - start.x) * t),
        start.y + ((end.y - start.y) * t),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        Cell, InterpolatedGridReplanner, InterpolatedMovingGoalReplanner, SearchOutcome,
        algorithms::field_d_star::FieldDStar, best_partial_interpolated_path,
        interpolated_path_cost,
    };

    const EPSILON: f64 = 1e-9;

    #[test]
    fn field_d_star_improves_a_weighted_label_and_keeps_the_first_equal_detour() {
        let mut grid = Grid::new(9, 7).unwrap();
        let request =
            InterpolatedSearchRequest::new(Point2::new(0.25, 3.25), Point2::new(8.75, 3.75));
        let mut planner = FieldDStar::new();
        let direct = planner.initialize(&grid, request).unwrap();
        assert_eq!(
            direct.path_outcome().unwrap().path().points(),
            &[request.start, request.goal]
        );

        for y in 1..6 {
            let middle = Point::new(4, y);
            grid.set_traversal_cost(middle, 16).unwrap();
            planner.update_cost(middle, 16).unwrap();
        }
        let result = planner.replan().unwrap();
        let outcome = result.path_outcome().unwrap();
        assert_eq!(
            outcome.path().points(),
            &[
                request.start,
                Point2::new(0.5, 3.5),
                Point2::new(0.5, 0.5),
                Point2::new(8.5, 0.5),
                Point2::new(8.5, 3.5),
                request.goal,
            ]
        );
        assert!((outcome.path().cost() - (14.0 + 0.5_f64.sqrt())).abs() < EPSILON);
        let model = InterpolatedTraversalCostModel::CellLengthWeightedV0;
        assert_eq!(outcome.derived_cost(&grid, model), result.cost());
    }

    #[test]
    fn field_d_star_goes_around_the_only_wall() {
        let grid = Grid::try_from_rows(["...", ".#."]).unwrap();
        let request =
            InterpolatedSearchRequest::new(Point2::new(2.25, 1.25), Point2::new(0.25, 1.75));
        let result = FieldDStar::new().initialize(&grid, request).unwrap();
        // Two off-center endpoints outnumber the one wall in the center graph.
        assert_eq!(
            result.path_outcome().unwrap().path().points(),
            &[
                request.start,
                Point2::new(2.5, 1.5),
                Point2::new(2.5, 0.5),
                Point2::new(0.5, 0.5),
                Point2::new(0.5, 1.5),
                request.goal,
            ]
        );
    }

    #[test]
    fn field_d_star_breaks_long_detour_ties_in_row_order() {
        let mut grid = Grid::new(65, 3).unwrap();
        for x in 1..64 {
            grid.set_cell(Point::new(x, 1), Cell::Blocked).unwrap();
        }
        let request = InterpolatedSearchRequest::new(Point2::new(0.5, 1.5), Point2::new(64.5, 1.5));
        let mut planner = FieldDStar::new();
        let result = planner.initialize(&grid, request).unwrap();
        let outcome = result.path_outcome().unwrap();
        assert_eq!(outcome.stats().visited_nodes, 132);
        assert_eq!(outcome.path().cost(), 66.0);
        assert_eq!(
            outcome.path().points(),
            &[
                request.start,
                Point2::new(0.5, 0.5),
                Point2::new(64.5, 0.5),
                request.goal,
            ]
        );
    }

    #[test]
    fn center_edges_keep_the_same_rounding_as_parallel_segments() {
        let mut grid = Grid::new(2, 6).unwrap();
        for (y, weight) in [1, 6, 3, 9, 12, 1].into_iter().enumerate() {
            grid.set_traversal_cost(Point::new(1, y), weight).unwrap();
        }
        let model = InterpolatedTraversalCostModel::CellLengthWeightedV0;
        for (a, b) in [(0.5, 5.5), (5.5, 0.5)] {
            let cost = |x| {
                interpolated_segment_cost(&grid, Point2::new(x, a), Point2::new(x, b), model)
                    .unwrap()
            };
            assert!((cost(1.5) - 31.0).abs() < EPSILON);
            assert_eq!(cost(1.5).to_bits(), cost(1.25).to_bits());
        }
    }

    #[test]
    fn weighted_segment_interleaves_row_and_column_crossings_in_both_directions() {
        let mut grid = Grid::new(4, 3).unwrap();
        grid.set_traversal_cost(Point::new(2, 0), 4).unwrap();
        grid.set_traversal_cost(Point::new(1, 1), 3).unwrap();
        let a = Point2::new(3.5, 0.5);
        let b = Point2::new(0.5, 2.5);
        // The segment spends 1/12 of its length in (2, 0) and 1/4 in (1, 1).
        let expected = 13_f64.sqrt() * (1.0 + 3.0 / 12.0 + 2.0 / 4.0);
        let model = InterpolatedTraversalCostModel::CellLengthWeightedV0;
        for (start, end) in [(a, b), (b, a)] {
            let cost = interpolated_segment_cost(&grid, start, end, model).unwrap();
            assert!((cost - expected).abs() < EPSILON);
        }
    }

    #[test]
    fn on_grid_path_build_reports_precise_validation_variants() {
        let mut grid = Grid::new(3, 1).expect("grid dimensions are valid");
        let cost_model = InterpolatedTraversalCostModel::CellLengthWeightedV0;

        assert_eq!(
            InterpolatedPath::from_points_on_grid(&grid, Vec::new(), cost_model),
            Err(InterpolatedPathBuildError::Empty)
        );

        let non_finite = Point2::new(f64::NAN, 0.5);
        assert!(matches!(
            InterpolatedPath::from_points_on_grid(&grid, vec![non_finite], cost_model),
            Err(InterpolatedPathBuildError::NonFinitePoint { index: 0, point })
                if point.x.is_nan() && point.y == 0.5
        ));

        let outside = Point2::new(3.0, 0.5);
        assert_eq!(
            InterpolatedPath::from_points_on_grid(&grid, vec![outside], cost_model),
            Err(InterpolatedPathBuildError::PointOutOfGrid {
                index: 0,
                point: outside,
                width: 3,
                height: 1,
            })
        );

        grid.set_cell(Point::new(1, 0), Cell::Blocked)
            .expect("blocked test cell should be valid");
        let blocked = Point2::new(1.5, 0.5);
        assert_eq!(
            InterpolatedPath::from_points_on_grid(&grid, vec![blocked], cost_model),
            Err(InterpolatedPathBuildError::PointNotWalkable {
                index: 0,
                point: blocked,
                cell: Point::new(1, 0),
            })
        );

        let start = Point2::new(0.5, 0.5);
        let end = Point2::new(2.5, 0.5);
        assert_eq!(
            InterpolatedPath::from_points_on_grid(&grid, vec![start, end], cost_model),
            Err(InterpolatedPathBuildError::SegmentNotWalkable {
                index: 0,
                start,
                end,
            })
        );
    }

    #[test]
    fn partial_path_helper_distinguishes_not_applicable_from_a_path() {
        let mut grid = Grid::new(3, 1).expect("grid dimensions are valid");
        let request = InterpolatedSearchRequest::new(Point2::new(0.5, 0.5), Point2::new(2.5, 0.5));
        let cost_model = InterpolatedTraversalCostModel::CellLengthWeightedV0;

        let connected = best_partial_interpolated_path(&grid, request, cost_model)
            .expect("valid partial-path construction");
        assert!(connected.is_none(), "connected requests are not applicable");

        grid.set_cell(Point::new(1, 0), Cell::Blocked)
            .expect("barrier point should be valid");
        let partial = best_partial_interpolated_path(&grid, request, cost_model)
            .expect("valid partial-path construction")
            .expect("disconnected request should produce a partial path");
        assert_eq!(partial.points(), &[request.start]);
    }

    #[test]
    fn shared_result_surface_classifies_all_interpolated_outcomes() {
        let grid = Grid::new(2, 1).expect("grid dimensions are valid");
        let cost_model = InterpolatedTraversalCostModel::CellLengthWeightedV0;
        let path = InterpolatedPath::from_points_on_grid(
            &grid,
            vec![Point2::new(0.5, 0.5), Point2::new(1.5, 0.5)],
            cost_model,
        )
        .expect("test path should build");

        for (result, expected_kind, expected_outcome_kind, expected_visits) in [
            (
                InterpolatedSearchOutcome::found(
                    InterpolatedPathOutcome::Found(path.clone()),
                    InterpolatedSearchStats { visited_nodes: 3 },
                ),
                InterpolatedExpectedKind::Found,
                Some(InterpolatedPathOutcomeKind::Found),
                3,
            ),
            (
                InterpolatedSearchOutcome::found(
                    InterpolatedPathOutcome::PartialPath(path.clone()),
                    InterpolatedSearchStats { visited_nodes: 5 },
                ),
                InterpolatedExpectedKind::PartialPath,
                Some(InterpolatedPathOutcomeKind::PartialPath),
                5,
            ),
            (
                InterpolatedSearchOutcome::found(
                    InterpolatedPathOutcome::Fallback(path.clone()),
                    InterpolatedSearchStats { visited_nodes: 7 },
                ),
                InterpolatedExpectedKind::Fallback,
                Some(InterpolatedPathOutcomeKind::Fallback),
                7,
            ),
            (
                InterpolatedSearchOutcome::no_path(InterpolatedSearchStats { visited_nodes: 11 }),
                InterpolatedExpectedKind::NoPath,
                None,
                11,
            ),
        ] {
            assert_eq!(result.is_found(), expected_outcome_kind.is_some());
            assert_eq!(result.path().is_some(), expected_outcome_kind.is_some());
            assert_eq!(result.stats().visited_nodes, expected_visits);
            assert_eq!(result.expected_kind(), expected_kind);
            assert_eq!(result.cost(), expected_outcome_kind.map(|_| path.cost()));
            let outcome = result.path_outcome();
            assert_eq!(outcome.map(|outcome| outcome.kind()), expected_outcome_kind);

            if let Some(outcome) = outcome {
                assert_eq!(outcome.expected_kind(), expected_kind);
                assert_eq!(outcome.path().points(), path.points());
                assert_eq!(outcome.path().cost(), path.cost());
                assert_eq!(outcome.witness_points(), path.points().len());
                let derived_cost = outcome
                    .derived_cost(&grid, cost_model)
                    .expect("path-bearing outcome should derive a cost");
                assert!((derived_cost - path.cost()).abs() <= EPSILON);
            }

            let shared: SearchOutcome<InterpolatedPathOutcome, InterpolatedSearchStats> =
                result.clone().into();
            let wrapped = InterpolatedSearchOutcome::from(shared.clone());
            assert_eq!(wrapped.as_search_outcome(), &shared);
            let round_trip: SearchOutcome<InterpolatedPathOutcome, InterpolatedSearchStats> =
                wrapped.into();
            assert_eq!(round_trip, shared);
        }

        assert!(matches!(
            InterpolatedSearchError::InvalidStart {
                point: Point2::new(-1.0, 0.5),
            },
            InterpolatedSearchError::InvalidStart { .. }
        ));
        assert!(matches!(
            InterpolatedSearchError::InvalidGoal {
                point: Point2::new(2.5, 0.5),
            },
            InterpolatedSearchError::InvalidGoal { .. }
        ));
    }

    #[test]
    fn shared_result_surface_reuses_fixed_and_moving_goal_field_d_star_outputs() {
        let mut partial_grid = Grid::new(4, 1).expect("grid dimensions are valid");
        let request = InterpolatedSearchRequest::new(Point2::new(0.5, 0.5), Point2::new(3.5, 0.5));
        let mut replanner = FieldDStar::new();

        let initial = replanner
            .initialize(&partial_grid, request)
            .expect("test request should be valid");
        let initial_outcome = initial
            .path_outcome()
            .expect("initial result should expose a path outcome");
        assert_eq!(initial.expected_kind(), InterpolatedExpectedKind::Found);
        assert_eq!(initial_outcome.kind(), InterpolatedPathOutcomeKind::Found);
        assert_eq!(
            initial_outcome.derived_cost(
                &partial_grid,
                InterpolatedTraversalCostModel::CellLengthWeightedV0
            ),
            Some(initial_outcome.path().cost())
        );

        let partial_barrier = Point::new(2, 0);
        partial_grid
            .set_cell(partial_barrier, Cell::Blocked)
            .expect("partial barrier should be valid");
        replanner.update_cell(partial_barrier, Cell::Blocked);
        let partial = replanner.replan().expect("test request should be valid");
        let partial_outcome = partial
            .path_outcome()
            .expect("partial-path result should expose a path outcome");
        assert_eq!(
            partial.expected_kind(),
            InterpolatedExpectedKind::PartialPath
        );
        assert_eq!(
            partial_outcome.kind(),
            InterpolatedPathOutcomeKind::PartialPath
        );
        let derived_partial_cost = partial_outcome
            .derived_cost(
                &partial_grid,
                InterpolatedTraversalCostModel::CellLengthWeightedV0,
            )
            .expect("partial-path result should derive a cost");
        let explicit_partial_cost = interpolated_path_cost(
            &partial_grid,
            partial_outcome.path().points(),
            InterpolatedTraversalCostModel::CellLengthWeightedV0,
        )
        .expect("partial-path result should stay valid on the grid");
        assert!((derived_partial_cost - explicit_partial_cost).abs() <= EPSILON);

        replanner.update_goal(Point2::new(4.5, 0.5));
        assert_eq!(
            replanner.replan(),
            Err(InterpolatedSearchError::InvalidGoal {
                point: Point2::new(4.5, 0.5),
            })
        );

        let mut fallback_grid = Grid::new(3, 1).expect("grid dimensions are valid");
        let fallback_request =
            InterpolatedSearchRequest::new(Point2::new(0.5, 0.5), Point2::new(2.5, 0.5));
        replanner
            .initialize(&fallback_grid, fallback_request)
            .expect("test request should be valid");
        let fallback_barrier = Point::new(1, 0);
        fallback_grid
            .set_cell(fallback_barrier, Cell::Blocked)
            .expect("fallback barrier should be valid");
        replanner.update_cell(fallback_barrier, Cell::Blocked);
        let fallback = replanner.replan().expect("test request should be valid");
        let fallback_outcome = fallback
            .path_outcome()
            .expect("fallback result should expose a path outcome");
        assert_eq!(fallback.expected_kind(), InterpolatedExpectedKind::Fallback);
        assert_eq!(
            fallback_outcome.kind(),
            InterpolatedPathOutcomeKind::Fallback
        );
        assert_eq!(fallback_outcome.witness_points(), 1);

        replanner.update_goal(fallback_request.start);
        let coincident = replanner.replan().unwrap();
        assert_eq!(coincident.expected_kind(), InterpolatedExpectedKind::Found);
        assert_eq!(coincident.stats().visited_nodes, 2);
        assert_eq!(coincident.cost(), Some(0.0));
        assert_eq!(
            coincident.path_outcome().unwrap().path().points(),
            &[fallback_request.start; 2]
        );
    }
}
