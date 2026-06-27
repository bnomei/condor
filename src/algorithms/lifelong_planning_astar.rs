use std::cmp::Ordering;
use std::collections::{BTreeSet, BinaryHeap};

use crate::{
    grid::{Cell, Grid, GridTraversalCostError},
    path::Path,
    point::Point,
    replanning::GridReplanner,
    search::{SearchRequest, SearchResult},
};

pub struct LifelongPlanningAStar {
    grid: Grid,
    request: SearchRequest,
    g_costs: Vec<f64>,
    rhs_costs: Vec<f64>,
    queue: BinaryHeap<PriorityEntry>,
    visited_nodes: usize,
}

impl Default for LifelongPlanningAStar {
    fn default() -> Self {
        Self::new()
    }
}

impl LifelongPlanningAStar {
    #[must_use]
    pub fn new() -> Self {
        Self {
            grid: Grid::new(1, 1).expect("grid dimensions are valid"), // Placeholder
            request: SearchRequest::new(Point::new(0, 0), Point::new(0, 0)),
            g_costs: Vec::new(),
            rhs_costs: Vec::new(),
            queue: BinaryHeap::new(),
            visited_nodes: 0,
        }
    }

    fn calculate_key(&self, p: Point) -> [f64; 2] {
        let idx = self.grid.index_of(p).unwrap();
        let g = self.g_costs[idx];
        let rhs = self.rhs_costs[idx];
        let min = g.min(rhs);
        [min + self.heuristic(p), min]
    }

    fn heuristic(&self, p: Point) -> f64 {
        // Manhattan distance for 4-way grid
        (p.x as f64 - self.request.goal.x as f64).abs()
            + (p.y as f64 - self.request.goal.y as f64).abs()
    }

    fn search_state_is_ready(&self) -> bool {
        let cell_count = self.grid.cell_count();
        self.g_costs.len() == cell_count && self.rhs_costs.len() == cell_count
    }

    fn update_vertex(&mut self, p: Point) {
        if !self.search_state_is_ready() {
            return;
        }
        let Some(idx) = self.grid.index_of(p) else {
            return;
        };
        if !self.grid.is_walkable(p) {
            self.rhs_costs[idx] = f64::INFINITY;
        } else if p == self.request.start {
            self.rhs_costs[idx] = 0.0;
        } else {
            let mut min_rhs = f64::INFINITY;
            let cost = self
                .grid
                .traversal_cost(p)
                .expect("walkable point has cost") as f64;
            for pred in self.grid.neighbors4(p) {
                let pred_idx = self.grid.index_of(pred).unwrap();
                min_rhs = min_rhs.min(self.g_costs[pred_idx] + cost);
            }
            self.rhs_costs[idx] = min_rhs;
        }

        // Remove from queue if present
        // (In a real implementation we'd use a queue that supports removal/update)
        // Here we'll just let stale entries stay and skip them in compute_shortest_path

        if self.g_costs[idx] != self.rhs_costs[idx] {
            self.queue.push(PriorityEntry {
                point: p,
                key: self.calculate_key(p),
            });
        }
    }

    fn compute_shortest_path(&mut self) {
        if !self.search_state_is_ready() {
            return;
        }
        let Some(goal_idx) = self.grid.index_of(self.request.goal) else {
            return;
        };

        while let Some(top) = self.queue.peek() {
            let top_key = top.key;
            let goal_key = self.calculate_key(self.request.goal);

            if top_key >= goal_key && self.rhs_costs[goal_idx] == self.g_costs[goal_idx] {
                break;
            }

            let entry = self.queue.pop().unwrap();
            let u = entry.point;
            let u_idx = self.grid.index_of(u).unwrap();

            // Skip if the entry is stale (key changed)
            if entry.key != self.calculate_key(u) {
                continue;
            }

            self.visited_nodes += 1;

            if self.g_costs[u_idx] > self.rhs_costs[u_idx] {
                self.g_costs[u_idx] = self.rhs_costs[u_idx];
                for s in self.grid.neighbors4(u) {
                    self.update_vertex(s);
                }
            } else {
                self.g_costs[u_idx] = f64::INFINITY;
                self.update_vertex(u);
                for s in self.grid.neighbors4(u) {
                    self.update_vertex(s);
                }
            }
        }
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
            let mut min_candidate_cost = f64::INFINITY;
            let step_cost_raw = self.grid.traversal_cost(current)?;
            let step_cost = step_cost_raw as f64;

            for neighbor in self.grid.neighbors4(current) {
                let neighbor_idx = self.grid.index_of(neighbor).unwrap();
                let candidate_cost = self.g_costs[neighbor_idx] + step_cost;
                if candidate_cost < min_candidate_cost {
                    min_candidate_cost = candidate_cost;
                    best_neighbor = Some(neighbor);
                }
            }

            if let Some(next) = best_neighbor {
                if !seen.insert(next) {
                    return None;
                }
                // Accumulate the exact integer traversal cost and saturate on
                // overflow rather than wrapping (mirrors Dijkstra/AStar, which
                // treat usize::MAX as a representable maximum reported cost).
                total_cost = total_cost.saturating_add(step_cost_raw);
                current = next;
                steps.push(current);
            } else {
                return None;
            }
        }
        steps.reverse();
        Some(
            Path::from_steps_with_cost(steps, total_cost)
                .expect("path contains at least one point"),
        )
    }
}

impl GridReplanner for LifelongPlanningAStar {
    fn name(&self) -> &'static str {
        "lpa-star"
    }

    fn initialize(&mut self, grid: &Grid, request: SearchRequest) -> SearchResult {
        self.grid = grid.clone();
        self.request = request;
        self.g_costs.clear();
        self.rhs_costs.clear();
        self.queue.clear();
        self.visited_nodes = 0;

        let Some(start_idx) = self.grid.index_of(request.start) else {
            return SearchResult::not_found(0);
        };
        let Some(goal_idx) = self.grid.index_of(request.goal) else {
            return SearchResult::not_found(0);
        };
        let n = self.grid.cell_count();
        self.g_costs = vec![f64::INFINITY; n];
        self.rhs_costs = vec![f64::INFINITY; n];

        let start_walkable = self.grid.is_walkable(request.start);
        let goal_walkable = self.grid.is_walkable(request.goal);

        if start_walkable {
            self.rhs_costs[start_idx] = 0.0;
            if request.start == request.goal {
                self.g_costs[start_idx] = 0.0;
                return SearchResult::found(
                    Path::from_steps(vec![request.start])
                        .expect("path contains at least one point"),
                    1,
                );
            }

            self.queue.push(PriorityEntry {
                point: request.start,
                key: self.calculate_key(request.start),
            });

            self.compute_shortest_path();
        }

        if !start_walkable || !goal_walkable {
            // The endpoints are unwalkable, but the per-cell search state stays
            // allocated (and the start is already seeded when walkable). Later
            // update_cell/update_cost calls that make the endpoints walkable can
            // then boot the queue through update_vertex and replan() recovers,
            // without forcing callers to re-initialize.
            return SearchResult::not_found(self.visited_nodes);
        }

        if self.g_costs[goal_idx] == f64::INFINITY {
            return SearchResult::not_found(self.visited_nodes);
        }

        let Some(path) = self.reconstruct_path() else {
            return SearchResult::not_found(self.visited_nodes);
        };

        SearchResult::found(path, self.visited_nodes)
    }

    fn update_cell(&mut self, point: Point, cell: Cell) {
        if !self.grid.set_cell(point, cell) {
            return;
        }
        // LPA* update: update the vertex and its neighbors
        self.update_vertex(point);
        for neighbor in self.grid.neighbors4(point) {
            self.update_vertex(neighbor);
        }
    }

    fn update_cost(&mut self, point: Point, cost: usize) -> Result<bool, GridTraversalCostError> {
        let updated = self.grid.set_traversal_cost(point, cost)?;
        if updated {
            self.update_vertex(point);
            for neighbor in self.grid.neighbors4(point) {
                self.update_vertex(neighbor);
            }
        }
        Ok(updated)
    }

    fn replan(&mut self) -> SearchResult {
        self.visited_nodes = 0;
        self.compute_shortest_path();

        let Some(goal_idx) = self.grid.index_of(self.request.goal) else {
            return SearchResult::not_found(self.visited_nodes);
        };
        if !self.search_state_is_ready() {
            return SearchResult::not_found(self.visited_nodes);
        }
        if self.g_costs[goal_idx] == f64::INFINITY {
            return SearchResult::not_found(self.visited_nodes);
        }

        let Some(path) = self.reconstruct_path() else {
            return SearchResult::not_found(self.visited_nodes);
        };

        SearchResult::found(path, self.visited_nodes)
    }
}

#[derive(Debug)]
struct PriorityEntry {
    point: Point,
    key: [f64; 2],
}

impl PartialEq for PriorityEntry {
    fn eq(&self, other: &Self) -> bool {
        self.key == other.key
    }
}

impl Eq for PriorityEntry {}

impl Ord for PriorityEntry {
    fn cmp(&self, other: &Self) -> Ordering {
        // Compare keys lexicographically, reversed for min-heap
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

#[cfg(test)]
mod tests {
    use super::LifelongPlanningAStar;
    use crate::{Cell, Grid, Point, SearchRequest, replanning::GridReplanner};

    #[test]
    fn blocking_the_only_bridge_cell_removes_the_path() {
        let grid = Grid::new(3, 1).expect("grid dimensions are valid");
        let request = SearchRequest::new(Point::new(0, 0), Point::new(2, 0));
        let mut replanner = LifelongPlanningAStar::new();

        let initial = replanner.initialize(&grid, request);
        assert!(initial.is_found());
        assert_eq!(initial.stats.path_cost, Some(2));

        replanner.update_cell(Point::new(1, 0), Cell::Blocked);
        let repaired = replanner.replan();
        assert!(!repaired.is_found());
    }

    #[test]
    fn blocking_the_goal_removes_the_path() {
        let grid = Grid::new(3, 1).expect("grid dimensions are valid");
        let request = SearchRequest::new(Point::new(0, 0), Point::new(2, 0));
        let mut replanner = LifelongPlanningAStar::new();

        let initial = replanner.initialize(&grid, request);
        assert!(initial.is_found());

        replanner.update_cell(Point::new(2, 0), Cell::Blocked);
        let repaired = replanner.replan();
        assert!(!repaired.is_found());
    }

    #[test]
    fn reopening_the_start_restores_the_path() {
        let grid = Grid::new(3, 1).expect("grid dimensions are valid");
        let request = SearchRequest::new(Point::new(0, 0), Point::new(2, 0));
        let mut replanner = LifelongPlanningAStar::new();

        let initial = replanner.initialize(&grid, request);
        assert!(initial.is_found());

        replanner.update_cell(Point::new(0, 0), Cell::Blocked);
        let blocked = replanner.replan();
        assert!(!blocked.is_found());

        replanner.update_cell(Point::new(0, 0), Cell::Open);
        let reopened = replanner.replan();
        assert!(reopened.is_found());
        assert_eq!(reopened.stats.path_cost, Some(2));
    }

    #[test]
    fn unblocking_a_start_blocked_at_init_recovers_via_update_then_replan() {
        // The start is unwalkable when initialize runs, so the initial search
        // fails. A failed init must still allocate the per-cell search state so
        // that unblocking the start with update_cell boots the queue and the
        // following replan finds a path, without re-initializing.
        let mut grid = Grid::new(3, 1).expect("grid dimensions are valid");
        assert!(grid.set_cell(Point::new(0, 0), Cell::Blocked));
        let request = SearchRequest::new(Point::new(0, 0), Point::new(2, 0));
        let mut replanner = LifelongPlanningAStar::new();

        let initial = replanner.initialize(&grid, request);
        assert!(!initial.is_found());

        replanner.update_cell(Point::new(0, 0), Cell::Open);
        let recovered = replanner.replan();
        assert!(recovered.is_found());
        assert_eq!(recovered.stats.path_cost, Some(2));
    }

    #[test]
    fn unblocking_a_goal_blocked_at_init_recovers_via_update_then_replan() {
        // Symmetric to the start case: the goal is unwalkable at init time. The
        // walkable start is seeded during the failed init so that unblocking the
        // goal later lets replan reconstruct a path.
        let mut grid = Grid::new(3, 1).expect("grid dimensions are valid");
        assert!(grid.set_cell(Point::new(2, 0), Cell::Blocked));
        let request = SearchRequest::new(Point::new(0, 0), Point::new(2, 0));
        let mut replanner = LifelongPlanningAStar::new();

        let initial = replanner.initialize(&grid, request);
        assert!(!initial.is_found());

        replanner.update_cell(Point::new(2, 0), Cell::Open);
        let recovered = replanner.replan();
        assert!(recovered.is_found());
        assert_eq!(recovered.stats.path_cost, Some(2));
    }

    #[test]
    fn reports_saturated_cost_on_large_traversal_cost() {
        // Middle cell has the maximum traversal cost; the true reconstructed
        // cost (MAX + 1) overflows usize and must saturate to usize::MAX rather
        // than wrapping to a small value.
        let mut grid = Grid::new(3, 1).expect("grid dimensions are valid");
        assert_eq!(
            grid.set_traversal_cost(Point::new(1, 0), usize::MAX),
            Ok(true)
        );

        let request = SearchRequest::new(Point::new(0, 0), Point::new(2, 0));
        let mut replanner = LifelongPlanningAStar::new();

        let initial = replanner.initialize(&grid, request);
        assert!(initial.is_found());
        assert_eq!(initial.stats.path_cost, Some(usize::MAX));
        assert_eq!(
            initial.path.expect("path should exist").cost(),
            usize::MAX
        );
    }
}
