//! Interpolated-grid [`InterpolatedGridReplanner`]:
//! Field D* surface.
//!
//! It owns a grid snapshot and fractional request after `initialize`; updates mutate
//! that state and `replan` solves again. Cost uses
//! [`InterpolatedTraversalCostModel::CellLengthWeightedV0`]
//! over cell-center Dijkstra and Euclidean endpoint segments. Outcomes can be found,
//! fallback, or partial when connectivity is lost. Prefer
//! [`crate::algorithms::d_star_lite::DStarLite`] for changing integer-cell maps;
//! this lane is for fractional requests.
//!
//! # Examples
//!
//! ```
//! use condor_grid::{
//!     algorithms::field_d_star::FieldDStar, Grid, InterpolatedGridReplanner,
//!     InterpolatedSearchRequest, InterpolatedSearchResult, Point2,
//! };
//!
//! let mut replanner = FieldDStar::new();
//! let grid = Grid::new(3, 3).expect("grid dimensions are valid");
//! let request = InterpolatedSearchRequest::new(
//!     Point2::new(0.5, 0.5),
//!     Point2::new(2.5, 2.5),
//! );
//! let result = replanner.initialize(&grid, request).expect("request is valid");
//! assert!(result.expected_kind() != condor_grid::InterpolatedExpectedKind::InvalidStart);
//! ```
use crate::{
    grid::{Cell, Grid, GridEditError},
    point::Point,
    replanning::{
        InterpolatedGridReplanner, InterpolatedMovingGoalReplanner, InterpolatedPath,
        InterpolatedQueryResult, InterpolatedSearchRequest, InterpolatedSearchResult,
        InterpolatedTraversalCostModel, center_segment_cost, disconnected_interpolated_outcome,
        distinct_center_crossings, interpolated_segment_cost, query_interpolated_grid,
    },
};
use condor_core::Point2;

const EPSILON: f64 = 1e-9;

/// Interpolated [`InterpolatedGridReplanner`] (Field D* name).
///
/// Fractional start/goal; cost model
/// [`InterpolatedTraversalCostModel::CellLengthWeightedV0`]
/// via cell-center Dijkstra with continuous segment costs. Also implements
/// [`InterpolatedMovingGoalReplanner`].
/// Returns partial/fallback paths when discrete connectivity is lost. Prefer for
/// continuous endpoints on a discrete weighted grid; not exact Field D* literature form.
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
    /// Creates an uninitialized interpolating replanner; call `initialize` before replan.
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
            InterpolatedQueryResult::InvalidStart => {
                Err(crate::InterpolatedSearchError::InvalidStart {
                    point: request.start,
                })
            }
            InterpolatedQueryResult::InvalidGoal => {
                Err(crate::InterpolatedSearchError::InvalidGoal {
                    point: request.goal,
                })
            }
            InterpolatedQueryResult::NoPath { start_cell, .. } => {
                disconnected_interpolated_outcome(grid, request, start_cell, self.cost_model)
            }
            InterpolatedQueryResult::Connected { .. } => {
                let Some((path, visited_nodes)) =
                    shortest_interpolated_path(grid, request, self.cost_model)
                else {
                    return crate::replanning::interpolated_not_found(0);
                };
                crate::replanning::interpolated_found(path, visited_nodes)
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

    fn update_cost(&mut self, point: Point, cost: usize) -> Result<(), GridEditError> {
        if let Some(grid) = &mut self.grid {
            return grid.set_traversal_cost(point, cost);
        }
        Ok(())
    }

    fn replan(&mut self) -> InterpolatedSearchResult {
        match (&self.grid, self.request) {
            (Some(grid), Some(request)) => self.solve(grid, request),
            _ => Err(crate::InterpolatedSearchError::NotInitialized),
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

fn shortest_interpolated_path(
    grid: &Grid,
    request: InterpolatedSearchRequest,
    cost_model: InterpolatedTraversalCostModel,
) -> Option<(InterpolatedPath, usize)> {
    let nodes = candidate_nodes(grid, request);
    let start_index = 0;
    let goal_index = 1;

    let mut parents = vec![start_index; nodes.len()];
    let mut pending: Vec<_> = (1..nodes.len()).map(|i| (i, f64::INFINITY)).collect();
    let mut unit_costs = if distinct_center_crossings(grid) {
        vec![0.0; grid.width().max(grid.height()).min(nodes.len())]
    } else {
        Vec::new()
    };
    let (mut current, mut current_cost) = (start_index, 0.0);
    while current != goal_index {
        for (neighbor, distance) in &mut pending {
            if !candidate_edge_allowed(&nodes, current, *neighbor) {
                continue;
            }
            let from = nodes[current];
            let to = nodes[*neighbor];
            if current > goal_index && *neighbor > goal_index && distance.is_finite() {
                // Only center pairs have an integral axis span. Unit prices
                // give a lower bound with the very same rounding as the edge.
                let length = ((from.x - to.x).abs() + (from.y - to.y).abs()) as usize;
                if let Some(minimum) = unit_costs.get_mut(length) {
                    if *minimum == 0.0 {
                        *minimum = center_segment_cost(length, || Some(1)).expect("unit price");
                    }
                    if current_cost + *minimum + EPSILON >= *distance {
                        continue;
                    }
                }
            }
            let Some(step_cost) = interpolated_segment_cost(grid, from, to, cost_model) else {
                continue;
            };
            let candidate_cost = current_cost + step_cost;
            if candidate_cost + EPSILON < *distance {
                *distance = candidate_cost;
                parents[*neighbor] = current;
            }
        }

        // Keep the remaining nodes in index order for epsilon ties.
        let mut next = None;
        let mut best_cost = f64::INFINITY;
        for (index, &(_, cost)) in pending.iter().enumerate() {
            if cost + EPSILON < best_cost {
                next = Some(index);
                best_cost = cost;
            }
        }
        (current, current_cost) = pending.remove(next?);
    }
    let visited_nodes = nodes.len() - pending.len();

    // Only a finite distance can settle a node, so each non-start node
    // on this chain already has a parent.
    let mut path_points = vec![nodes[goal_index]];
    let mut cursor = goal_index;
    while cursor != start_index {
        cursor = parents[cursor];
        path_points.push(nodes[cursor]);
    }
    path_points.reverse();

    // Each parent edge was validated against this grid. The settled cost
    // already sums those segments in start-to-goal order.
    let path = InterpolatedPath::from_points(path_points, current_cost)
        .expect("the path contains at least the goal");
    Some((path, visited_nodes))
}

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

fn containing_cell_center(point: Point2) -> Point2 {
    Point2::new(point.x.floor() + 0.5, point.y.floor() + 0.5)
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
