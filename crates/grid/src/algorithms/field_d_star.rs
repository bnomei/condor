//! Field D* routes fractional endpoints through a weighted grid of cell centers.
//!
//! Dijkstra considers the direct start-to-goal segment and routes through
//! centers sharing a row or column. Each endpoint can also connect to its own
//! cell center or an aligned center.
//! [`InterpolatedTraversalCostModel::CellLengthWeightedV0`] prices these edges;
//! the search does not consider arbitrary turning points.
//!
//! A direct segment can pass through the corner between two disconnected
//! regions, so a diagonal one also needs a 4-connected check. Disconnected
//! endpoints return a partial path or a start-only fallback.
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
        InterpolatedSearchRequest, InterpolatedSearchResult, InterpolatedTraversalCostModel,
        axis_center_cost, center_segment_cost, disconnected_interpolated_outcome,
        distinct_center_crossings, interpolated_cells_connected, interpolated_point_to_cell,
        interpolated_segment_cost,
    },
};
use condor_core::Point2;

const EPSILON: f64 = 1e-9;

/// Scratch capacity shared by successive center-graph searches.
///
/// Each graph search rebuilds the nodes, labels and pending set. Only
/// `unit_costs` retains values across searches: unit prices depend on axis
/// length, not on which cells are open or weighted in the current snapshot.
#[derive(Default)]
struct FieldDStarScratch {
    /// Start, goal, then the open centers in row-major order.
    nodes: Vec<Point>,
    parents: Vec<usize>,
    /// Infinity marks an unreached node, zero a settled center.
    distances: Vec<f64>,
    pending: Vec<PendingBlock>,
    /// Price of a center edge by length at unit cost; zero means not computed.
    unit_costs: Vec<f64>,
    cell_to_node: Vec<u32>,
    /// One list head per grid column, then one link per node.
    columns: Vec<usize>,
}

/// Fractional grid replanner with [`InterpolatedMovingGoalReplanner`] support.
///
/// `initialize` replaces the grid snapshot and request even if endpoint
/// validation fails. Reopen a blocked endpoint or replace an invalid goal
/// with [`InterpolatedMovingGoalReplanner::update_goal`] before retrying.
/// [`InterpolatedGridReplanner::replan`] revalidates both endpoints and
/// searches from scratch, reusing buffers but not labels or weighted prices.
///
/// For a complete path, `visited_nodes` counts settled graph nodes, including
/// both endpoints even when they coincide. Partial paths and start-only
/// fallbacks report zero visits; the center search that ran first is not
/// counted.
pub struct FieldDStar {
    grid: Option<Grid>,
    request: Option<InterpolatedSearchRequest>,
    cost_model: InterpolatedTraversalCostModel,
    scratch: FieldDStarScratch,
}

impl Default for FieldDStar {
    fn default() -> Self {
        Self::new()
    }
}

impl FieldDStar {
    /// Starts without a snapshot. Until `initialize`, edits have no effect
    /// and `replan` returns `NotInitialized`.
    #[must_use]
    pub fn new() -> Self {
        Self {
            grid: None,
            request: None,
            cost_model: InterpolatedTraversalCostModel::CellLengthWeightedV0,
            scratch: FieldDStarScratch::default(),
        }
    }

    fn solve(
        grid: &Grid,
        request: InterpolatedSearchRequest,
        cost_model: InterpolatedTraversalCostModel,
        scratch: &mut FieldDStarScratch,
    ) -> InterpolatedSearchResult {
        let Some(start_cell) = interpolated_point_to_cell(grid, request.start) else {
            return Err(crate::InterpolatedSearchError::InvalidStart {
                point: request.start,
            });
        };
        let Some(goal_cell) = interpolated_point_to_cell(grid, request.goal) else {
            return Err(crate::InterpolatedSearchError::InvalidGoal {
                point: request.goal,
            });
        };
        if request.start == request.goal {
            // The zero-cost goal wins the first tie. The graph counts both
            // endpoints even when their positions coincide.
            let path = InterpolatedPath::from_points(vec![request.start, request.goal], 0.0)?;
            return crate::replanning::interpolated_found(path, 2);
        }

        if let Some((path, visited_nodes)) =
            shortest_interpolated_path(grid, request, start_cell, goal_cell, cost_model, scratch)
        {
            // An edge that touches a center stays in one row, column or cell, so a
            // path through centers proves 4-connectivity. Only a direct diagonal
            // `[start, goal]` edge can cross a corner between disconnected regions.
            if path.points().len() == 2
                && start_cell.x != goal_cell.x
                && start_cell.y != goal_cell.y
                && !interpolated_cells_connected(grid, start_cell, goal_cell)
            {
                return disconnected_interpolated_outcome(grid, request, start_cell, cost_model);
            }
            return crate::replanning::interpolated_found(path, visited_nodes);
        }

        if !interpolated_cells_connected(grid, start_cell, goal_cell) {
            disconnected_interpolated_outcome(grid, request, start_cell, cost_model)
        } else {
            crate::replanning::interpolated_not_found(0)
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
        Self::solve(grid, request, self.cost_model, &mut self.scratch)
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
            (Some(grid), Some(request)) => {
                Self::solve(grid, request, self.cost_model, &mut self.scratch)
            }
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

/// Pending nodes among 64 consecutive indices. `lower_bound` is their exact
/// minimum label: offers only lower a label, and removing the minimum
/// recomputes it.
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

#[inline]
fn offer_node(pending: &mut [PendingBlock], node: usize, cost: f64) {
    pending[node / 64].offer(node, cost);
}

#[inline]
fn refresh_block_lower_bound(distances: &[f64], block: &mut PendingBlock, index: usize) {
    let mut word = block.bits;
    let mut minimum = f64::INFINITY;
    let base = index * 64;
    while word != 0 {
        let node = base + word.trailing_zeros() as usize;
        let cost = distances[node];
        if cost < minimum {
            minimum = cost;
        }
        word &= word - 1;
    }
    block.lower_bound = minimum;
}

/// Removes the node chosen by a scan in index order that switches only to a
/// label lower by more than `EPSILON`.
///
/// Such ties are not transitive, so the scan order decides the visit count and
/// the route. The shortcut must pick the same node as the full scan below it.
#[inline]
fn pop_next_pending(distances: &[f64], pending: &mut [PendingBlock]) -> Option<(usize, f64)> {
    let mut min_lb = f64::INFINITY;
    for block in pending.iter() {
        if block.lower_bound < min_lb {
            min_lb = block.lower_bound;
        }
    }
    if !min_lb.is_finite() {
        return None;
    }

    // The scan never leaves a label at or below `cutoff`, and always switches to
    // one from a label above `gap_hi`. So the first node within `cutoff` wins
    // unless an earlier label lies in between. Both limits use the scan's own
    // rounded additions.
    let cutoff = min_lb + EPSILON;
    let gap_hi = cutoff + EPSILON;
    let mut first_b = 0usize;
    let mut has_gap_before = false;
    for (index, block) in pending.iter().enumerate() {
        let lb = block.lower_bound;
        if lb <= cutoff {
            first_b = index;
            break;
        }
        if lb <= gap_hi {
            has_gap_before = true;
            break;
        }
    }

    if !has_gap_before {
        let block = &mut pending[first_b];
        let mut word = block.bits;
        let base = first_b * 64;
        let mut has_gap_node = false;
        let mut winner = None;
        let mut min_other = f64::INFINITY;
        while word != 0 {
            let bit = word.trailing_zeros() as usize;
            let node = base + bit;
            let cost = distances[node];
            word &= word - 1;
            if cost <= cutoff {
                winner = Some((node, bit, cost));
                break;
            }
            if cost < min_other {
                min_other = cost;
            }
            if cost <= gap_hi {
                has_gap_node = true;
                break;
            }
        }
        if !has_gap_node && let Some((node, bit, cost)) = winner {
            block.bits &= !(1u64 << bit);
            if cost == block.lower_bound {
                while word != 0 {
                    let rem = base + word.trailing_zeros() as usize;
                    let c = distances[rem];
                    if c < min_other {
                        min_other = c;
                    }
                    word &= word - 1;
                }
                block.lower_bound = min_other;
            }
            return Some((node, cost));
        }
    }

    // An earlier label in `(cutoff, gap_hi]` may keep its place against a
    // slightly lower one. Run the scan itself.
    let mut next = None;
    let mut current_cost = f64::INFINITY;
    for (index, block) in pending.iter_mut().enumerate() {
        if block.lower_bound + EPSILON >= current_cost {
            continue;
        }
        let mut word = block.bits;
        let mut minimum = f64::INFINITY;
        let base = index * 64;
        while word != 0 {
            let node = base + word.trailing_zeros() as usize;
            let cost = distances[node];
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
    let winner = next?;
    let b = winner / 64;
    let block = &mut pending[b];
    block.bits &= !(1u64 << (winner % 64));
    if current_cost == block.lower_bound {
        refresh_block_lower_bound(distances, block, b);
    }
    Some((winner, current_cost))
}

fn shortest_interpolated_path(
    grid: &Grid,
    request: InterpolatedSearchRequest,
    start_cell: Point,
    goal_cell: Point,
    cost_model: InterpolatedTraversalCostModel,
    scratch: &mut FieldDStarScratch,
) -> Option<(InterpolatedPath, usize)> {
    candidate_nodes(grid, request, start_cell, goal_cell, &mut scratch.nodes);
    let nodes = scratch.nodes.as_slice();
    let start_index = 0;
    let goal_index = 1;
    // Only the two endpoints can be off center. Keep exact cell coordinates
    // for all center-to-center edges and restore fractional positions at the ends.
    let position = |index: usize| match index {
        0 => request.start,
        1 => request.goal,
        _ => cell_center(nodes[index]),
    };

    scratch.parents.clear();
    scratch.parents.resize(nodes.len(), start_index);
    scratch.distances.clear();
    scratch.distances.resize(nodes.len(), f64::INFINITY);
    let parents = scratch.parents.as_mut_slice();
    let distances = scratch.distances.as_mut_slice();

    let block_count = nodes.len().div_ceil(64);
    scratch.pending.clear();
    scratch.pending.resize(
        block_count,
        PendingBlock {
            bits: 0,
            lower_bound: f64::INFINITY,
        },
    );
    let pending = scratch.pending.as_mut_slice();

    let distinct = distinct_center_crossings(grid);
    let all_unit = distinct && grid.is_unit_cost();
    // Off-center endpoints add nodes, so the node count cannot establish
    // whether the grid is free of walls.
    let open_unit = all_unit && grid.is_all_open();
    // Every open cell costs at least one. Cache the unit-cost sum by axis
    // length so this lower bound rounds like a priced edge, not an integer.
    if distinct {
        let max_axis = grid.width().max(grid.height());
        if scratch.unit_costs.len() < max_axis {
            scratch.unit_costs.resize(max_axis, 0.0);
        }
    }
    let unit_costs = scratch.unit_costs.as_mut_slice();
    let mut unit_price_len = |length: usize| -> Option<f64> {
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
            let length = start_cell.x.abs_diff(nodes[i].x) + start_cell.y.abs_diff(nodes[i].y);
            unit_price_len(length)
        } else {
            interpolated_segment_cost(grid, request.start, position(i), cost_model)
        };
        if let Some(cost) = step {
            distances[i] = cost;
            offer_node(pending, i, cost);
        }
    }
    let width = grid.width();
    let height = grid.height();
    let cells = grid.cells();
    let costs = grid.traversal_costs();
    // Rays stop at settled centers and compare running sums. Below 1e14,
    // f64 spacing is at most 1/64, small relative to a unit center step.
    // Larger cost ranges use row and column scans instead.
    let use_ray_index = distinct
        && nodes.len() <= u32::MAX as usize
        && grid.max_assigned_cost() as f64 * (grid.cell_count() as f64) < 1e14;
    scratch.cell_to_node.clear();
    scratch.columns.clear();
    let cell_to_node = &mut scratch.cell_to_node;
    let columns = &mut scratch.columns;
    let mut visited_nodes = 1;
    let goal_cost = loop {
        let (current, current_cost) = pop_next_pending(distances, pending)?;
        visited_nodes += 1;
        if current == goal_index {
            break current_cost;
        }
        // A zero label cannot improve. Later scans skip it and later rays stop there.
        distances[current] = 0.0;
        let from = nodes[current];
        if endpoint_edge(request.goal, cell_center(from)) {
            let distance = &mut distances[goal_index];
            if *distance != 0.0 {
                let step = if !distinct || !goal_center {
                    interpolated_segment_cost(grid, cell_center(from), request.goal, cost_model)
                } else {
                    let length = from.x.abs_diff(goal_cell.x) + from.y.abs_diff(goal_cell.y);
                    let minimum = unit_price_len(length);
                    if minimum.is_some_and(|cost| current_cost + cost + EPSILON >= *distance) {
                        None
                    } else if open_unit {
                        minimum
                    } else {
                        axis_center_cost(grid, from, goal_cell)
                    }
                };
                if let Some(step_cost) = step {
                    let candidate_cost = current_cost + step_cost;
                    if candidate_cost + EPSILON < *distance {
                        *distance = candidate_cost;
                        parents[goal_index] = current;
                        offer_node(pending, goal_index, candidate_cost);
                    }
                }
            }
        }
        if use_ray_index && nodes.len() - 2 > width + height {
            if cell_to_node.is_empty() {
                // Center nodes start at index two, so zero marks a blocked cell or
                // an endpoint's omitted center. Rays pass over an omitted center;
                // the goal is relaxed separately above.
                cell_to_node.resize(grid.cell_count(), 0);
                for (i, p) in nodes.iter().enumerate().skip(2) {
                    cell_to_node[p.y * width + p.x] = i as u32;
                }
            }
            let from_idx = from.y * width + from.x;
            let c0 = costs[from_idx] as f64;
            // The goal precedes every center in scan order, so no center with a
            // higher label settles before it. A ray ends once all later centers
            // would cost more than the goal.
            let goal_dist = distances[goal_index];
            let mut walk_ray = |stride: isize, max_steps: usize| {
                let mut idx = from_idx;
                let mut interior_sum = 0.0f64;
                for len in 1..=max_steps {
                    idx = idx.wrapping_add_signed(stride);
                    if cells[idx] != Cell::Open {
                        break;
                    }
                    let neighbor = cell_to_node[idx] as usize;
                    if all_unit {
                        if neighbor != 0 {
                            let distance = &mut distances[neighbor];
                            if *distance == 0.0 {
                                // This center already relaxed the rest of the ray. Its label
                                // was at most EPSILON above `current_cost` and the edge to
                                // it costs at least one, so nothing beyond can improve.
                                break;
                            }
                            if let Some(step_cost) = unit_price_len(len) {
                                let candidate_cost = current_cost + step_cost;
                                if candidate_cost > goal_dist + EPSILON {
                                    break;
                                }
                                if candidate_cost + EPSILON < *distance {
                                    *distance = candidate_cost;
                                    parents[neighbor] = current;
                                    offer_node(pending, neighbor, candidate_cost);
                                }
                            }
                        }
                    } else {
                        let ck = costs[idx] as f64;
                        if neighbor != 0 {
                            let distance = &mut distances[neighbor];
                            if *distance == 0.0 {
                                break;
                            }
                            if len == 1 {
                                let step_cost = 0.5 * c0 + 0.5 * ck;
                                let candidate_cost = current_cost + step_cost;
                                if candidate_cost + EPSILON < *distance {
                                    *distance = candidate_cost;
                                    parents[neighbor] = current;
                                    offer_node(pending, neighbor, candidate_cost);
                                }
                            } else {
                                // Allow for rounding when comparing the running
                                // sum with the current goal label.
                                if current_cost + (0.5 * c0 + interior_sum) * 0.999_999
                                    > goal_dist + EPSILON
                                {
                                    break;
                                }
                                // The running sum only prunes candidates. Label
                                // updates use `center_segment_cost` in travel order.
                                let approx = 0.5 * (c0 + ck) + interior_sum;
                                let pruned = len < 1_000_000 && approx.is_finite() && {
                                    let lb =
                                        approx * (1.0 - (len as f64 * 4.0 + 16.0) * f64::EPSILON);
                                    current_cost + lb + EPSILON >= *distance
                                };
                                if !pruned {
                                    let mut cur = from_idx;
                                    if let Some(step_cost) = center_segment_cost(len, || {
                                        let price = costs[cur];
                                        cur = cur.wrapping_add_signed(stride);
                                        Some(price)
                                    }) {
                                        let candidate_cost = current_cost + step_cost;
                                        if candidate_cost + EPSILON < *distance {
                                            *distance = candidate_cost;
                                            parents[neighbor] = current;
                                            offer_node(pending, neighbor, candidate_cost);
                                        }
                                    }
                                }
                            }
                        } else if current_cost + (0.5 * c0 + interior_sum) * 0.999_999
                            > goal_dist + EPSILON
                        {
                            break;
                        }
                        interior_sum += ck;
                    }
                }
            };
            walk_ray(-1, from.x);
            walk_ray(1, width - 1 - from.x);
            walk_ray(-(width as isize), from.y);
            walk_ray(width as isize, height - 1 - from.y);
            continue;
        }
        let mut relax = |neighbor: usize| {
            let distance = &mut distances[neighbor];
            if *distance == 0.0 {
                return;
            }
            let to = nodes[neighbor];
            let step = if !distinct {
                interpolated_segment_cost(grid, cell_center(from), position(neighbor), cost_model)
            } else {
                let length = from.x.abs_diff(to.x) + from.y.abs_diff(to.y);
                let minimum = unit_price_len(length);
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
                parents[neighbor] = current;
                offer_node(pending, neighbor, candidate_cost);
            }
        };
        // Avoid building an index for short searches or when scanning a row
        // and a column could already cost a full pass over the centers.
        if visited_nodes <= 3 || nodes.len() - 2 <= width + height {
            for (i, center) in nodes.iter().enumerate().skip(2) {
                if center.x == from.x || center.y == from.y {
                    relax(i);
                }
            }
            continue;
        }
        if columns.is_empty() {
            // Centers start at index two, so zero ends every column chain.
            columns.resize(width + nodes.len(), 0);
            let (heads, links) = columns.split_at_mut(width);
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
        let (heads, links) = columns.split_at(width);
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
        cursor = parents[cursor];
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
    nodes: &mut Vec<Point>,
) {
    // Endpoint-first, row-major order both breaks label ties and keeps each
    // row contiguous for relaxation. Keep an endpoint's center if it is distinct.
    nodes.clear();
    nodes.push(start_cell);
    nodes.push(goal_cell);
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
}

fn same_point(left: Point2, right: Point2) -> bool {
    (left.x - right.x).abs() <= EPSILON && (left.y - right.y).abs() <= EPSILON
}

fn cell_center(point: Point) -> Point2 {
    Point2::new(point.x as f64 + 0.5, point.y as f64 + 0.5)
}
