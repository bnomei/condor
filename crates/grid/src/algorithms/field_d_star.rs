//! Field D* routes fractional endpoints through a weighted grid of cell centers.
//!
//! After a 4-connected reachability check, Dijkstra considers the direct
//! start-to-goal segment and routes through centers sharing a row or column.
//! Each endpoint can also connect to its own cell center or an aligned center.
//! [`InterpolatedTraversalCostModel::CellLengthWeightedV0`] prices these edges;
//! the search does not consider arbitrary turning points.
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
        InterpolatedTraversalCostModel, axis_center_cost, center_segment_cost,
        disconnected_interpolated_outcome, distinct_center_crossings, interpolated_segment_cost,
        query_interpolated_grid,
    },
};
use condor_core::Point2;

const EPSILON: f64 = 1e-9;

/// Fractional grid replanner with [`InterpolatedMovingGoalReplanner`] support.
///
/// `initialize` stores the grid snapshot and request before validating the
/// endpoints. [`InterpolatedGridReplanner::replan`] searches that edited
/// snapshot from scratch, without retaining labels or segment costs.
///
/// For a complete path, `visited_nodes` counts settled graph nodes, including
/// both endpoints even when they coincide. Partial paths and start-only
/// fallbacks report zero visits because they bypass the center graph.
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
            InterpolatedQueryResult::Connected { .. } if request.start == request.goal => {
                // The zero-cost goal wins the first tie. The graph counts both
                // endpoints even when their positions coincide.
                let path = InterpolatedPath::from_points(vec![request.start, request.goal], 0.0)?;
                crate::replanning::interpolated_found(path, 2)
            }
            InterpolatedQueryResult::Connected {
                start_cell,
                goal_cell,
            } => {
                let Some((path, visited_nodes)) = shortest_interpolated_path(
                    grid,
                    request,
                    start_cell,
                    goal_cell,
                    self.cost_model,
                ) else {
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

#[derive(Clone, Copy)]
struct PendingBlock {
    bits: u64,
    lower_bound: f64,
}

impl PendingBlock {
    fn offer(&mut self, node: usize, cost: f64) {
        self.bits |= 1 << (node % 64);
        self.lower_bound = self.lower_bound.min(cost);
    }
}

fn shortest_interpolated_path(
    grid: &Grid,
    request: InterpolatedSearchRequest,
    start_cell: Point,
    goal_cell: Point,
    cost_model: InterpolatedTraversalCostModel,
) -> Option<(InterpolatedPath, usize)> {
    let nodes = candidate_nodes(grid, request, start_cell, goal_cell);
    let start_index = 0;
    let goal_index = 1;
    // Only the two endpoints can be off center. Keep exact cell coordinates
    // for all center-to-center edges and restore fractional positions at the ends.
    let position = |index: usize| match index {
        0 => request.start,
        1 => request.goal,
        _ => cell_center(nodes[index]),
    };

    let mut labels = vec![(start_index, f64::INFINITY); nodes.len()];
    let mut pending = vec![
        PendingBlock {
            bits: 0,
            lower_bound: f64::INFINITY
        };
        nodes.len().div_ceil(64)
    ];
    let distinct = distinct_center_crossings(grid);
    let open_unit = distinct
        && nodes.len() >= grid.cell_count()
        && grid.check_unit_costs_and_open() == Ok(true);
    // Every open cell costs at least one. Cache the unit-cost sum by axis
    // length so this lower bound rounds like a priced edge, not an integer.
    let mut unit_costs = if distinct {
        vec![0.0; grid.width().max(grid.height()).min(nodes.len())]
    } else {
        Vec::new()
    };
    let mut unit_price = |from: Point, to: Point| {
        let length = from.x.abs_diff(to.x) + from.y.abs_diff(to.y);
        let cost = unit_costs.get_mut(length)?;
        if *cost == 0.0 {
            *cost = center_segment_cost(length, || Some(1)).expect("unit price");
        }
        Some(*cost)
    };
    let start_center = request.start == cell_center(start_cell);
    let goal_center = request.goal == cell_center(goal_cell);
    for i in 1..nodes.len() {
        if i != goal_index && !endpoint_edge(request.start, cell_center(nodes[i])) {
            continue;
        }
        let step = if i != goal_index && open_unit && start_center {
            unit_price(start_cell, nodes[i])
        } else {
            interpolated_segment_cost(grid, request.start, position(i), cost_model)
        };
        if let Some(cost) = step {
            labels[i].1 = cost;
            pending[i / 64].offer(i, cost);
        }
    }
    let mut columns = Vec::new();
    let mut visited_nodes = 1;
    let goal_cost = loop {
        // Only finite labels can win. Keep their original scan order because
        // epsilon ties are not transitive.
        let mut next = None;
        let mut current_cost = f64::INFINITY;
        for (index, block) in pending.iter_mut().enumerate() {
            if block.lower_bound + EPSILON >= current_cost {
                continue;
            }
            // Removing the winner leaves a valid lower bound. Refresh it on
            // the next scan instead of walking the same block twice.
            let mut word = block.bits;
            let mut minimum = f64::INFINITY;
            while word != 0 {
                let node = index * 64 + word.trailing_zeros() as usize;
                let cost = labels[node].1;
                if cost < minimum {
                    minimum = cost;
                }
                if cost + EPSILON < current_cost {
                    next = Some(node);
                    current_cost = cost;
                }
                word &= word - 1;
            }
            block.lower_bound = minimum;
        }
        let current = next?;
        pending[current / 64].bits &= !(1 << (current % 64));
        visited_nodes += 1;
        if current == goal_index {
            break current_cost;
        }
        // A zero label cannot improve and is skipped by later row/column scans.
        labels[current].1 = 0.0;
        let from = nodes[current];
        let mut relax = |neighbor: usize| {
            let (parent, distance) = &mut labels[neighbor];
            if *distance == 0.0 {
                return;
            }
            let to = nodes[neighbor];
            let step = if !distinct || (neighbor == goal_index && !goal_center) {
                interpolated_segment_cost(grid, cell_center(from), position(neighbor), cost_model)
            } else {
                let minimum = unit_price(from, to);
                if let Some(cost) = minimum
                    && current_cost + cost + EPSILON >= *distance
                {
                    return;
                }
                // With no walls or weights the rounded bound is the exact price.
                if open_unit {
                    minimum
                } else {
                    axis_center_cost(grid, from, to)
                }
            };
            let Some(step_cost) = step else { return };
            let candidate_cost = current_cost + step_cost;
            if candidate_cost + EPSILON < *distance {
                *distance = candidate_cost;
                *parent = current;
                pending[neighbor / 64].offer(neighbor, candidate_cost);
            }
        };
        if endpoint_edge(request.goal, cell_center(from)) {
            relax(goal_index);
        }
        // Avoid building an index for short searches or when scanning a row
        // and a column could already cost a full pass over the centers.
        if visited_nodes <= 3 || nodes.len() - 2 <= grid.width() + grid.height() {
            for (i, center) in nodes.iter().enumerate().skip(2) {
                if center.x == from.x || center.y == from.y {
                    relax(i);
                }
            }
            continue;
        }
        if columns.is_empty() {
            // Centers start at index two, so zero ends every column chain.
            columns.resize(grid.width() + nodes.len(), 0);
            let (heads, links) = columns.split_at_mut(grid.width());
            for (i, p) in nodes.iter().enumerate().skip(2) {
                links[i] = heads[p.x];
                heads[p.x] = i;
            }
        }
        (2..current)
            .rev()
            .take_while(|&i| nodes[i].y == from.y)
            .for_each(&mut relax);
        (current + 1..nodes.len())
            .take_while(|&i| nodes[i].y == from.y)
            .for_each(&mut relax);
        let (heads, links) = columns.split_at(grid.width());
        let mut i = heads[from.x];
        while i != 0 {
            relax(i);
            i = links[i];
        }
    };

    // Only a finite distance can settle a node, so each non-start node
    // on this chain already has a parent.
    let mut path_points = vec![request.goal];
    let mut cursor = goal_index;
    while cursor != start_index {
        cursor = labels[cursor].0;
        path_points.push(position(cursor));
    }
    path_points.reverse();

    // Each parent edge was validated against this grid. The settled cost
    // already sums those segments in start-to-goal order.
    let path = InterpolatedPath::from_points(path_points, goal_cost)
        .expect("the path contains at least the goal");
    Some((path, visited_nodes))
}

fn endpoint_edge(endpoint: Point2, center: Point2) -> bool {
    (endpoint.x - center.x).abs() <= EPSILON
        || (endpoint.y - center.y).abs() <= EPSILON
        || same_point(
            center,
            Point2::new(endpoint.x.floor() + 0.5, endpoint.y.floor() + 0.5),
        )
}

fn candidate_nodes(
    grid: &Grid,
    request: InterpolatedSearchRequest,
    start_cell: Point,
    goal_cell: Point,
) -> Vec<Point> {
    // Endpoint-first, row-major order both breaks label ties and keeps each
    // row contiguous for relaxation. Keep an endpoint's center if it is distinct.
    let mut nodes = vec![start_cell, goal_cell];
    let start = same_point(cell_center(start_cell), request.start).then_some(start_cell);
    let goal = same_point(cell_center(goal_cell), request.goal).then_some(goal_cell);
    for y in 0..grid.height() {
        for (x, &cell) in grid.row(y).iter().enumerate() {
            let point = Point::new(x, y);
            if cell == Cell::Open && Some(point) != start && Some(point) != goal {
                nodes.push(point);
            }
        }
    }

    nodes
}

fn same_point(left: Point2, right: Point2) -> bool {
    (left.x - right.x).abs() <= EPSILON && (left.y - right.y).abs() <= EPSILON
}

fn cell_center(point: Point) -> Point2 {
    Point2::new(point.x as f64 + 0.5, point.y as f64 + 0.5)
}
