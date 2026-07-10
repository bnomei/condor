//! Incremental grid replanning contracts and interpolated continuous-grid lanes.
//!
//! Discrete lane: [`GridReplanner`] — `initialize` cold-starts, `update_cell` /
//! `update_cost` apply deltas, `replan` reuses prior search state.
//!
//! Interpolated lane: [`InterpolatedGridReplanner`] — same lifecycle over
//! [`InterpolatedSearchRequest`] with fractional coordinates; [`InterpolatedMovingGoalReplanner`]
//! adds `update_goal` for moving-goal traces.

use crate::{
    grid::{Cell, Grid, GridTraversalCostError},
    point::Point,
    polygonal::Point2,
    search::{SearchRequest, SearchResult},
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
    fn update_cost(&mut self, point: Point, cost: usize) -> Result<bool, GridTraversalCostError>;

    /// Recompute the shortest path, reusing prior search state when possible.
    fn replan(&mut self) -> SearchResult;
}

pub fn load_replan_trace_pack() -> Result<UpdateTrace, Box<dyn std::error::Error>> {
    let manifest = include_str!("../fixtures/replan_trace_pack_v0.toml");
    let pack: UpdateTrace = toml::from_str(manifest)?;
    if pack.format_version != 1 {
        return Err(format!(
            "unexpected replan trace-pack format version: {}",
            pack.format_version
        )
        .into());
    }
    Ok(pack)
}

/// Story-scale replan pack with thesis / anti-thesis families (`docs/abc-corpus-v0.md`).
pub fn load_replan_story_pack() -> Result<StoryReplanPack, Box<dyn std::error::Error>> {
    let manifest = include_str!("../fixtures/replan_story_pack_v0.toml");
    let pack: StoryReplanPack = toml::from_str(manifest)?;
    if pack.format_version != 1 {
        return Err(format!(
            "unexpected replan story-pack format version: {}",
            pack.format_version
        )
        .into());
    }
    if pack.traces.len() < 12 {
        return Err(format!(
            "replan story pack needs ≥12 traces, found {}",
            pack.traces.len()
        )
        .into());
    }
    Ok(pack)
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpdateTrace {
    pub pack_id: String,
    pub format_version: u32,
    pub traces: Vec<ReplanTrace>,
}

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
    pub fn initial_grid(&self) -> Result<Grid, Box<dyn Error>> {
        let mut grid = Grid::new(self.width, self.height)?;
        for point in &self.initial_blocked {
            let p = Point::new(point[0], point[1]);
            if !grid.set_cell(p, Cell::Blocked) {
                return Err(format!(
                    "invalid initial_blocked cell {:?} on {}",
                    point, self.trace_id
                )
                .into());
            }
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

#[derive(Debug, Clone, Deserialize)]
pub struct TraceStep {
    #[serde(default)]
    pub cell_updates: Vec<CellUpdate>,
    #[serde(default)]
    pub cost_updates: Vec<CostUpdate>,
    pub expected_cost: Option<usize>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CellUpdate {
    pub point: [usize; 2],
    pub cell: ReplanCellKind,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CostUpdate {
    pub point: [usize; 2],
    pub cost: usize,
}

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum InterpolatedTraversalCostModel {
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

#[derive(Debug, Clone, PartialEq)]
pub struct InterpolatedPath {
    points: Vec<Point2>,
    cost: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InterpolatedPathBuildError {
    message: &'static str,
}

impl InterpolatedPathBuildError {
    const fn new(message: &'static str) -> Self {
        Self { message }
    }

    #[must_use]
    pub const fn message(self) -> &'static str {
        self.message
    }
}

impl fmt::Display for InterpolatedPathBuildError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.message)
    }
}

impl Error for InterpolatedPathBuildError {}

impl InterpolatedPath {
    pub fn from_points(points: Vec<Point2>, cost: f64) -> Result<Self, InterpolatedPathBuildError> {
        if points.is_empty() {
            return Err(InterpolatedPathBuildError::new(
                "interpolated paths must contain at least one point",
            ));
        }
        Ok(Self { points, cost })
    }

    pub fn from_points_on_grid(
        grid: &Grid,
        points: Vec<Point2>,
        cost_model: InterpolatedTraversalCostModel,
    ) -> Option<Self> {
        let cost = interpolated_path_cost(grid, &points, cost_model)?;
        Self::from_points(points, cost).ok()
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

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize)]
pub struct InterpolatedSearchStats {
    pub visited_nodes: usize,
    pub path_cost: Option<f64>,
}

/// Interpolated search outcome, including partial and fallback path lanes.
#[derive(Debug, Clone, PartialEq)]
pub enum InterpolatedSearchResult {
    Found {
        path: InterpolatedPath,
        stats: InterpolatedSearchStats,
    },
    PartialPath {
        path: InterpolatedPath,
        stats: InterpolatedSearchStats,
    },
    Fallback {
        path: InterpolatedPath,
        stats: InterpolatedSearchStats,
    },
    NoPath {
        stats: InterpolatedSearchStats,
    },
    InvalidStart,
    InvalidGoal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InterpolatedPathOutcomeKind {
    Found,
    PartialPath,
    Fallback,
}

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

impl InterpolatedSearchResult {
    #[must_use]
    pub fn found(path: InterpolatedPath, visited_nodes: usize) -> Self {
        let path_cost = path.cost();
        Self::Found {
            path,
            stats: InterpolatedSearchStats {
                visited_nodes,
                path_cost: Some(path_cost),
            },
        }
    }

    #[must_use]
    pub fn partial(path: InterpolatedPath, visited_nodes: usize) -> Self {
        let path_cost = path.cost();
        Self::PartialPath {
            path,
            stats: InterpolatedSearchStats {
                visited_nodes,
                path_cost: Some(path_cost),
            },
        }
    }

    #[must_use]
    pub fn fallback(path: InterpolatedPath, visited_nodes: usize) -> Self {
        let path_cost = path.cost();
        Self::Fallback {
            path,
            stats: InterpolatedSearchStats {
                visited_nodes,
                path_cost: Some(path_cost),
            },
        }
    }

    #[must_use]
    pub const fn not_found(visited_nodes: usize) -> Self {
        Self::NoPath {
            stats: InterpolatedSearchStats {
                visited_nodes,
                path_cost: None,
            },
        }
    }

    #[must_use]
    pub const fn invalid_start() -> Self {
        Self::InvalidStart
    }

    #[must_use]
    pub const fn invalid_goal() -> Self {
        Self::InvalidGoal
    }

    #[must_use]
    pub fn is_found(&self) -> bool {
        matches!(self, Self::Found { .. })
    }

    #[must_use]
    pub fn expected_kind(&self) -> InterpolatedExpectedKind {
        match self {
            Self::Found { .. } => InterpolatedExpectedKind::Found,
            Self::PartialPath { .. } => InterpolatedExpectedKind::PartialPath,
            Self::Fallback { .. } => InterpolatedExpectedKind::Fallback,
            Self::NoPath { .. } => InterpolatedExpectedKind::NoPath,
            Self::InvalidStart => InterpolatedExpectedKind::InvalidStart,
            Self::InvalidGoal => InterpolatedExpectedKind::InvalidGoal,
        }
    }

    #[must_use]
    pub fn path_outcome(&self) -> Option<InterpolatedPathOutcomeRef<'_>> {
        match self {
            Self::Found { path, stats } => Some(InterpolatedPathOutcomeRef {
                kind: InterpolatedPathOutcomeKind::Found,
                path,
                stats,
            }),
            Self::PartialPath { path, stats } => Some(InterpolatedPathOutcomeRef {
                kind: InterpolatedPathOutcomeKind::PartialPath,
                path,
                stats,
            }),
            Self::Fallback { path, stats } => Some(InterpolatedPathOutcomeRef {
                kind: InterpolatedPathOutcomeKind::Fallback,
                path,
                stats,
            }),
            Self::NoPath { .. } | Self::InvalidStart | Self::InvalidGoal => None,
        }
    }

    #[must_use]
    pub fn stats(&self) -> Option<&InterpolatedSearchStats> {
        match self {
            Self::Found { stats, .. }
            | Self::PartialPath { stats, .. }
            | Self::Fallback { stats, .. }
            | Self::NoPath { stats } => Some(stats),
            Self::InvalidStart | Self::InvalidGoal => None,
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

    fn update_cost(&mut self, point: Point, cost: usize) -> Result<bool, GridTraversalCostError>;

    fn replan(&mut self) -> InterpolatedSearchResult;
}

/// Interpolated replanner lane that also accepts moving-goal updates between replans.
pub trait InterpolatedMovingGoalReplanner: InterpolatedGridReplanner {
    fn update_goal(&mut self, goal: Point2);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InterpolatedQueryResult {
    Connected { start_cell: Point, goal_cell: Point },
    NoPath { start_cell: Point, goal_cell: Point },
    InvalidStart,
    InvalidGoal,
}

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

pub fn load_interpolated_replan_trace_pack()
-> Result<InterpolatedUpdateTracePack, Box<dyn std::error::Error>> {
    let manifest = include_str!("../fixtures/interpolated_replan_trace_pack_v0.toml");
    let pack: InterpolatedUpdateTracePack = toml::from_str(manifest)?;
    if pack.format_version != 1 {
        return Err(format!(
            "unexpected interpolated replan trace-pack format version: {}",
            pack.format_version
        )
        .into());
    }
    Ok(pack)
}

pub fn load_interpolated_moving_goal_replan_trace_pack()
-> Result<InterpolatedMovingGoalTracePack, Box<dyn std::error::Error>> {
    let manifest = include_str!("../fixtures/interpolated_moving_goal_replan_trace_pack_v0.toml");
    let pack: InterpolatedMovingGoalTracePack = toml::from_str(manifest)?;
    if pack.format_version != 1 {
        return Err(format!(
            "unexpected interpolated moving-goal replan trace-pack format version: {}",
            pack.format_version
        )
        .into());
    }
    Ok(pack)
}

pub fn load_interpolated_partial_path_replan_trace_pack()
-> Result<InterpolatedPartialPathTracePack, Box<dyn std::error::Error>> {
    let manifest = include_str!("../fixtures/interpolated_partial_path_replan_trace_pack_v0.toml");
    let pack: InterpolatedPartialPathTracePack = toml::from_str(manifest)?;
    if pack.format_version != 1 {
        return Err(format!(
            "unexpected interpolated partial-path replan trace-pack format version: {}",
            pack.format_version
        )
        .into());
    }
    Ok(pack)
}

pub fn load_interpolated_fallback_replan_trace_pack()
-> Result<InterpolatedFallbackTracePack, Box<dyn std::error::Error>> {
    let manifest = include_str!("../fixtures/interpolated_fallback_replan_trace_pack_v0.toml");
    let pack: InterpolatedFallbackTracePack = toml::from_str(manifest)?;
    if pack.format_version != 1 {
        return Err(format!(
            "unexpected interpolated fallback replan trace-pack format version: {}",
            pack.format_version
        )
        .into());
    }
    Ok(pack)
}

#[derive(Debug, Clone, Deserialize)]
pub struct InterpolatedUpdateTracePack {
    pub pack_id: String,
    pub format_version: u32,
    pub cost_model: InterpolatedTraversalCostModel,
    pub traces: Vec<InterpolatedReplanTrace>,
}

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

#[derive(Debug, Clone, Deserialize)]
pub struct InterpolatedMovingGoalTracePack {
    pub pack_id: String,
    pub format_version: u32,
    pub cost_model: InterpolatedTraversalCostModel,
    pub traces: Vec<InterpolatedMovingGoalTrace>,
}

pub type InterpolatedPartialPathTracePack = InterpolatedMovingGoalTracePack;
pub type InterpolatedPartialPathTrace = InterpolatedMovingGoalTrace;
pub type InterpolatedPartialPathTraceStep = InterpolatedMovingGoalTraceStep;
pub type InterpolatedFallbackTracePack = InterpolatedMovingGoalTracePack;
pub type InterpolatedFallbackTrace = InterpolatedMovingGoalTrace;
pub type InterpolatedFallbackTraceStep = InterpolatedMovingGoalTraceStep;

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

#[must_use]
pub fn best_partial_interpolated_path(
    grid: &Grid,
    request: InterpolatedSearchRequest,
    cost_model: InterpolatedTraversalCostModel,
) -> Option<InterpolatedPath> {
    let start_cell = interpolated_point_to_cell(grid, request.start)?;
    let goal_cell = interpolated_point_to_cell(grid, request.goal)?;
    if interpolated_cells_connected(grid, start_cell, goal_cell) {
        return None;
    }

    let (parents, distances) = reachable_interpolated_cells(grid, start_cell);
    let target = select_partial_target(grid, request, &distances)?;
    let cell_path = reconstruct_cell_path(grid, start_cell, target, &parents)?;

    let mut points = vec![request.start];
    for cell in cell_path.into_iter().skip(1) {
        let center = interpolated_cell_center(cell);
        if same_interpolated_point(points[points.len() - 1], center) {
            continue;
        }
        points.push(center);
    }

    InterpolatedPath::from_points_on_grid(grid, points, cost_model)
}

#[must_use]
pub fn best_fallback_interpolated_path(
    grid: &Grid,
    request: InterpolatedSearchRequest,
    cost_model: InterpolatedTraversalCostModel,
) -> Option<InterpolatedPath> {
    let path = best_partial_interpolated_path(grid, request, cost_model)?;
    (path.points().len() == 1).then_some(path)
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
