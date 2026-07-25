//! Private candidate: exact-integer D* Lite core for dynamic replanning.
//!
//! **Hypothesis:** exact integer labels plus a generation-aware frontier can
//! preserve restart-A* outcome and cost parity across update prefixes while
//! avoiding unnecessary recomputation.
//!
//! **Non-negotiable behavior:** retain invalid-input and no-path semantics.
//! Integer `g`/`rhs` labels replace float LPA* labels; incomplete compute never
//! returns a soft Found. Replan before initialize matches LPA* (`not_found(0)`).
//!
//! **Evidence and promotion:** ordinary `replanning` target while developing;
//! remains private beside D* Lite.

use std::cmp::Ordering;
use std::collections::{BTreeSet, BinaryHeap};

use crate::{
    grid::{Cell, Grid, GridEditError},
    path::Path,
    point::Point,
    replanning::GridReplanner,
    search::{SearchRequest, SearchResult},
};

const INF: u64 = u64::MAX;

/// Exact-integer LPA*/D* Lite [`GridReplanner`] candidate.
///
/// Destination-cell `traversal_cost` on 4-connected edges; integer `g`/`rhs`
/// labels and a generation-tagged frontier. Backing engine for the damage-adaptive
/// portfolio; remains private beside the public D* Lite surface.
pub struct DStarLiteExactIntegerCore {
    initialized: bool,
    grid: Grid,
    request: SearchRequest,
    g_costs: Vec<u64>,
    rhs_costs: Vec<u64>,
    queue: BinaryHeap<PriorityEntry>,
    generation: u64,
    visited_nodes: usize,
}

impl DStarLiteExactIntegerCore {
    /// Stable source-local candidate identity.
    pub const CANDIDATE_ID: &str = "dynamic-grid-replanning/C001-exact-integer-core";

    /// Creates an uninitialized core; call [`GridReplanner::initialize`] before replan.
    #[must_use]
    pub fn new() -> Self {
        Self {
            initialized: false,
            grid: Grid::new(1, 1).expect("grid dimensions are valid"),
            request: SearchRequest::new(Point::new(0, 0), Point::new(0, 0)),
            g_costs: Vec::new(),
            rhs_costs: Vec::new(),
            queue: BinaryHeap::new(),
            generation: 0,
            visited_nodes: 0,
        }
    }

    fn calculate_key(&self, p: Point) -> [u64; 2] {
        let idx = self.grid.index_of(p).unwrap();
        let g = self.g_costs[idx];
        let rhs = self.rhs_costs[idx];
        let min = g.min(rhs);
        let h = self.heuristic(p);
        [saturating_add_key(min, h), min]
    }

    fn heuristic(&self, p: Point) -> u64 {
        (p.x.abs_diff(self.request.goal.x) + p.y.abs_diff(self.request.goal.y)) as u64
    }

    fn search_state_is_ready(&self) -> bool {
        let n = self.grid.cell_count();
        self.g_costs.len() == n && self.rhs_costs.len() == n
    }

    fn update_vertex(&mut self, p: Point) {
        if !self.search_state_is_ready() {
            return;
        }
        let Some(idx) = self.grid.index_of(p) else {
            return;
        };
        if !self.grid.is_walkable(p) {
            self.rhs_costs[idx] = INF;
        } else if p == self.request.start {
            self.rhs_costs[idx] = 0;
        } else {
            let mut min_rhs = INF;
            let cost = self
                .grid
                .traversal_cost(p)
                .expect("walkable point has cost") as u64;
            for pred in self.grid.neighbors4(p) {
                let pred_idx = self.grid.index_of(pred).unwrap();
                min_rhs = min_rhs.min(saturating_add_cost(self.g_costs[pred_idx], cost));
            }
            self.rhs_costs[idx] = min_rhs;
        }

        if self.g_costs[idx] != self.rhs_costs[idx] {
            self.queue.push(PriorityEntry {
                point: p,
                key: self.calculate_key(p),
                generation: self.generation,
            });
        }
    }

    fn search_converged(&self) -> bool {
        if !self.search_state_is_ready() {
            return false;
        }
        let Some(goal_idx) = self.grid.index_of(self.request.goal) else {
            return false;
        };
        if self.g_costs[goal_idx] != self.rhs_costs[goal_idx] {
            return false;
        }
        match self.queue.peek() {
            None => true,
            Some(top) if top.generation != self.generation => true,
            Some(top) => top.key >= self.calculate_key(self.request.goal),
        }
    }

    fn compute_shortest_path(&mut self) -> ComputeOutcome {
        if !self.search_state_is_ready() {
            return ComputeOutcome::Converged;
        }
        let Some(goal_idx) = self.grid.index_of(self.request.goal) else {
            return ComputeOutcome::Converged;
        };

        let max_iterations = self.grid.cell_count().saturating_mul(64).max(4_096);
        let mut iterations = 0usize;

        while let Some(top) = self.queue.peek() {
            if top.generation != self.generation {
                self.queue.pop();
                continue;
            }
            let top_key = top.key;
            let goal_key = self.calculate_key(self.request.goal);
            if top_key >= goal_key && self.rhs_costs[goal_idx] == self.g_costs[goal_idx] {
                return ComputeOutcome::Converged;
            }

            let entry = self.queue.pop().unwrap();
            let u = entry.point;
            let u_idx = self.grid.index_of(u).unwrap();
            if entry.key != self.calculate_key(u) {
                continue;
            }
            if self.g_costs[u_idx] == self.rhs_costs[u_idx] {
                continue;
            }

            iterations += 1;
            if iterations > max_iterations {
                return ComputeOutcome::HitIterationCap;
            }
            self.visited_nodes += 1;

            if self.g_costs[u_idx] > self.rhs_costs[u_idx] {
                self.g_costs[u_idx] = self.rhs_costs[u_idx];
                for s in self.grid.neighbors4(u) {
                    self.update_vertex(s);
                }
            } else {
                self.g_costs[u_idx] = INF;
                self.update_vertex(u);
                for s in self.grid.neighbors4(u) {
                    self.update_vertex(s);
                }
            }
        }
        ComputeOutcome::Converged
    }

    fn finish_search(&mut self, outcome: ComputeOutcome) -> SearchResult {
        if !self.initialized {
            return crate::search::not_found(self.visited_nodes);
        }
        crate::search::validate_request(&self.grid, self.request)?;
        let Some(goal_idx) = self.grid.index_of(self.request.goal) else {
            return crate::search::not_found(self.visited_nodes);
        };
        if !self.search_state_is_ready() {
            return crate::search::not_found(self.visited_nodes);
        }
        if outcome == ComputeOutcome::HitIterationCap || !self.search_converged() {
            return crate::search::not_found(self.visited_nodes);
        }
        if self.g_costs[goal_idx] == INF {
            return crate::search::not_found(self.visited_nodes);
        }
        let Some(path) = self.reconstruct_path() else {
            return crate::search::not_found(self.visited_nodes);
        };
        crate::search::found(path, self.visited_nodes)
    }

    fn reconstruct_path(&self) -> Option<Path> {
        if !self.search_state_is_ready() {
            return None;
        }
        if !self.grid.is_walkable(self.request.start) || !self.grid.is_walkable(self.request.goal) {
            return None;
        }
        let mut steps = Vec::new();
        let mut current = self.request.goal;
        steps.push(current);
        let mut seen = BTreeSet::from([current]);
        let mut total_cost: usize = 0;

        while current != self.request.start {
            let mut best_neighbor = None;
            let mut min_candidate = INF;
            let step_cost_raw = self.grid.traversal_cost(current)?;
            let step_cost = step_cost_raw as u64;
            for neighbor in self.grid.neighbors4(current) {
                let neighbor_idx = self.grid.index_of(neighbor).unwrap();
                let candidate = saturating_add_cost(self.g_costs[neighbor_idx], step_cost);
                if candidate < min_candidate {
                    min_candidate = candidate;
                    best_neighbor = Some(neighbor);
                }
            }
            let next = best_neighbor?;
            if !seen.insert(next) {
                return None;
            }
            total_cost = total_cost.saturating_add(step_cost_raw);
            current = next;
            steps.push(current);
        }
        steps.reverse();
        Some(
            Path::from_steps_with_cost(steps, total_cost)
                .expect("path contains at least one point"),
        )
    }
}

impl Default for DStarLiteExactIntegerCore {
    fn default() -> Self {
        Self::new()
    }
}

impl GridReplanner for DStarLiteExactIntegerCore {
    fn name(&self) -> &'static str {
        "dstar-lite-exact-integer"
    }

    fn initialize(&mut self, grid: &Grid, request: SearchRequest) -> SearchResult {
        crate::search::validate_request(grid, request)?;
        self.initialized = true;
        self.grid = grid.clone();
        self.request = request;
        self.g_costs.clear();
        self.rhs_costs.clear();
        self.queue.clear();
        self.generation = self.generation.wrapping_add(1);
        self.visited_nodes = 0;

        let start_idx = self
            .grid
            .index_of(request.start)
            .expect("validated start has a grid index");
        let n = self.grid.cell_count();
        self.g_costs = vec![INF; n];
        self.rhs_costs = vec![INF; n];
        self.rhs_costs[start_idx] = 0;

        if request.start == request.goal {
            self.g_costs[start_idx] = 0;
            return crate::search::found(
                Path::from_steps(vec![request.start]).expect("path contains at least one point"),
                1,
            );
        }

        self.queue.push(PriorityEntry {
            point: request.start,
            key: self.calculate_key(request.start),
            generation: self.generation,
        });
        let outcome = self.compute_shortest_path();
        self.finish_search(outcome)
    }

    fn update_cell(&mut self, point: Point, cell: Cell) {
        if self.grid.set_cell(point, cell).is_err() {
            return;
        }
        self.update_vertex(point);
        for neighbor in self.grid.neighbors4(point) {
            self.update_vertex(neighbor);
        }
    }

    fn update_cost(&mut self, point: Point, cost: usize) -> Result<(), GridEditError> {
        self.grid.set_traversal_cost(point, cost)?;
        self.update_vertex(point);
        for neighbor in self.grid.neighbors4(point) {
            self.update_vertex(neighbor);
        }
        Ok(())
    }

    fn replan(&mut self) -> SearchResult {
        if !self.initialized {
            return crate::search::not_found(0);
        }
        self.visited_nodes = 0;
        let outcome = self.compute_shortest_path();
        let result = self.finish_search(outcome);
        if result.as_ref().is_ok_and(|o| o.is_found()) {
            return result;
        }
        let grid = self.grid.clone();
        let request = self.request;
        self.initialize(&grid, request)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ComputeOutcome {
    Converged,
    HitIterationCap,
}

#[derive(Debug)]
struct PriorityEntry {
    point: Point,
    key: [u64; 2],
    generation: u64,
}

impl PartialEq for PriorityEntry {
    fn eq(&self, other: &Self) -> bool {
        self.key == other.key && self.generation == other.generation
    }
}

impl Eq for PriorityEntry {}

impl Ord for PriorityEntry {
    fn cmp(&self, other: &Self) -> Ordering {
        for i in 0..2 {
            if self.key[i] < other.key[i] {
                return Ordering::Greater;
            }
            if self.key[i] > other.key[i] {
                return Ordering::Less;
            }
        }
        Ordering::Equal
    }
}

impl PartialOrd for PriorityEntry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn saturating_add_cost(a: u64, b: u64) -> u64 {
    if a == INF || b == INF {
        INF
    } else {
        a.saturating_add(b)
    }
}

fn saturating_add_key(a: u64, b: u64) -> u64 {
    saturating_add_cost(a, b)
}

#[cfg(test)]
mod tests {
    use super::DStarLiteExactIntegerCore;
    use crate::{
        algorithms::astar::AStar,
        grid::{Cell, Grid},
        point::Point,
        replanning::GridReplanner,
        search::{Pathfinder, SearchRequest},
    };

    #[test]
    fn cold_init_matches_astar() {
        let mut grid = Grid::new(12, 12).expect("grid");
        for k in 0..3 {
            grid.set_cell(Point::new(6, 4 + k), Cell::Blocked)
                .expect("valid grid edit");
        }
        let request = SearchRequest::new(Point::new(1, 5), Point::new(10, 5));
        let mut core = DStarLiteExactIntegerCore::new();
        let cold = core.initialize(&grid, request).expect("valid");
        let astar = AStar.search(&grid, request).expect("valid");
        assert!(cold.is_found());
        assert_eq!(cold.cost(), astar.cost());
    }

    #[test]
    fn incremental_replan_after_local_wall_matches_astar() {
        let mut grid = Grid::new(16, 16).expect("grid");
        let request = SearchRequest::new(Point::new(1, 8), Point::new(14, 8));
        let mut core = DStarLiteExactIntegerCore::new();
        let init = core.initialize(&grid, request).expect("valid");
        assert!(init.is_found());
        assert_eq!(
            init.cost(),
            AStar.search(&grid, request).expect("valid").cost()
        );

        for k in 0..5 {
            let p = Point::new(8, 6 + k);
            grid.set_cell(p, Cell::Blocked).expect("valid");
            core.update_cell(p, Cell::Blocked);
        }
        let repaired = core.replan().expect("valid");
        let restart = AStar.search(&grid, request).expect("valid");
        assert!(repaired.is_found());
        assert_eq!(repaired.cost(), restart.cost());
    }

    #[test]
    fn blocking_bridge_removes_path() {
        let grid = Grid::new(3, 1).expect("grid");
        let request = SearchRequest::new(Point::new(0, 0), Point::new(2, 0));
        let mut core = DStarLiteExactIntegerCore::new();
        assert!(core.initialize(&grid, request).expect("valid").is_found());
        core.update_cell(Point::new(1, 0), Cell::Blocked);
        assert!(!core.replan().expect("valid").is_found());
    }

    #[test]
    fn replan_before_init_is_not_found() {
        let mut core = DStarLiteExactIntegerCore::new();
        let result = core.replan().expect("no typed err");
        assert!(!result.is_found());
    }

    #[test]
    fn retains_candidate_id() {
        assert_eq!(
            DStarLiteExactIntegerCore::CANDIDATE_ID,
            "dynamic-grid-replanning/C001-exact-integer-core"
        );
    }
}
