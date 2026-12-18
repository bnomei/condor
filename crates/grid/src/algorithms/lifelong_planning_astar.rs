//! Lifelong Planning A* (LPA*) repairs routes between fixed grid endpoints.
//!
//! [`crate::algorithms::d_star_lite::DStarLite`] uses this engine. Each edit refreshes
//! one-step lookahead (`rhs`) near the changed cell. [`GridReplanner::replan`]
//! resumes the lazy heap to propagate differences from settled costs (`g`).
//! Only a consistent goal with no smaller pending key permits reconstruction.

use std::cmp::Ordering;
use std::collections::BinaryHeap;

use crate::{
    grid::{Cell, Grid, GridEditError},
    path::Path,
    point::Point,
    replanning::GridReplanner,
    search::{SearchRequest, SearchResult},
};

/// Incremental LPA* [`GridReplanner`] for dynamic weighted grids.
///
/// Initialization validates both endpoints before replacing the owned grid.
/// A path charges each entered cell, excluding the start. Search labels use
/// `f64`; reconstruction sums integer costs, saturating at `usize::MAX`.
///
/// The engine uses an internal iteration cap, not the budget on [`SearchRequest`].
/// If a repair hits the cap or otherwise returns `NoPath`, `replan` retries
/// from scratch on the edited grid. If that search converges without reaching
/// the goal, subsequent calls reuse `NoPath` and its visit count until the
/// next accepted edit or reinitialization.
pub struct LifelongPlanningAStar {
    state: SearchState,
    grid: Grid,
    request: SearchRequest,
    costs: Vec<VertexCosts>,
    queue: OpenSet,
    visited_nodes: usize,
}

/// Settled cost and one-step lookahead, exact for integer costs below 2^53.
#[derive(Clone, Copy)]
struct VertexCosts {
    g: f64,
    rhs: f64,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SearchState {
    Uninitialized,
    Active,
    /// The goal is consistent with `g == rhs == ∞` and the heap is empty.
    Disconnected,
}

/// Result of the main LPA* compute loop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ComputeOutcome {
    /// Queue drained or top-key ≥ goal-key with consistent goal.
    Converged,
    /// Safety cap hit; search is incomplete (must not return soft success).
    HitIterationCap,
}

impl Default for LifelongPlanningAStar {
    fn default() -> Self {
        Self::new()
    }
}

impl LifelongPlanningAStar {
    /// Creates an uninitialized replanner; call [`GridReplanner::initialize`] before replan.
    #[must_use]
    pub fn new() -> Self {
        Self {
            state: SearchState::Uninitialized,
            grid: Grid::new(1, 1).expect("grid dimensions are valid"),
            request: SearchRequest::new(Point::new(0, 0), Point::new(0, 0)),
            costs: Vec::new(),
            queue: OpenSet::Compact(BinaryHeap::new()),
            visited_nodes: 0,
        }
    }

    fn update_neighborhood(&mut self, point: Point) {
        if self.state == SearchState::Uninitialized {
            return;
        }
        self.state = SearchState::Active;
        let mut refresh = |p: Point, idx: usize| {
            let rhs = match self.grid.traversal_cost_at_index(idx) {
                None => f64::INFINITY,
                Some(_) if p == self.request.start => 0.0,
                Some(cost) => {
                    let mut best = f64::INFINITY;
                    self.grid.for_each_neighbor4(p, |_, pred_idx| {
                        best = best.min(self.costs[pred_idx].g + cost as f64);
                    });
                    best
                }
            };
            self.costs[idx].rhs = rhs;
            enqueue_if_inconsistent(&mut self.queue, idx, p, self.request.goal, self.costs[idx]);
        };

        refresh(
            point,
            self.grid.index_of(point).expect("valid updated cell"),
        );
        self.grid.for_each_neighbor4(point, refresh);
    }

    fn search_converged(&self, goal_idx: usize) -> bool {
        // At a consistent goal both key components equal g: its heuristic is zero.
        let VertexCosts { g, rhs } = self.costs[goal_idx];
        rhs == g && self.queue.min_key().is_none_or(|key| key >= [g, g])
    }

    fn compute_shortest_path(&mut self) -> ComputeOutcome {
        let Some(goal_idx) = self.grid.index_of(self.request.goal) else {
            return ComputeOutcome::Converged;
        };

        let max_iterations = self.grid.cell_count().saturating_mul(64).max(4_096);
        let mut iterations = 0usize;

        while !self.search_converged(goal_idx) {
            let Some((u_idx, queued_cost)) = self.queue.pop() else {
                break;
            };
            let VertexCosts { g, rhs } = self.costs[u_idx];
            // The goal is fixed until the queue is cleared. Only min(g, rhs)
            // can change either component of a queued vertex's key.
            if g == rhs || queued_cost != g.min(rhs) {
                continue;
            }

            iterations += 1;
            if iterations > max_iterations {
                return ComputeOutcome::HitIterationCap;
            }

            self.visited_nodes += 1;
            let u = self.grid.point_from_index(u_idx);

            if g > rhs {
                // Only u got cheaper. Its edge is the only one that can lower
                // a successor's lookahead; the start's zero remains minimal.
                self.costs[u_idx].g = rhs;
                self.grid.for_each_neighbor4(u, |s, idx| {
                    let successor = &mut self.costs[idx];
                    if rhs < successor.rhs {
                        let step = self
                            .grid
                            .traversal_cost_at_index(idx)
                            .expect("walkable neighbor") as f64;
                        successor.rhs = successor.rhs.min(rhs + step);
                    }
                    enqueue_if_inconsistent(&mut self.queue, idx, s, self.request.goal, *successor);
                });
            } else {
                // Underconsistent: g ← ∞, then re-evaluate u and successors.
                self.costs[u_idx].g = f64::INFINITY;
                self.update_neighborhood(u);
            }
        }

        ComputeOutcome::Converged
    }

    fn finish_search(&mut self, outcome: ComputeOutcome) -> SearchResult {
        crate::search::validate_request(&self.grid, self.request)?;
        let Some(goal_idx) = self.grid.index_of(self.request.goal) else {
            unreachable!("validated goal has a grid index");
        };

        if outcome == ComputeOutcome::HitIterationCap || !self.search_converged(goal_idx) {
            return crate::search::not_found(self.visited_nodes);
        }

        if self.costs[goal_idx].g == f64::INFINITY {
            self.state = SearchState::Disconnected;
            return crate::search::not_found(self.visited_nodes);
        }

        let Some(path) = self.reconstruct_path(goal_idx) else {
            return crate::search::not_found(self.visited_nodes);
        };

        crate::search::found(path, self.visited_nodes)
    }

    fn reconstruct_path(&self, mut current_idx: usize) -> Option<Path> {
        let mut current = self.request.goal;
        let mut steps = vec![current];
        let mut checkpoint = current_idx;
        let mut total_cost: usize = 0;

        while current != self.request.start {
            let mut best_neighbor = None;
            let mut min_candidate_cost = f64::INFINITY;
            let step_cost_raw = self.grid.traversal_cost_at_index(current_idx)?;
            let step_cost = step_cost_raw as f64;

            self.grid
                .for_each_neighbor4(current, |neighbor, neighbor_idx| {
                    let candidate_cost = self.costs[neighbor_idx].g + step_cost;
                    if candidate_cost < min_candidate_cost {
                        min_candidate_cost = candidate_cost;
                        best_neighbor = Some((neighbor, neighbor_idx));
                    }
                });

            (current, current_idx) = best_neighbor?;
            // The predecessor is deterministic, even when f64 rounding ties
            // large costs. Brent's doubling windows catch cycles without a set.
            if current_idx == checkpoint {
                return None;
            }
            total_cost = total_cost.saturating_add(step_cost_raw);
            steps.push(current);
            if steps.len().is_power_of_two() {
                checkpoint = current_idx;
            }
        }
        steps.reverse();
        Some(
            Path::from_steps_with_cost(steps, total_cost)
                .expect("path contains at least one point"),
        )
    }

    // Keep the owned snapshot and reusable storage, not the labels: even a
    // different grid shape can have the same number of cells.
    fn cold_start(&mut self) -> SearchResult {
        let request = self.request;
        self.state = SearchState::Active;
        self.queue.clear();
        self.visited_nodes = 0;

        let start_idx = self
            .grid
            .index_of(request.start)
            .expect("validated start has a grid index");
        let n = self.grid.cell_count();
        let unreached = VertexCosts {
            g: f64::INFINITY,
            rhs: f64::INFINITY,
        };
        if self.costs.len() == n {
            self.costs.fill(unreached);
        } else {
            self.costs = vec![unreached; n];
        }

        self.costs[start_idx].rhs = 0.0;
        if request.start == request.goal {
            self.costs[start_idx].g = 0.0;
            return crate::search::found(
                Path::from_steps(vec![request.start]).expect("path contains at least one point"),
                1,
            );
        }

        self.queue.push(start_idx, request.start, request.goal, 0.0);

        let outcome = self.compute_shortest_path();
        self.finish_search(outcome)
    }
}

impl GridReplanner for LifelongPlanningAStar {
    fn name(&self) -> &'static str {
        "lpa-star"
    }

    fn initialize(&mut self, grid: &Grid, request: SearchRequest) -> SearchResult {
        crate::search::validate_request(grid, request)?;
        self.grid = grid.clone();
        self.request = request;
        self.cold_start()
    }

    fn update_cell(&mut self, point: Point, cell: Cell) {
        if self.grid.set_cell(point, cell).is_err() {
            return;
        }
        self.update_neighborhood(point);
    }

    fn update_cost(&mut self, point: Point, cost: usize) -> Result<(), GridEditError> {
        self.grid.set_traversal_cost(point, cost)?;
        self.update_neighborhood(point);
        Ok(())
    }

    fn replan(&mut self) -> SearchResult {
        match self.state {
            SearchState::Uninitialized => return crate::search::not_found(0),
            SearchState::Disconnected => return crate::search::not_found(self.visited_nodes),
            SearchState::Active => {}
        }
        self.visited_nodes = 0;
        let outcome = self.compute_shortest_path();
        let result = self.finish_search(outcome)?;
        if result.is_found() {
            Ok(result)
        } else {
            self.cold_start()
        }
    }
}

struct PriorityEntry<K> {
    index: usize,
    key: K,
}

// Both encodings order (m + Manhattan distance, m), where m = min(g, rhs).
// Widen the whole heap when the estimate, not just m, exceeds u32::MAX.
enum OpenSet {
    Compact(BinaryHeap<PriorityEntry<u64>>),
    Wide(BinaryHeap<PriorityEntry<u128>>),
}

impl OpenSet {
    fn clear(&mut self) {
        // Reuse the allocation even after widening: the same costs can
        // force another promotion on every cold restart.
        match self {
            Self::Compact(heap) => heap.clear(),
            Self::Wide(heap) => heap.clear(),
        }
    }

    fn min_key(&self) -> Option<[f64; 2]> {
        match self {
            Self::Compact(heap) => heap.peek().map(|e| unpack(e.key)),
            Self::Wide(heap) => heap.peek().map(|e| {
                [
                    f64::from_bits((e.key >> 64) as u64),
                    f64::from_bits(e.key as u64),
                ]
            }),
        }
    }

    fn pop(&mut self) -> Option<(usize, f64)> {
        match self {
            Self::Compact(heap) => heap.pop().map(|e| (e.index, unpack(e.key)[1])),
            Self::Wide(heap) => heap.pop().map(|e| (e.index, f64::from_bits(e.key as u64))),
        }
    }

    fn push(&mut self, index: usize, p: Point, goal: Point, min: f64) {
        let heuristic = (p.x as f64 - goal.x as f64).abs() + (p.y as f64 - goal.y as f64).abs();
        let f = min + heuristic;
        if let Self::Compact(heap) = self {
            // Both costs are integral, and min <= f.
            if f <= u32::MAX as f64 {
                let key = (u64::from(f as u32) << 32) | u64::from(min as u32);
                heap.push(PriorityEntry { index, key });
                return;
            }
            // Keep a single heap in the same order, including duplicates.
            // Splitting priorities into separate heaps would reorder ties.
            let entries = heap
                .drain()
                .map(|e| PriorityEntry {
                    index: e.index,
                    key: wide_key(unpack(e.key)),
                })
                .collect::<Vec<_>>();
            *self = Self::Wide(BinaryHeap::from(entries));
        }
        let Self::Wide(heap) = self else {
            unreachable!()
        };
        heap.push(PriorityEntry {
            index,
            key: wide_key([f, min]),
        });
    }
}

fn unpack(key: u64) -> [f64; 2] {
    [(key >> 32) as u32 as f64, key as u32 as f64]
}

fn wide_key([f, g]: [f64; 2]) -> u128 {
    // Nonnegative costs have no NaNs or -0, so the bit patterns preserve order.
    (u128::from(f.to_bits()) << 64) | u128::from(g.to_bits())
}

fn enqueue_if_inconsistent(
    queue: &mut OpenSet,
    index: usize,
    point: Point,
    goal: Point,
    VertexCosts { g, rhs }: VertexCosts,
) {
    if g != rhs {
        queue.push(index, point, goal, g.min(rhs));
    }
}

impl<K: PartialEq> PartialEq for PriorityEntry<K> {
    fn eq(&self, other: &Self) -> bool {
        self.key == other.key
    }
}

impl<K: Eq> Eq for PriorityEntry<K> {}

impl<K: Ord> Ord for PriorityEntry<K> {
    fn cmp(&self, other: &Self) -> Ordering {
        other.key.cmp(&self.key)
    }
}

impl<K: Ord> PartialOrd for PriorityEntry<K> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[cfg(test)]
mod tests {
    use super::LifelongPlanningAStar;
    use crate::{Cell, Grid, GridSearchError, Point, SearchRequest, replanning::GridReplanner};

    #[test]
    fn blocking_the_only_bridge_cell_removes_the_path() {
        let grid = Grid::new(3, 1).expect("grid dimensions are valid");
        let request = SearchRequest::new(Point::new(0, 0), Point::new(2, 0));
        let mut replanner = LifelongPlanningAStar::new();

        let initial = replanner.initialize(&grid, request);
        assert!(initial.as_ref().expect("valid search request").is_found());
        assert_eq!(
            initial.as_ref().expect("valid search request").cost(),
            Some(2)
        );

        replanner.update_cell(Point::new(1, 0), Cell::Blocked);
        let repaired = replanner.replan();
        assert!(!repaired.as_ref().expect("valid search request").is_found());
        assert_eq!(replanner.replan(), repaired);

        replanner.update_cell(Point::new(1, 0), Cell::Open);
        assert_eq!(replanner.replan().unwrap().cost(), Some(2));
    }

    #[test]
    fn blocking_the_goal_removes_the_path() {
        let grid = Grid::new(3, 1).expect("grid dimensions are valid");
        let request = SearchRequest::new(Point::new(0, 0), Point::new(2, 0));
        let mut replanner = LifelongPlanningAStar::new();

        let initial = replanner.initialize(&grid, request);
        assert!(initial.as_ref().expect("valid search request").is_found());

        replanner.update_cell(Point::new(2, 0), Cell::Blocked);
        let repaired = replanner.replan();
        assert_eq!(
            repaired,
            Err(GridSearchError::InvalidGoal {
                point: Point::new(2, 0),
            })
        );
    }

    #[test]
    fn reopening_the_start_restores_the_path() {
        let grid = Grid::new(3, 1).expect("grid dimensions are valid");
        let request = SearchRequest::new(Point::new(0, 0), Point::new(2, 0));
        let mut replanner = LifelongPlanningAStar::new();

        let initial = replanner.initialize(&grid, request);
        assert!(initial.as_ref().expect("valid search request").is_found());

        replanner.update_cell(Point::new(0, 0), Cell::Blocked);
        let blocked = replanner.replan();
        assert_eq!(
            blocked,
            Err(GridSearchError::InvalidStart {
                point: Point::new(0, 0),
            })
        );

        replanner.update_cell(Point::new(0, 0), Cell::Open);
        let reopened = replanner.replan();
        assert!(reopened.as_ref().expect("valid search request").is_found());
        assert_eq!(
            reopened.as_ref().expect("valid search request").cost(),
            Some(2)
        );
    }

    #[test]
    fn unblocking_a_start_blocked_at_init_recovers_via_update_then_replan() {
        let mut grid = Grid::new(3, 1).expect("grid dimensions are valid");
        grid.set_cell(Point::new(0, 0), Cell::Blocked)
            .expect("valid grid edit");
        let request = SearchRequest::new(Point::new(0, 0), Point::new(2, 0));
        let mut replanner = LifelongPlanningAStar::new();

        let initial = replanner.initialize(&grid, request);
        assert_eq!(
            initial,
            Err(GridSearchError::InvalidStart {
                point: Point::new(0, 0),
            })
        );

        grid.set_cell(Point::new(0, 0), Cell::Open)
            .expect("valid grid edit");
        let recovered = replanner.initialize(&grid, request);
        assert!(recovered.as_ref().expect("valid search request").is_found());
        assert_eq!(
            recovered.as_ref().expect("valid search request").cost(),
            Some(2)
        );
    }

    #[test]
    fn unblocking_a_goal_blocked_at_init_recovers_via_update_then_replan() {
        let mut grid = Grid::new(3, 1).expect("grid dimensions are valid");
        grid.set_cell(Point::new(2, 0), Cell::Blocked)
            .expect("valid grid edit");
        let request = SearchRequest::new(Point::new(0, 0), Point::new(2, 0));
        let mut replanner = LifelongPlanningAStar::new();

        let initial = replanner.initialize(&grid, request);
        assert_eq!(
            initial,
            Err(GridSearchError::InvalidGoal {
                point: Point::new(2, 0),
            })
        );

        grid.set_cell(Point::new(2, 0), Cell::Open)
            .expect("valid grid edit");
        let recovered = replanner.initialize(&grid, request);
        assert!(recovered.as_ref().expect("valid search request").is_found());
        assert_eq!(
            recovered.as_ref().expect("valid search request").cost(),
            Some(2)
        );
    }

    #[test]
    fn reprices_routes_straddling_the_compact_priority_limit() {
        let mut grid = Grid::new(4, 2).unwrap();
        let direct = Point::new(1, 0);
        let detour = Point::new(0, 1);
        let limit = u32::MAX as usize;
        // The direct estimate fits exactly. The detour's cost so far fits,
        // but adding its remaining four steps takes it over the limit.
        grid.set_traversal_cost(direct, limit - 2).unwrap();
        grid.set_traversal_cost(detour, limit - 3).unwrap();
        let request = SearchRequest::new(Point::new(0, 0), Point::new(3, 0));
        let mut replanner = LifelongPlanningAStar::new();
        let initial = replanner.initialize(&grid, request).unwrap();
        assert_eq!(initial.cost(), Some(limit));
        assert_eq!(initial.path().unwrap().steps()[1], direct);

        replanner.update_cost(direct, limit).unwrap();
        let repaired = replanner.replan().unwrap();
        assert_eq!(repaired.cost(), Some(limit.saturating_add(1)));
        assert_eq!(repaired.path().unwrap().steps()[1], detour);
    }

    #[test]
    fn reports_saturated_cost_on_large_traversal_cost() {
        let mut grid = Grid::new(3, 1).expect("grid dimensions are valid");
        assert_eq!(
            grid.set_traversal_cost(Point::new(1, 0), usize::MAX),
            Ok(())
        );

        let request = SearchRequest::new(Point::new(0, 0), Point::new(2, 0));
        let mut replanner = LifelongPlanningAStar::new();

        let initial = replanner.initialize(&grid, request);
        assert!(initial.as_ref().expect("valid search request").is_found());
        assert_eq!(
            initial.as_ref().expect("valid search request").cost(),
            Some(usize::MAX)
        );
        assert_eq!(
            initial
                .as_ref()
                .expect("valid search request")
                .path()
                .expect("path should exist")
                .cost(),
            usize::MAX
        );
    }

    #[test]
    fn cold_init_open_field_with_mid_wall_matches_astar() {
        use crate::{AStar, Pathfinder};

        let mut grid = Grid::new(24, 24).expect("grid");
        for k in 0..3 {
            grid.set_cell(Point::new(12, 8 + k), Cell::Blocked)
                .expect("valid grid edit");
        }
        let request = SearchRequest::new(Point::new(2, 9), Point::new(20, 9));
        let mut lpa = LifelongPlanningAStar::new();
        let cold = lpa.initialize(&grid, request);
        let astar = AStar.search(&grid, request);
        assert!(
            cold.as_ref().expect("valid search request").is_found()
                && astar.as_ref().expect("valid search request").is_found()
        );
        assert_eq!(
            cold.as_ref().expect("valid search request").cost(),
            astar.as_ref().expect("valid search request").cost()
        );
        let cap = grid.cell_count().saturating_mul(64);
        assert!(
            cold.as_ref()
                .expect("valid search request")
                .stats()
                .visited_nodes
                < cap,
            "must not thrash to iteration cap (visited={})",
            cold.as_ref()
                .expect("valid search request")
                .stats()
                .visited_nodes
        );
    }

    #[test]
    fn incremental_replan_after_local_wall_matches_astar() {
        use crate::{AStar, Pathfinder};

        let mut grid = Grid::new(32, 32).expect("grid");
        let request = SearchRequest::new(Point::new(2, 16), Point::new(28, 16));
        let mut lpa = LifelongPlanningAStar::new();
        let init = lpa.initialize(&grid, request);
        assert!(init.as_ref().expect("valid search request").is_found());
        assert_eq!(
            init.as_ref().expect("valid search request").cost(),
            AStar
                .search(&grid, request)
                .as_ref()
                .expect("valid search request")
                .cost()
        );

        for k in 0..5 {
            let p = Point::new(16, 14 + k);
            grid.set_cell(p, Cell::Blocked).expect("valid grid edit");
            lpa.update_cell(p, Cell::Blocked);
        }
        let repaired = lpa.replan();
        let restart = AStar.search(&grid, request);
        assert!(
            repaired.as_ref().expect("valid search request").is_found()
                && restart.as_ref().expect("valid search request").is_found()
        );
        assert_eq!(
            repaired.as_ref().expect("valid search request").cost(),
            restart.as_ref().expect("valid search request").cost()
        );
        let cap = grid.cell_count().saturating_mul(64);
        assert!(
            repaired
                .as_ref()
                .expect("valid search request")
                .stats()
                .visited_nodes
                < cap
        );
    }
}
