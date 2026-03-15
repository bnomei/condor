use crate::{
    grid::{Cell, Grid},
    point::Point,
    polygonal::Point2,
    search::{SearchRequest, SearchResult},
};
use serde::{Deserialize, Serialize};

const INTERPOLATED_EPSILON: f64 = 1e-9;

pub trait GridReplanner {
    fn name(&self) -> &'static str;

    /// Initialize the replanner with an initial grid and request.
    /// This is typically a cold start search.
    fn initialize(&mut self, grid: &Grid, request: SearchRequest) -> SearchResult;

    /// Inform the replanner that a cell's walkability has changed.
    fn update_cell(&mut self, point: Point, cell: Cell);

    /// Inform the replanner that a cell's traversal cost has changed.
    fn update_cost(&mut self, point: Point, cost: usize);

    /// Re-calculate the shortest path based on the updated grid.
    /// This should reuse prior search state to be more efficient than a full re-search.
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

impl InterpolatedPath {
    #[must_use]
    pub fn from_points(points: Vec<Point2>, cost: f64) -> Self {
        Self { points, cost }
    }

    pub fn from_points_on_grid(
        grid: &Grid,
        points: Vec<Point2>,
        cost_model: InterpolatedTraversalCostModel,
    ) -> Option<Self> {
        let cost = interpolated_path_cost(grid, &points, cost_model)?;
        Some(Self { points, cost })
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

#[derive(Debug, Clone, PartialEq)]
pub enum InterpolatedSearchResult {
    Found {
        path: InterpolatedPath,
        stats: InterpolatedSearchStats,
    },
    NoPath {
        stats: InterpolatedSearchStats,
    },
    InvalidStart,
    InvalidGoal,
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
    pub fn stats(&self) -> Option<&InterpolatedSearchStats> {
        match self {
            Self::Found { stats, .. } | Self::NoPath { stats } => Some(stats),
            Self::InvalidStart | Self::InvalidGoal => None,
        }
    }
}

pub trait InterpolatedGridReplanner {
    fn name(&self) -> &'static str;

    fn initialize(
        &mut self,
        grid: &Grid,
        request: InterpolatedSearchRequest,
    ) -> InterpolatedSearchResult;

    fn update_cell(&mut self, point: Point, cell: Cell);

    fn update_cost(&mut self, point: Point, cost: usize);

    fn replan(&mut self) -> InterpolatedSearchResult;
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
