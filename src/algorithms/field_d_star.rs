//! Interpolated dynamic replanning surface that matches the watch-only portfolio mention.
//!
//! # Examples
//!
//! ```
//! use condor::{FieldDStar, Grid, InterpolatedGridReplanner, replanning::InterpolatedSearchRequest};
//!
//! let mut replanner = FieldDStar::new();
//! let grid = Grid::new(3, 3).expect("grid dimensions are valid");
//! let request = InterpolatedSearchRequest::new(
//!     condor::polygonal::Point2::new(0.5, 0.5),
//!     condor::polygonal::Point2::new(2.5, 2.5),
//! );
//! let result = replanner.initialize(&grid, request);
//! assert!(result.expected_kind() != condor::replanning::InterpolatedExpectedKind::InvalidStart);
//! ```
use crate::{
    grid::{Cell, Grid, GridTraversalCostError},
    point::Point,
    polygonal::Point2,
    replanning::{
        InterpolatedGridReplanner, InterpolatedMovingGoalReplanner, InterpolatedPath,
        InterpolatedQueryResult, InterpolatedSearchRequest, InterpolatedSearchResult,
        InterpolatedTraversalCostModel, best_fallback_interpolated_path,
        best_partial_interpolated_path, interpolated_segment_cost, query_interpolated_grid,
    },
};

const EPSILON: f64 = 1e-9;

/// Interpolated dynamic replanner over a weighted grid.
///
/// # Optimality contract (approximation)
///
/// `Found` results are the least-cost path over a **restricted candidate
/// graph** — the start, the goal, and walkable cell centers, connected by
/// axis-aligned hops, a direct start↔goal edge, and anchor edges joining the
/// start and goal to their own containing cell centers — scored with the
/// configured [`InterpolatedTraversalCostModel`]. This is *not* the global
/// continuous optimum: under `CellLengthWeightedV0` the cost integrates
/// per-cell weights along arbitrary segments, so a truly optimal route may
/// hug cell boundaries (refracting at weight discontinuities, à la the
/// weighted-region problem) through points the candidate graph never
/// represents. On strongly asymmetric weightings with endpoints near cell
/// boundaries, the reported path and cost can therefore exceed the true
/// minimum. Callers needing a certified continuous optimum must brute-force
/// or densely sample boundaries with [`interpolated_segment_cost`] instead.
pub struct FieldDStar {
    grid: Option<Grid>,
    request: Option<InterpolatedSearchRequest>,
    cost_model: InterpolatedTraversalCostModel,
}

impl Default for FieldDStar {
    fn default() -> Self {
        Self::new()
    }
}

impl FieldDStar {
    #[must_use]
    pub fn new() -> Self {
        Self {
            grid: None,
            request: None,
            cost_model: InterpolatedTraversalCostModel::CellLengthWeightedV0,
        }
    }

    fn solve(&self, grid: &Grid, request: InterpolatedSearchRequest) -> InterpolatedSearchResult {
        match query_interpolated_grid(grid, request) {
            InterpolatedQueryResult::InvalidStart => InterpolatedSearchResult::invalid_start(),
            InterpolatedQueryResult::InvalidGoal => InterpolatedSearchResult::invalid_goal(),
            InterpolatedQueryResult::NoPath { .. } => {
                if let Some(path) = best_fallback_interpolated_path(grid, request, self.cost_model)
                {
                    return InterpolatedSearchResult::fallback(path, 0);
                }
                match best_partial_interpolated_path(grid, request, self.cost_model) {
                    Some(path) => InterpolatedSearchResult::partial(path, 0),
                    None => InterpolatedSearchResult::not_found(0),
                }
            }
            InterpolatedQueryResult::Connected { .. } => {
                let Some((path, visited_nodes)) =
                    shortest_interpolated_path(grid, request, self.cost_model)
                else {
                    return InterpolatedSearchResult::not_found(0);
                };
                InterpolatedSearchResult::found(path, visited_nodes)
            }
        }
    }
}

impl InterpolatedGridReplanner for FieldDStar {
    fn name(&self) -> &'static str {
        "field-d-star"
    }

    fn initialize(
        &mut self,
        grid: &Grid,
        request: InterpolatedSearchRequest,
    ) -> InterpolatedSearchResult {
        self.grid = Some(grid.clone());
        self.request = Some(request);
        self.solve(grid, request)
    }

    fn update_cell(&mut self, point: Point, cell: Cell) {
        if let Some(grid) = &mut self.grid {
            let _ = grid.set_cell(point, cell);
        }
    }

    fn update_cost(&mut self, point: Point, cost: usize) -> Result<bool, GridTraversalCostError> {
        if let Some(grid) = &mut self.grid {
            return grid.set_traversal_cost(point, cost);
        }
        Ok(false)
    }

    fn replan(&mut self) -> InterpolatedSearchResult {
        match (&self.grid, self.request) {
            (Some(grid), Some(request)) => self.solve(grid, request),
            _ => InterpolatedSearchResult::invalid_start(),
        }
    }
}

impl InterpolatedMovingGoalReplanner for FieldDStar {
    fn update_goal(&mut self, goal: Point2) {
        if let Some(request) = &mut self.request {
            request.goal = goal;
        }
    }
}

/// Least-cost path over the restricted candidate graph (start, goal, and
/// walkable cell centers, linked by axis-aligned hops, a direct start↔goal
/// edge, and anchor edges joining start/goal to their containing cell centers).
///
/// This is an approximation of the continuous optimum under the weighted
/// interpolation model, not a global shortest path — see the optimality
/// contract on [`FieldDStar`]. The candidate node set deliberately excludes
/// boundary-hugging waypoints, so the returned path is optimal *only* with
/// respect to this node set.
fn shortest_interpolated_path(
    grid: &Grid,
    request: InterpolatedSearchRequest,
    cost_model: InterpolatedTraversalCostModel,
) -> Option<(InterpolatedPath, usize)> {
    let nodes = candidate_nodes(grid, request);
    let goal_index = 1;

    let mut distances = vec![f64::INFINITY; nodes.len()];
    let mut parents = vec![None; nodes.len()];
    let mut visited = vec![false; nodes.len()];
    let mut visited_nodes = 0;

    distances[0] = 0.0;

    loop {
        let current = next_unvisited_node(&distances, &visited)?;
        if !distances[current].is_finite() {
            break;
        }

        visited[current] = true;
        visited_nodes += 1;

        if current == goal_index {
            break;
        }

        for neighbor in 0..nodes.len() {
            if neighbor == current || visited[neighbor] {
                continue;
            }

            let Some(step_cost) = candidate_step_cost(grid, &nodes, current, neighbor, cost_model)
            else {
                continue;
            };

            let candidate_cost = distances[current] + step_cost;
            if candidate_cost + EPSILON < distances[neighbor] {
                distances[neighbor] = candidate_cost;
                parents[neighbor] = Some(current);
            }
        }
    }

    if !distances[goal_index].is_finite() {
        return None;
    }

    let mut path_points = vec![nodes[goal_index]];
    let mut cursor = goal_index;
    while let Some(parent) = parents[cursor] {
        cursor = parent;
        path_points.push(nodes[cursor]);
    }
    path_points.reverse();

    let path = InterpolatedPath::from_points_on_grid(grid, path_points, cost_model)?;
    Some((path, visited_nodes))
}

fn candidate_step_cost(
    grid: &Grid,
    nodes: &[Point2],
    current: usize,
    neighbor: usize,
    cost_model: InterpolatedTraversalCostModel,
) -> Option<f64> {
    if !candidate_edge_allowed(nodes, current, neighbor) {
        return None;
    }

    interpolated_segment_cost(grid, nodes[current], nodes[neighbor], cost_model)
}

/// Whether an edge between two candidate nodes is admitted into the graph.
///
/// Edges are the direct start↔goal edge, axis-aligned hops between cell
/// centers, and anchor edges that connect the start or goal to the center of
/// its own containing cell. Off-center endpoints share no row or column with
/// any cell center, so without the anchor edges they could not attach to the
/// axis-aligned center lattice — yielding a false `NoPath` even when cell-level
/// connectivity reports the endpoints reachable. The anchor segment stays
/// inside a single walkable cell, so its cost remains well defined.
fn candidate_edge_allowed(nodes: &[Point2], current: usize, neighbor: usize) -> bool {
    let direct_start_to_goal = (current == 0 && neighbor == 1) || (current == 1 && neighbor == 0);
    if direct_start_to_goal || axis_aligned(nodes[current], nodes[neighbor]) {
        return true;
    }

    const START_INDEX: usize = 0;
    const GOAL_INDEX: usize = 1;
    edge_anchors_endpoint_to_its_cell(nodes, current, neighbor, START_INDEX)
        || edge_anchors_endpoint_to_its_cell(nodes, current, neighbor, GOAL_INDEX)
}

/// Whether `current`/`neighbor` is the edge linking `endpoint` (start or goal)
/// to the center of the cell that contains it.
fn edge_anchors_endpoint_to_its_cell(
    nodes: &[Point2],
    current: usize,
    neighbor: usize,
    endpoint: usize,
) -> bool {
    let other = if current == endpoint {
        neighbor
    } else if neighbor == endpoint {
        current
    } else {
        return false;
    };

    same_point(nodes[other], containing_cell_center(nodes[endpoint]))
}

/// Center of the grid cell that contains `point`.
fn containing_cell_center(point: Point2) -> Point2 {
    Point2::new(point.x.floor() + 0.5, point.y.floor() + 0.5)
}

fn next_unvisited_node(distances: &[f64], visited: &[bool]) -> Option<usize> {
    let mut best_index = None;
    let mut best_cost = f64::INFINITY;

    for (index, cost) in distances.iter().copied().enumerate() {
        if visited[index] || cost + EPSILON >= best_cost {
            continue;
        }
        best_cost = cost;
        best_index = Some(index);
    }

    best_index
}

fn candidate_nodes(grid: &Grid, request: InterpolatedSearchRequest) -> Vec<Point2> {
    let mut nodes = vec![request.start, request.goal];

    for index in 0..grid.cell_count() {
        let point = grid.point_from_index(index);
        if !grid.is_walkable(point) {
            continue;
        }

        let center = cell_center(point);
        if same_point(center, request.start) || same_point(center, request.goal) {
            continue;
        }

        nodes.push(center);
    }

    nodes
}

fn same_point(left: Point2, right: Point2) -> bool {
    (left.x - right.x).abs() <= EPSILON && (left.y - right.y).abs() <= EPSILON
}

fn axis_aligned(left: Point2, right: Point2) -> bool {
    (left.x - right.x).abs() <= EPSILON || (left.y - right.y).abs() <= EPSILON
}

fn cell_center(point: Point) -> Point2 {
    Point2::new(point.x as f64 + 0.5, point.y as f64 + 0.5)
}
