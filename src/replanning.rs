//! Incremental grid replanning contracts and interpolated continuous-grid lanes.
//!
//! Discrete lane: [`GridReplanner`] — `initialize` cold-starts, `update_cell` /
//! `update_cost` apply deltas, `replan` reuses prior search state.
//!
//! Interpolated lane: [`InterpolatedGridReplanner`] — same lifecycle over
//! [`InterpolatedSearchRequest`] with fractional coordinates; [`InterpolatedMovingGoalReplanner`]
//! adds `update_goal` for moving-goal traces.

use crate::{
    ArtifactLoadError,
    grid::{Cell, Grid, GridEditError},
    point::Point,
    polygonal::Point2,
    search::{SearchOutcome, SearchRequest, SearchResult},
};
use serde::{Deserialize, Serialize};
use std::{collections::VecDeque, error::Error, fmt};

const INTERPOLATED_EPSILON: f64 = 1e-9;

/// Discrete-grid replanner: initialize once, apply cell/cost deltas, then replan.
pub trait GridReplanner {
    fn name(&self) -> &'static str;

    /// Cold-start search on the current grid snapshot.
    fn initialize(&mut self, grid: &Grid, request: SearchRequest) -> SearchResult;

    /// Record a walkability change; takes effect on the next [`Self::replan`].
    fn update_cell(&mut self, point: Point, cell: Cell);

    /// Record a traversal-cost change; takes effect on the next [`Self::replan`].
    fn update_cost(&mut self, point: Point, cost: usize) -> Result<(), GridEditError>;

    /// Recompute the shortest path, reusing prior search state when possible.
    fn replan(&mut self) -> SearchResult;
}

/// Loads the embedded discrete replan trace pack.
///
/// # Errors
///
/// Returns [`ArtifactLoadError`] when the TOML is malformed or uses an
/// unsupported format version.
pub fn load_replan_trace_pack() -> Result<UpdateTrace, ArtifactLoadError> {
    const ARTIFACT: &str = "replan trace pack";
    let manifest = include_str!("../fixtures/replan_trace_pack_v0.toml");
    let pack: UpdateTrace =
        toml::from_str(manifest).map_err(|error| ArtifactLoadError::replanning(error.into()))?;
    if pack.format_version != 1 {
        return Err(ArtifactLoadError::replanning(
            crate::ArtifactDataError::unsupported_version(ARTIFACT, pack.format_version),
        ));
    }
    Ok(pack)
}

/// Story-scale replan pack with thesis / anti-thesis families (`docs/abc-corpus-v0.md`).
///
/// # Errors
///
/// Returns [`ArtifactLoadError`] when the TOML is malformed, its version is
/// unsupported, or the story corpus is incomplete.
pub fn load_replan_story_pack() -> Result<StoryReplanPack, ArtifactLoadError> {
    const ARTIFACT: &str = "replan story pack";
    let manifest = include_str!("../fixtures/replan_story_pack_v0.toml");
    let pack: StoryReplanPack =
        toml::from_str(manifest).map_err(|error| ArtifactLoadError::replanning(error.into()))?;
    if pack.format_version != 1 {
        return Err(ArtifactLoadError::replanning(
            crate::ArtifactDataError::unsupported_version(ARTIFACT, pack.format_version),
        ));
    }
    if pack.traces.len() < 12 {
        return Err(ArtifactLoadError::invalid_replanning(
            ARTIFACT,
            "traces",
            pack.traces.len(),
        ));
    }
    Ok(pack)
}

/// Embedded discrete replan pack: shared dimensions and ordered update steps.
#[derive(Debug, Clone, Deserialize)]
pub struct UpdateTrace {
    pub pack_id: String,
    pub format_version: u32,
    pub traces: Vec<ReplanTrace>,
}

/// One discrete replan scenario: initial map, start/goal, and stepped deltas.
#[derive(Debug, Clone, Deserialize)]
pub struct ReplanTrace {
    pub trace_id: String,
    pub width: usize,
    pub height: usize,
    pub initial_start: [usize; 2],
    pub initial_goal: [usize; 2],
    #[serde(default)]
    pub initial_blocked: Vec<[usize; 2]>,
    pub steps: Vec<TraceStep>,
}

/// Discriminating replan story corpus (local-block vs rewrite / tiny).
#[derive(Debug, Clone, Deserialize)]
pub struct StoryReplanPack {
    pub pack_id: String,
    pub format_version: u32,
    pub traces: Vec<StoryReplanTrace>,
}

/// Story-tagged replan trace with family, role, and generator metadata.
#[derive(Debug, Clone, Deserialize)]
pub struct StoryReplanTrace {
    pub trace_id: String,
    pub family: String,
    pub role: String,
    #[serde(default = "default_true")]
    pub thesis: bool,
    #[serde(default = "default_open_field")]
    pub generator: String,
    pub width: usize,
    pub height: usize,
    pub start: [usize; 2],
    pub goal: [usize; 2],
    #[serde(default)]
    pub initial_blocked: Vec<[usize; 2]>,
    pub steps: Vec<TraceStep>,
}

fn default_true() -> bool {
    true
}

fn default_open_field() -> String {
    "open-field".to_string()
}

impl StoryReplanTrace {
    /// Materialize the initial grid for this story trace.
    ///
    /// # Errors
    ///
    /// Returns [`ArtifactLoadError`] when dimensions or an initially blocked
    /// point violate the grid contract.
    pub fn initial_grid(&self) -> Result<Grid, ArtifactLoadError> {
        let mut grid = Grid::new(self.width, self.height)
            .map_err(|error| ArtifactLoadError::replanning(error.into()))?;
        for point in &self.initial_blocked {
            let p = Point::new(point[0], point[1]);
            grid.set_cell(p, Cell::Blocked)
                .map_err(|error| ArtifactLoadError::replanning(error.into()))?;
        }
        Ok(grid)
    }

    #[must_use]
    pub fn request(&self) -> SearchRequest {
        SearchRequest::new(
            Point::new(self.start[0], self.start[1]),
            Point::new(self.goal[0], self.goal[1]),
        )
    }
}

/// One replan step: optional cell/cost deltas and an optional expected path cost.
#[derive(Debug, Clone, Deserialize)]
pub struct TraceStep {
    #[serde(default)]
    pub cell_updates: Vec<CellUpdate>,
    #[serde(default)]
    pub cost_updates: Vec<CostUpdate>,
    pub expected_cost: Option<usize>,
}

/// Walkability change applied between replan steps.
#[derive(Debug, Clone, Deserialize)]
pub struct CellUpdate {
    pub point: [usize; 2],
    pub cell: ReplanCellKind,
}

/// Per-cell traversal cost change applied between replan steps.
#[derive(Debug, Clone, Deserialize)]
pub struct CostUpdate {
    pub point: [usize; 2],
    pub cost: usize,
}

/// TOML/JSON encoding of open vs blocked cells in replan fixtures.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ReplanCellKind {
    Open,
    Blocked,
}

impl From<ReplanCellKind> for Cell {
    fn from(kind: ReplanCellKind) -> Self {
        match kind {
            ReplanCellKind::Open => Cell::Open,
            ReplanCellKind::Blocked => Cell::Blocked,
        }
    }
}

/// Cost model for continuous polylines over a discrete weighted grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum InterpolatedTraversalCostModel {
    /// Segment length weighted by the traversal costs of crossed cells (v0).
    CellLengthWeightedV0,
}

/// Fractional start/goal coordinates for interpolated grid search.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InterpolatedSearchRequest {
    pub start: Point2,
    pub goal: Point2,
}

impl InterpolatedSearchRequest {
    #[must_use]
    pub const fn new(start: Point2, goal: Point2) -> Self {
        Self { start, goal }
    }
}

/// Continuous polyline over a grid with an associated traversal cost.
#[derive(Debug, Clone, PartialEq)]
pub struct InterpolatedPath {
    points: Vec<Point2>,
    cost: f64,
}

/// Interpolated path construction failed.
#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum InterpolatedPathBuildError {
    #[error("interpolated paths must contain at least one point")]
    Empty,
    #[error("interpolated path point {index} is not finite: {point:?}")]
    NonFinitePoint { index: usize, point: Point2 },
    #[error("interpolated path point {index} is outside the {width}x{height} grid: {point:?}")]
    PointOutOfGrid {
        index: usize,
        point: Point2,
        width: usize,
        height: usize,
    },
    #[error("interpolated path point {index} is in blocked cell {cell:?}: {point:?}")]
    PointNotWalkable {
        index: usize,
        point: Point2,
        cell: Point,
    },
    #[error("interpolated path segment {index} is not walkable from {start:?} to {end:?}")]
    SegmentNotWalkable {
        index: usize,
        start: Point2,
        end: Point2,
    },
    #[error("interpolated path segment {index} produced a non-finite cost under {cost_model:?}")]
    NonFiniteCost {
        index: usize,
        cost_model: InterpolatedTraversalCostModel,
    },
}

impl InterpolatedPath {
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

    #[must_use]
    pub fn points(&self) -> &[Point2] {
        &self.points
    }

    #[must_use]
    pub fn start(&self) -> Point2 {
        self.points[0]
    }

    #[must_use]
    pub fn goal(&self) -> Point2 {
        self.points[self.points.len() - 1]
    }

    #[must_use]
    pub const fn cost(&self) -> f64 {
        self.cost
    }
}

/// Work counters for one interpolated search or replan.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize)]
pub struct InterpolatedSearchStats {
    pub visited_nodes: usize,
}

/// Path quality returned by an interpolated search (full, partial, or fallback).
#[derive(Debug, Clone, PartialEq)]
pub enum InterpolatedPathOutcome {
    Found(InterpolatedPath),
    PartialPath(InterpolatedPath),
    Fallback(InterpolatedPath),
}

/// Invalid interpolated-search request.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum InterpolatedSearchError {
    InvalidStart { point: Point2 },
    InvalidGoal { point: Point2 },
    NotInitialized,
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

/// Found/no-path outcome carrying an [`InterpolatedPathOutcome`] and stats.
pub type InterpolatedSearchOutcome =
    SearchOutcome<InterpolatedPathOutcome, InterpolatedSearchStats>;
/// Validation error or search outcome for the interpolated lane.
pub type InterpolatedSearchResult = Result<InterpolatedSearchOutcome, InterpolatedSearchError>;

/// Discriminant for [`InterpolatedPathOutcome`] without owning the path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InterpolatedPathOutcomeKind {
    Found,
    PartialPath,
    Fallback,
}

/// Borrowed view of a successful interpolated path plus its stats.
#[derive(Debug, Clone, Copy)]
pub struct InterpolatedPathOutcomeRef<'a> {
    kind: InterpolatedPathOutcomeKind,
    path: &'a InterpolatedPath,
    stats: &'a InterpolatedSearchStats,
}

impl<'a> InterpolatedPathOutcomeRef<'a> {
    #[must_use]
    pub const fn kind(&self) -> InterpolatedPathOutcomeKind {
        self.kind
    }

    #[must_use]
    pub fn expected_kind(&self) -> InterpolatedExpectedKind {
        match self.kind {
            InterpolatedPathOutcomeKind::Found => InterpolatedExpectedKind::Found,
            InterpolatedPathOutcomeKind::PartialPath => InterpolatedExpectedKind::PartialPath,
            InterpolatedPathOutcomeKind::Fallback => InterpolatedExpectedKind::Fallback,
        }
    }

    #[must_use]
    pub const fn path(&self) -> &'a InterpolatedPath {
        self.path
    }

    #[must_use]
    pub const fn stats(&self) -> &'a InterpolatedSearchStats {
        self.stats
    }

    #[must_use]
    pub fn derived_cost(
        &self,
        grid: &Grid,
        cost_model: InterpolatedTraversalCostModel,
    ) -> Option<f64> {
        interpolated_path_cost(grid, self.path.points(), cost_model)
    }

    #[must_use]
    pub fn witness_points(&self) -> usize {
        self.path.points().len()
    }
}

impl InterpolatedPathOutcome {
    #[must_use]
    pub const fn kind(&self) -> InterpolatedPathOutcomeKind {
        match self {
            Self::Found(_) => InterpolatedPathOutcomeKind::Found,
            Self::PartialPath(_) => InterpolatedPathOutcomeKind::PartialPath,
            Self::Fallback(_) => InterpolatedPathOutcomeKind::Fallback,
        }
    }

    #[must_use]
    pub const fn path(&self) -> &InterpolatedPath {
        match self {
            Self::Found(path) | Self::PartialPath(path) | Self::Fallback(path) => path,
        }
    }
}

pub(crate) fn interpolated_found(
    path: InterpolatedPath,
    visited_nodes: usize,
) -> InterpolatedSearchResult {
    Ok(SearchOutcome::found(
        InterpolatedPathOutcome::Found(path),
        InterpolatedSearchStats { visited_nodes },
    ))
}

pub(crate) fn interpolated_partial(
    path: InterpolatedPath,
    visited_nodes: usize,
) -> InterpolatedSearchResult {
    Ok(SearchOutcome::found(
        InterpolatedPathOutcome::PartialPath(path),
        InterpolatedSearchStats { visited_nodes },
    ))
}

pub(crate) fn interpolated_fallback(
    path: InterpolatedPath,
    visited_nodes: usize,
) -> InterpolatedSearchResult {
    Ok(SearchOutcome::found(
        InterpolatedPathOutcome::Fallback(path),
        InterpolatedSearchStats { visited_nodes },
    ))
}

pub(crate) const fn interpolated_not_found(visited_nodes: usize) -> InterpolatedSearchResult {
    Ok(SearchOutcome::no_path(InterpolatedSearchStats {
        visited_nodes,
    }))
}

impl InterpolatedSearchOutcome {
    #[must_use]
    pub fn cost(&self) -> Option<f64> {
        self.path().map(|outcome| outcome.path().cost())
    }

    #[must_use]
    pub fn expected_kind(&self) -> InterpolatedExpectedKind {
        match self {
            Self::Found { path, .. } => match path {
                InterpolatedPathOutcome::Found(_) => InterpolatedExpectedKind::Found,
                InterpolatedPathOutcome::PartialPath(_) => InterpolatedExpectedKind::PartialPath,
                InterpolatedPathOutcome::Fallback(_) => InterpolatedExpectedKind::Fallback,
            },
            Self::NoPath { .. } => InterpolatedExpectedKind::NoPath,
        }
    }

    #[must_use]
    pub fn path_outcome(&self) -> Option<InterpolatedPathOutcomeRef<'_>> {
        match self {
            Self::Found { path, stats } => Some(InterpolatedPathOutcomeRef {
                kind: path.kind(),
                path: path.path(),
                stats,
            }),
            Self::NoPath { .. } => None,
        }
    }
}

/// Continuous-coordinate replanner over a discrete grid backing store.
pub trait InterpolatedGridReplanner {
    fn name(&self) -> &'static str;

    fn initialize(
        &mut self,
        grid: &Grid,
        request: InterpolatedSearchRequest,
    ) -> InterpolatedSearchResult;

    fn update_cell(&mut self, point: Point, cell: Cell);

    fn update_cost(&mut self, point: Point, cost: usize) -> Result<(), GridEditError>;

    fn replan(&mut self) -> InterpolatedSearchResult;
}

/// Interpolated replanner lane that also accepts moving-goal updates between replans.
pub trait InterpolatedMovingGoalReplanner: InterpolatedGridReplanner {
    fn update_goal(&mut self, goal: Point2);
}

/// Connectivity probe for fractional endpoints mapped onto discrete cells.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InterpolatedQueryResult {
    Connected { start_cell: Point, goal_cell: Point },
    NoPath { start_cell: Point, goal_cell: Point },
    InvalidStart,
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

/// Total cost of a continuous polyline under `cost_model`, if every segment is valid.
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

/// Cost of one continuous segment under `cost_model`, if both ends map onto the grid.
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

/// Loads the embedded fixed-goal interpolated replan trace pack.
///
/// # Errors
///
/// Returns [`ArtifactLoadError`] when the TOML is malformed or the format
/// version is unsupported.
pub fn load_interpolated_replan_trace_pack()
-> Result<InterpolatedUpdateTracePack, ArtifactLoadError> {
    const ARTIFACT: &str = "interpolated replan trace pack";
    let manifest = include_str!("../fixtures/interpolated_replan_trace_pack_v0.toml");
    let pack: InterpolatedUpdateTracePack =
        toml::from_str(manifest).map_err(|error| ArtifactLoadError::replanning(error.into()))?;
    if pack.format_version != 1 {
        return Err(ArtifactLoadError::replanning(
            crate::ArtifactDataError::unsupported_version(ARTIFACT, pack.format_version),
        ));
    }
    Ok(pack)
}

/// Loads the embedded moving-goal interpolated replan trace pack.
///
/// # Errors
///
/// Returns [`ArtifactLoadError`] when the TOML is malformed or the format
/// version is unsupported.
pub fn load_interpolated_moving_goal_replan_trace_pack()
-> Result<InterpolatedMovingGoalTracePack, ArtifactLoadError> {
    const ARTIFACT: &str = "interpolated moving-goal replan trace pack";
    let manifest = include_str!("../fixtures/interpolated_moving_goal_replan_trace_pack_v0.toml");
    let pack: InterpolatedMovingGoalTracePack =
        toml::from_str(manifest).map_err(|error| ArtifactLoadError::replanning(error.into()))?;
    if pack.format_version != 1 {
        return Err(ArtifactLoadError::replanning(
            crate::ArtifactDataError::unsupported_version(ARTIFACT, pack.format_version),
        ));
    }
    Ok(pack)
}

/// Loads the embedded partial-path interpolated replan trace pack.
///
/// # Errors
///
/// Returns [`ArtifactLoadError`] when the TOML is malformed or the format
/// version is unsupported.
pub fn load_interpolated_partial_path_replan_trace_pack()
-> Result<InterpolatedPartialPathTracePack, ArtifactLoadError> {
    const ARTIFACT: &str = "interpolated partial-path replan trace pack";
    let manifest = include_str!("../fixtures/interpolated_partial_path_replan_trace_pack_v0.toml");
    let pack: InterpolatedPartialPathTracePack =
        toml::from_str(manifest).map_err(|error| ArtifactLoadError::replanning(error.into()))?;
    if pack.format_version != 1 {
        return Err(ArtifactLoadError::replanning(
            crate::ArtifactDataError::unsupported_version(ARTIFACT, pack.format_version),
        ));
    }
    Ok(pack)
}

/// Loads the embedded fallback interpolated replan trace pack.
///
/// # Errors
///
/// Returns [`ArtifactLoadError`] when the TOML is malformed or the format
/// version is unsupported.
pub fn load_interpolated_fallback_replan_trace_pack()
-> Result<InterpolatedFallbackTracePack, ArtifactLoadError> {
    const ARTIFACT: &str = "interpolated fallback replan trace pack";
    let manifest = include_str!("../fixtures/interpolated_fallback_replan_trace_pack_v0.toml");
    let pack: InterpolatedFallbackTracePack =
        toml::from_str(manifest).map_err(|error| ArtifactLoadError::replanning(error.into()))?;
    if pack.format_version != 1 {
        return Err(ArtifactLoadError::replanning(
            crate::ArtifactDataError::unsupported_version(ARTIFACT, pack.format_version),
        ));
    }
    Ok(pack)
}

/// Fixed-goal interpolated replan pack with a shared cost model and traces.
#[derive(Debug, Clone, Deserialize)]
pub struct InterpolatedUpdateTracePack {
    pub pack_id: String,
    pub format_version: u32,
    pub cost_model: InterpolatedTraversalCostModel,
    pub traces: Vec<InterpolatedReplanTrace>,
}

/// One fixed-goal interpolated replan scenario with fractional endpoints.
#[derive(Debug, Clone, Deserialize)]
pub struct InterpolatedReplanTrace {
    pub trace_id: String,
    pub width: usize,
    pub height: usize,
    pub initial_start: [f64; 2],
    pub initial_goal: [f64; 2],
    #[serde(default)]
    pub initial_blocked: Vec<[usize; 2]>,
    pub steps: Vec<InterpolatedTraceStep>,
}

impl InterpolatedReplanTrace {
    #[must_use]
    pub fn request(&self) -> InterpolatedSearchRequest {
        InterpolatedSearchRequest::new(
            Point2::new(self.initial_start[0], self.initial_start[1]),
            Point2::new(self.initial_goal[0], self.initial_goal[1]),
        )
    }
}

/// Expected outcome kind asserted by interpolated replan fixtures and oracles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum InterpolatedExpectedKind {
    Found,
    PartialPath,
    Fallback,
    NoPath,
    InvalidStart,
    InvalidGoal,
}

/// One fixed-goal interpolated step with expected kind, cost, and witness path.
#[derive(Debug, Clone, Deserialize)]
pub struct InterpolatedTraceStep {
    #[serde(default)]
    pub cell_updates: Vec<CellUpdate>,
    #[serde(default)]
    pub cost_updates: Vec<CostUpdate>,
    pub expected_kind: InterpolatedExpectedKind,
    pub expected_cost: Option<f64>,
    #[serde(default)]
    pub witness_path: Vec<[f64; 2]>,
}

impl InterpolatedTraceStep {
    #[must_use]
    pub fn witness_points(&self) -> Vec<Point2> {
        self.witness_path
            .iter()
            .map(|point| Point2::new(point[0], point[1]))
            .collect()
    }
}

/// Moving-goal interpolated replan pack (shared layout with partial/fallback packs).
#[derive(Debug, Clone, Deserialize)]
pub struct InterpolatedMovingGoalTracePack {
    pub pack_id: String,
    pub format_version: u32,
    pub cost_model: InterpolatedTraversalCostModel,
    pub traces: Vec<InterpolatedMovingGoalTrace>,
}

/// Partial-path pack reuses the moving-goal fixture shape with different expectations.
pub type InterpolatedPartialPathTracePack = InterpolatedMovingGoalTracePack;
/// Alias for a partial-path scenario row.
pub type InterpolatedPartialPathTrace = InterpolatedMovingGoalTrace;
/// Alias for a partial-path step row.
pub type InterpolatedPartialPathTraceStep = InterpolatedMovingGoalTraceStep;
/// Fallback pack reuses the moving-goal fixture shape with different expectations.
pub type InterpolatedFallbackTracePack = InterpolatedMovingGoalTracePack;
/// Alias for a fallback scenario row.
pub type InterpolatedFallbackTrace = InterpolatedMovingGoalTrace;
/// Alias for a fallback step row.
pub type InterpolatedFallbackTraceStep = InterpolatedMovingGoalTraceStep;

/// One moving-goal (or shared-shape) interpolated replan scenario.
#[derive(Debug, Clone, Deserialize)]
pub struct InterpolatedMovingGoalTrace {
    pub trace_id: String,
    pub width: usize,
    pub height: usize,
    pub initial_start: [f64; 2],
    pub initial_goal: [f64; 2],
    #[serde(default)]
    pub initial_blocked: Vec<[usize; 2]>,
    pub steps: Vec<InterpolatedMovingGoalTraceStep>,
}

impl InterpolatedMovingGoalTrace {
    #[must_use]
    pub fn request(&self) -> InterpolatedSearchRequest {
        InterpolatedSearchRequest::new(
            Point2::new(self.initial_start[0], self.initial_start[1]),
            Point2::new(self.initial_goal[0], self.initial_goal[1]),
        )
    }
}

/// Moving-goal step: optional goal move, map deltas, expected kind, and witness.
#[derive(Debug, Clone, Deserialize)]
pub struct InterpolatedMovingGoalTraceStep {
    #[serde(default)]
    pub cell_updates: Vec<CellUpdate>,
    #[serde(default)]
    pub cost_updates: Vec<CostUpdate>,
    #[serde(default)]
    pub goal_update: Option<[f64; 2]>,
    pub expected_kind: InterpolatedExpectedKind,
    pub expected_cost: Option<f64>,
    #[serde(default)]
    pub witness_path: Vec<[f64; 2]>,
}

impl InterpolatedMovingGoalTraceStep {
    #[must_use]
    pub fn goal_point(&self) -> Option<Point2> {
        self.goal_update
            .map(|point| Point2::new(point[0], point[1]))
    }

    #[must_use]
    pub fn witness_points(&self) -> Vec<Point2> {
        self.witness_path
            .iter()
            .map(|point| Point2::new(point[0], point[1]))
            .collect()
    }
}

/// Best partial path toward an unreachable goal: route to the closest reachable cell.
///
/// Returns `Ok(None)` when the pair is already connected or no reachable partial
/// target exists (callers should run a full search instead). Invalid endpoints are
/// returned as typed [`InterpolatedSearchError`] values.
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

    let (parents, distances) = reachable_interpolated_cells(grid, start_cell);
    let Some(target) = select_partial_target(grid, request, &distances) else {
        return Ok(None);
    };
    let Some(cell_path) = reconstruct_cell_path(grid, start_cell, target, &parents) else {
        return Ok(None);
    };

    let mut points = vec![request.start];
    for cell in cell_path.into_iter().skip(1) {
        let center = interpolated_cell_center(cell);
        if same_interpolated_point(points[points.len() - 1], center) {
            continue;
        }
        points.push(center);
    }

    InterpolatedPath::from_points_on_grid(grid, points, cost_model)
        .map(Some)
        .map_err(Into::into)
}

/// Fallback path when only the start cell is reachable (degenerate partial path).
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

fn interpolated_segment_cost_cell_length_weighted_v0(
    grid: &Grid,
    start: Point2,
    end: Point2,
) -> Option<f64> {
    interpolated_point_to_cell(grid, start)?;
    interpolated_point_to_cell(grid, end)?;

    let total_length = start.distance_to(end);
    if total_length <= INTERPOLATED_EPSILON {
        return Some(0.0);
    }

    let dx = end.x - start.x;
    let dy = end.y - start.y;
    let mut parameters = vec![0.0, 1.0];

    if dx.abs() > INTERPOLATED_EPSILON {
        for boundary in 1..grid.width() {
            let boundary = boundary as f64;
            let t = (boundary - start.x) / dx;
            if t > INTERPOLATED_EPSILON && t < 1.0 - INTERPOLATED_EPSILON {
                parameters.push(t);
            }
        }
    }

    if dy.abs() > INTERPOLATED_EPSILON {
        for boundary in 1..grid.height() {
            let boundary = boundary as f64;
            let t = (boundary - start.y) / dy;
            if t > INTERPOLATED_EPSILON && t < 1.0 - INTERPOLATED_EPSILON {
                parameters.push(t);
            }
        }
    }

    parameters.sort_by(|left, right| left.total_cmp(right));
    parameters.dedup_by(|left, right| (*left - *right).abs() <= INTERPOLATED_EPSILON);

    let mut cost = 0.0;
    for interval in parameters.windows(2) {
        let start_t = interval[0];
        let end_t = interval[1];
        if end_t - start_t <= INTERPOLATED_EPSILON {
            continue;
        }

        let midpoint = interpolate_segment(start, end, (start_t + end_t) / 2.0);
        let cell = interpolated_point_to_cell(grid, midpoint)?;
        let traversal_cost = grid.traversal_cost(cell)? as f64;
        cost += total_length * (end_t - start_t) * traversal_cost;
    }

    Some(cost)
}

fn interpolated_point_to_cell(grid: &Grid, point: Point2) -> Option<Point> {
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

fn reachable_interpolated_cells(
    grid: &Grid,
    start: Point,
) -> (Vec<Option<Point>>, Vec<Option<usize>>) {
    let mut parents = vec![None; grid.cell_count()];
    let mut distances = vec![None; grid.cell_count()];
    let mut queue = VecDeque::new();

    let start_index = grid
        .index_of(start)
        .expect("start point should index into the grid");
    distances[start_index] = Some(0);
    queue.push_back(start);

    while let Some(point) = queue.pop_front() {
        let point_index = grid
            .index_of(point)
            .expect("reachable point should index into the grid");
        let distance = distances[point_index].expect("reachable cells carry distance");
        for neighbor in grid.neighbors4(point) {
            if !grid.is_walkable(neighbor) {
                continue;
            }
            let neighbor_index = grid
                .index_of(neighbor)
                .expect("neighbor should index into the grid");
            if distances[neighbor_index].is_some() {
                continue;
            }

            parents[neighbor_index] = Some(point);
            distances[neighbor_index] = Some(distance + 1);
            queue.push_back(neighbor);
        }
    }

    (parents, distances)
}

fn select_partial_target(
    grid: &Grid,
    request: InterpolatedSearchRequest,
    distances: &[Option<usize>],
) -> Option<Point> {
    let mut best: Option<(Point, f64, usize)> = None;

    for (index, distance) in distances
        .iter()
        .copied()
        .enumerate()
        .take(grid.cell_count())
    {
        let Some(distance) = distance else {
            continue;
        };
        let point = grid.point_from_index(index);
        if !grid.is_walkable(point) {
            continue;
        }

        let goal_distance = interpolated_cell_center(point).distance_to(request.goal);
        match best {
            None => best = Some((point, goal_distance, distance)),
            Some((current_point, current_goal_distance, current_steps)) => {
                if goal_distance + INTERPOLATED_EPSILON < current_goal_distance
                    || ((goal_distance - current_goal_distance).abs() <= INTERPOLATED_EPSILON
                        && (distance < current_steps
                            || (distance == current_steps
                                && (point.y < current_point.y
                                    || (point.y == current_point.y && point.x < current_point.x)))))
                {
                    best = Some((point, goal_distance, distance));
                }
            }
        }
    }

    best.map(|(point, _, _)| point)
}

fn reconstruct_cell_path(
    grid: &Grid,
    start: Point,
    target: Point,
    parents: &[Option<Point>],
) -> Option<Vec<Point>> {
    let mut cursor = target;
    let mut path = vec![cursor];

    while cursor != start {
        let cursor_index = grid
            .index_of(cursor)
            .expect("path cursor should index into the grid");
        let parent = parents[cursor_index]?;
        cursor = parent;
        path.push(cursor);
    }

    path.reverse();
    Some(path)
}

fn interpolated_cell_center(point: Point) -> Point2 {
    Point2::new(point.x as f64 + 0.5, point.y as f64 + 0.5)
}

fn same_interpolated_point(left: Point2, right: Point2) -> bool {
    (left.x - right.x).abs() <= INTERPOLATED_EPSILON
        && (left.y - right.y).abs() <= INTERPOLATED_EPSILON
}

fn interpolated_cells_connected(grid: &Grid, start: Point, goal: Point) -> bool {
    if start == goal {
        return true;
    }

    let mut seen = vec![false; grid.cell_count()];
    let mut frontier = std::collections::VecDeque::from([start]);
    let start_index = (start.y * grid.width()) + start.x;
    seen[start_index] = true;

    while let Some(cell) = frontier.pop_front() {
        if cell == goal {
            return true;
        }

        for neighbor in grid.neighbors4(cell) {
            let index = (neighbor.y * grid.width()) + neighbor.x;
            if seen[index] {
                continue;
            }
            seen[index] = true;
            frontier.push_back(neighbor);
        }
    }

    false
}

fn interpolate_segment(start: Point2, end: Point2, t: f64) -> Point2 {
    Point2::new(
        start.x + ((end.x - start.x) * t),
        start.y + ((end.y - start.y) * t),
    )
}
