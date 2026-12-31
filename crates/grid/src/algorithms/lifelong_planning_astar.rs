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

/// Unreachable marker in compact labels. Compact sums saturate in `u64`, so a
/// step near `usize::MAX` widens the storage instead of wrapping to a low label.
const INF_U32: u32 = u32::MAX;

/// Incremental LPA* [`GridReplanner`] for dynamic weighted grids.
///
/// Initialization validates both endpoints before replacing the snapshot.
/// An invalid request leaves the previous search intact. Blocking an endpoint
/// after initialization instead makes `replan` return an endpoint error until
/// the cell is reopened or a new request is initialized.
///
/// Each step charges the entered cell, excluding the start. Reconstruction
/// sums integer costs, saturating at `usize::MAX`. Search uses `u32` labels
/// until the grid, a label or an estimate requires `f64` storage. Above 2^53,
/// rounding can make different costs compare equal: the route may not be the
/// cheapest, and a connected goal can return `NoPath`.
///
/// The engine uses an internal iteration cap, not the budget on [`SearchRequest`].
/// For valid endpoints, a repair that hits the cap or otherwise returns
/// `NoPath` triggers a fresh search. Only the retry's visits are reported.
/// A converged search with an unreachable goal caches `NoPath` and its visit
/// count until the next accepted edit or successful reinitialization.
pub struct LifelongPlanningAStar {
    state: SearchState,
    grid: Grid,
    request: SearchRequest,
    storage: SearchStorage,
    visited_nodes: usize,
}

/// Labels and lazy queue. Both forms order entries by
/// `(min(g, rhs) + Manhattan distance to the goal, min(g, rhs))`.
///
/// Widening is permanent for the replanner, even when a later initialization
/// resets the labels and heap for a smaller grid.
enum SearchStorage {
    Compact {
        /// `[g, rhs]` per cell (`INF_U32` means unreachable).
        costs: Vec<[u32; 2]>,
        heap: BinaryHeap<CompactEntry>,
    },
    Wide {
        /// `[g, rhs]` per cell (`f64::INFINITY` means unreachable).
        costs: Vec<[f64; 2]>,
        heap: BinaryHeap<WideEntry>,
    },
}

/// Queue entry with the key computed when it was pushed. Label changes push a
/// new entry and leave the old one stale. Comparisons ignore the cell, so heap
/// layout breaks ties.
#[derive(Clone, Copy)]
struct CompactEntry {
    /// `(f << 32) | min(g, rhs)`
    key: u64,
    index: u32,
    /// `(y << 16) | x`, so expansion needs no division by the grid width.
    xy: u32,
}

impl PartialEq for CompactEntry {
    #[inline(always)]
    fn eq(&self, other: &Self) -> bool {
        self.key == other.key
    }
}
impl Eq for CompactEntry {}
impl Ord for CompactEntry {
    #[inline(always)]
    fn cmp(&self, other: &Self) -> Ordering {
        other.key.cmp(&self.key)
    }
}
impl PartialOrd for CompactEntry {
    #[inline(always)]
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Clone, Copy)]
struct WideEntry {
    key: u128,
    index: usize,
}

impl PartialEq for WideEntry {
    #[inline(always)]
    fn eq(&self, other: &Self) -> bool {
        self.key == other.key
    }
}
impl Eq for WideEntry {}
impl Ord for WideEntry {
    #[inline(always)]
    fn cmp(&self, other: &Self) -> Ordering {
        other.key.cmp(&self.key)
    }
}
impl PartialOrd for WideEntry {
    #[inline(always)]
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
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
    /// The search stopped before convergence, so reconstruction is skipped.
    HitIterationCap,
}

impl Default for LifelongPlanningAStar {
    fn default() -> Self {
        Self::new()
    }
}

/// Queues a cell, or returns `false` without queuing it if the estimate exceeds
/// `u32::MAX`. The caller must then widen the storage.
#[inline(always)]
fn compact_push(
    heap: &mut BinaryHeap<CompactEntry>,
    index: usize,
    x: usize,
    y: usize,
    goal_x: usize,
    goal_y: usize,
    min_cost: u32,
) -> bool {
    let h = x.abs_diff(goal_x) + y.abs_diff(goal_y);
    let f = u64::from(min_cost) + h as u64;
    if f > u64::from(u32::MAX) {
        return false;
    }
    let key = (f << 32) | u64::from(min_cost);
    heap.push(CompactEntry {
        key,
        index: index as u32,
        xy: ((y as u32) << 16) | (x as u32),
    });
    true
}

#[inline(always)]
fn wide_push(heap: &mut BinaryHeap<WideEntry>, index: usize, p: Point, goal: Point, min_cost: f64) {
    let h = (p.x.abs_diff(goal.x) + p.y.abs_diff(goal.y)) as f64;
    heap.push(WideEntry {
        key: wide_key([min_cost + h, min_cost]),
        index,
    });
}

#[inline(always)]
fn wide_key([f, g]: [f64; 2]) -> u128 {
    // Nonnegative costs have no NaNs or -0, so the bit patterns preserve order.
    (u128::from(f.to_bits()) << 64) | u128::from(g.to_bits())
}

/// Visits open neighbors in the order of `Grid::for_each_neighbor4`, so compact
/// and wide searches break ties alike.
#[inline(always)]
fn for_each_open_neighbor4_raw(
    cells: &[Cell],
    width: usize,
    height: usize,
    x: usize,
    y: usize,
    idx: usize,
    mut visit: impl FnMut(usize, usize, usize),
) {
    if x > 0 {
        let ni = idx - 1;
        if cells[ni] == Cell::Open {
            visit(x - 1, y, ni);
        }
    }
    if x + 1 < width {
        let ni = idx + 1;
        if cells[ni] == Cell::Open {
            visit(x + 1, y, ni);
        }
    }
    if y > 0 {
        let ni = idx - width;
        if cells[ni] == Cell::Open {
            visit(x, y - 1, ni);
        }
    }
    if y + 1 < height {
        let ni = idx + width;
        if cells[ni] == Cell::Open {
            visit(x, y + 1, ni);
        }
    }
}

impl LifelongPlanningAStar {
    /// Starts without a request. Until [`GridReplanner::initialize`] succeeds,
    /// `replan` returns `NoPath` with zero visits.
    #[must_use]
    pub fn new() -> Self {
        Self {
            state: SearchState::Uninitialized,
            grid: Grid::new(1, 1).expect("grid dimensions are valid"),
            request: SearchRequest::new(Point::new(0, 0), Point::new(0, 0)),
            storage: SearchStorage::Compact {
                costs: Vec::new(),
                heap: BinaryHeap::new(),
            },
            visited_nodes: 0,
        }
    }

    /// Converts labels and queued keys, including stale entries, without
    /// restarting the search. All finite compact values fit exactly in `f64`;
    /// equal keys have no cell-based tie-breaker in either heap.
    #[cold]
    fn promote_to_wide(&mut self) {
        let SearchStorage::Compact { costs, heap } = &mut self.storage else {
            return;
        };
        let wide_costs = costs
            .iter()
            .map(|&[g, rhs]| {
                [
                    if g == INF_U32 {
                        f64::INFINITY
                    } else {
                        f64::from(g)
                    },
                    if rhs == INF_U32 {
                        f64::INFINITY
                    } else {
                        f64::from(rhs)
                    },
                ]
            })
            .collect();
        let wide_entries: Vec<WideEntry> = heap
            .drain()
            .map(|e| WideEntry {
                key: wide_key([f64::from((e.key >> 32) as u32), f64::from(e.key as u32)]),
                index: e.index as usize,
            })
            .collect();
        self.storage = SearchStorage::Wide {
            costs: wide_costs,
            heap: BinaryHeap::from(wide_entries),
        };
    }

    fn update_neighborhood(&mut self, point: Point) {
        if self.state == SearchState::Uninitialized {
            return;
        }
        // Any accepted edit invalidates a cached disconnection, even a write
        // of the same cell state or cost. A rejected edit never reaches here.
        self.state = SearchState::Active;
        if !self.update_neighborhood_compact(point) {
            // The compact refresh may have stopped partway. Repeat all of it:
            // each lookahead is recomputed from `g`, which it never changes.
            self.promote_to_wide();
            self.update_neighborhood_wide(point);
        }
    }

    /// Returns `false` if the storage is already wide, a lookahead reaches
    /// `INF_U32` or an estimate exceeds `u32::MAX`.
    fn update_neighborhood_compact(&mut self, point: Point) -> bool {
        let SearchStorage::Compact { costs, heap } = &mut self.storage else {
            return false;
        };
        let width = self.grid.width();
        let height = self.grid.height();
        let cells = self.grid.cells();
        let tcosts = self.grid.traversal_costs();
        let start = self.request.start;
        let goal = self.request.goal;
        let Some(center_idx) = self.grid.index_of(point) else {
            return true;
        };

        let mut to_refresh = [(0usize, 0usize, 0usize); 5];
        let mut count = 1usize;
        to_refresh[0] = (point.x, point.y, center_idx);
        for_each_open_neighbor4_raw(
            cells,
            width,
            height,
            point.x,
            point.y,
            center_idx,
            |nx, ny, ni| {
                to_refresh[count] = (nx, ny, ni);
                count += 1;
            },
        );

        for &(px, py, idx) in &to_refresh[..count] {
            let rhs = if cells[idx] != Cell::Open {
                INF_U32
            } else if px == start.x && py == start.y {
                0
            } else {
                let step = tcosts[idx];
                let mut best_pred = INF_U32;
                for_each_open_neighbor4_raw(cells, width, height, px, py, idx, |_, _, pred_idx| {
                    let pg = costs[pred_idx][0];
                    if pg < best_pred {
                        best_pred = pg;
                    }
                });
                if best_pred == INF_U32 {
                    INF_U32
                } else {
                    let cand = u64::from(best_pred).saturating_add(step as u64);
                    if cand >= u64::from(INF_U32) {
                        return false;
                    }
                    cand as u32
                }
            };
            let g = costs[idx][0];
            if g != rhs && !compact_push(heap, idx, px, py, goal.x, goal.y, g.min(rhs)) {
                return false;
            }
            costs[idx][1] = rhs;
        }
        true
    }

    fn update_neighborhood_wide(&mut self, point: Point) {
        let SearchStorage::Wide { costs, heap } = &mut self.storage else {
            unreachable!();
        };
        let start = self.request.start;
        let goal = self.request.goal;
        let mut refresh = |p: Point, idx: usize| {
            let rhs = match self.grid.traversal_cost_at_index(idx) {
                None => f64::INFINITY,
                Some(_) if p == start => 0.0,
                Some(cost) => {
                    let mut best = f64::INFINITY;
                    self.grid.for_each_neighbor4(p, |_, pred_idx| {
                        best = best.min(costs[pred_idx][0] + cost as f64);
                    });
                    best
                }
            };
            costs[idx][1] = rhs;
            let g = costs[idx][0];
            if g != rhs {
                wide_push(heap, idx, p, goal, g.min(rhs));
            }
        };

        refresh(
            point,
            self.grid.index_of(point).expect("valid updated cell"),
        );
        self.grid.for_each_neighbor4(point, refresh);
    }

    fn search_converged(&self, goal_idx: usize) -> bool {
        // The goal's heuristic is zero, so both halves of its key equal `g`.
        // While `g` is infinite, any queued entry could still reach the goal.
        match &self.storage {
            SearchStorage::Compact { costs, heap } => {
                let [g, rhs] = costs[goal_idx];
                if rhs != g {
                    return false;
                }
                let Some(top) = heap.peek() else {
                    return true;
                };
                if g == INF_U32 {
                    return false;
                }
                let goal_key = (u64::from(g) << 32) | u64::from(g);
                top.key >= goal_key
            }
            SearchStorage::Wide { costs, heap } => {
                let [g, rhs] = costs[goal_idx];
                if rhs != g {
                    return false;
                }
                let Some(top) = heap.peek() else {
                    return true;
                };
                top.key >= wide_key([g, g])
            }
        }
    }

    fn compute_shortest_path(&mut self) -> ComputeOutcome {
        let Some(goal_idx) = self.grid.index_of(self.request.goal) else {
            return ComputeOutcome::Converged;
        };

        let max_iterations = self.grid.cell_count().saturating_mul(64).max(4_096);
        let mut iterations = 0usize;

        if matches!(self.storage, SearchStorage::Compact { .. }) {
            match self.compute_shortest_path_compact(goal_idx, max_iterations, &mut iterations) {
                Some(outcome) => return outcome,
                None => self.promote_to_wide(),
            }
        }
        self.compute_shortest_path_wide(goal_idx, max_iterations, &mut iterations)
    }

    /// Returns `None` if a needed label reaches `INF_U32` or an estimate exceeds
    /// `u32::MAX`. The interrupted cell is back in the queue and uncounted, so
    /// the wide search can expand it again after promotion.
    fn compute_shortest_path_compact(
        &mut self,
        goal_idx: usize,
        max_iterations: usize,
        iterations: &mut usize,
    ) -> Option<ComputeOutcome> {
        let SearchStorage::Compact { costs, heap } = &mut self.storage else {
            return None;
        };
        let width = self.grid.width();
        let height = self.grid.height();
        let cells = self.grid.cells();
        let tcosts = self.grid.traversal_costs();
        let start_idx = self
            .grid
            .index_of(self.request.start)
            .expect("validated start");
        let goal_x = self.request.goal.x;
        let goal_y = self.request.goal.y;

        loop {
            let [goal_g, goal_rhs] = costs[goal_idx];
            let Some(&top) = heap.peek() else {
                return Some(ComputeOutcome::Converged);
            };
            if goal_rhs == goal_g && goal_g != INF_U32 {
                let goal_key = (u64::from(goal_g) << 32) | u64::from(goal_g);
                if top.key >= goal_key {
                    return Some(ComputeOutcome::Converged);
                }
            }

            let Some(entry) = heap.pop() else {
                return Some(ComputeOutcome::Converged);
            };
            let u_idx = entry.index as usize;
            let [g, rhs] = costs[u_idx];
            // Skip a stale entry. The goal is fixed until the queue is cleared,
            // so a cell's key changes only with min(g, rhs).
            if g == rhs || (entry.key as u32) != g.min(rhs) {
                continue;
            }

            *iterations += 1;
            if *iterations > max_iterations {
                return Some(ComputeOutcome::HitIterationCap);
            }

            self.visited_nodes += 1;
            let ux = (entry.xy & 0xFFFF) as usize;
            let uy = (entry.xy >> 16) as usize;

            if g > rhs {
                // Only this cell got cheaper, so only its edge can lower a
                // successor's lookahead. The start's zero is already minimal.
                costs[u_idx][0] = rhs;
                let mut overflowed = false;
                for_each_open_neighbor4_raw(
                    cells,
                    width,
                    height,
                    ux,
                    uy,
                    u_idx,
                    |sx, sy, s_idx| {
                        if overflowed {
                            return;
                        }
                        let succ = &mut costs[s_idx];
                        if rhs < succ[1] {
                            let cand = u64::from(rhs).saturating_add(tcosts[s_idx] as u64);
                            if cand < u64::from(succ[1]) {
                                let cand_u32 = cand as u32;
                                let sg = succ[0];
                                if sg != cand_u32
                                    && !compact_push(
                                        heap,
                                        s_idx,
                                        sx,
                                        sy,
                                        goal_x,
                                        goal_y,
                                        sg.min(cand_u32),
                                    )
                                {
                                    overflowed = true;
                                    return;
                                }
                                succ[1] = cand_u32;
                            } else if succ[1] == INF_U32 && cand >= u64::from(INF_U32) {
                                overflowed = true;
                            }
                        }
                    },
                );
                if overflowed {
                    // Successors already updated stay updated. Expanding this
                    // cell again repeats those updates with the same result.
                    costs[u_idx][0] = g;
                    let _ = compact_push(heap, u_idx, ux, uy, goal_x, goal_y, rhs);
                    self.visited_nodes -= 1;
                    *iterations -= 1;
                    return None;
                }
            } else {
                // The cell got more expensive. Drop its label, then rescan the
                // predecessors only of successors whose lookahead could have
                // come through `old_g`.
                let old_g = g;
                costs[u_idx][0] = INF_U32;
                if rhs != INF_U32 && !compact_push(heap, u_idx, ux, uy, goal_x, goal_y, rhs) {
                    costs[u_idx][0] = old_g;
                    let _ = compact_push(heap, u_idx, ux, uy, goal_x, goal_y, old_g);
                    self.visited_nodes -= 1;
                    *iterations -= 1;
                    return None;
                }
                let mut overflowed = false;
                for_each_open_neighbor4_raw(
                    cells,
                    width,
                    height,
                    ux,
                    uy,
                    u_idx,
                    |sx, sy, s_idx| {
                        if overflowed || s_idx == start_idx {
                            return;
                        }
                        let current_rhs = costs[s_idx][1];
                        if current_rhs != INF_U32 {
                            let step = tcosts[s_idx] as u64;
                            if u64::from(current_rhs) >= u64::from(old_g).saturating_add(step) {
                                let mut best_pred = INF_U32;
                                for_each_open_neighbor4_raw(
                                    cells,
                                    width,
                                    height,
                                    sx,
                                    sy,
                                    s_idx,
                                    |_, _, pred_idx| {
                                        let pg = costs[pred_idx][0];
                                        if pg < best_pred {
                                            best_pred = pg;
                                        }
                                    },
                                );
                                let best = if best_pred == INF_U32 {
                                    INF_U32
                                } else {
                                    let cand = u64::from(best_pred).saturating_add(step);
                                    if cand >= u64::from(INF_U32) {
                                        overflowed = true;
                                        return;
                                    }
                                    cand as u32
                                };
                                if best != current_rhs {
                                    let sg = costs[s_idx][0];
                                    if sg != best
                                        && !compact_push(
                                            heap,
                                            s_idx,
                                            sx,
                                            sy,
                                            goal_x,
                                            goal_y,
                                            sg.min(best),
                                        )
                                    {
                                        overflowed = true;
                                        return;
                                    }
                                    costs[s_idx][1] = best;
                                }
                            }
                        }
                    },
                );
                if overflowed {
                    costs[u_idx][0] = old_g;
                    let _ = compact_push(heap, u_idx, ux, uy, goal_x, goal_y, old_g);
                    self.visited_nodes -= 1;
                    *iterations -= 1;
                    return None;
                }
            }
        }
    }

    /// Same loop as the compact search, on `f64` labels. It continues the
    /// iteration and visit counts of a compact search that had to widen.
    fn compute_shortest_path_wide(
        &mut self,
        goal_idx: usize,
        max_iterations: usize,
        iterations: &mut usize,
    ) -> ComputeOutcome {
        let SearchStorage::Wide { costs, heap } = &mut self.storage else {
            unreachable!();
        };
        let start = self.request.start;
        let goal = self.request.goal;
        let tcosts = self.grid.traversal_costs();

        loop {
            let [goal_g, goal_rhs] = costs[goal_idx];
            let Some(&top) = heap.peek() else {
                break;
            };
            if goal_rhs == goal_g && top.key >= wide_key([goal_g, goal_g]) {
                break;
            }

            let Some(entry) = heap.pop() else {
                break;
            };
            let u_idx = entry.index;
            let [g, rhs] = costs[u_idx];
            let queued_min = f64::from_bits(entry.key as u64);
            if g == rhs || queued_min != g.min(rhs) {
                continue;
            }

            *iterations += 1;
            if *iterations > max_iterations {
                return ComputeOutcome::HitIterationCap;
            }

            self.visited_nodes += 1;
            let u = self.grid.point_from_index(u_idx);

            if g > rhs {
                costs[u_idx][0] = rhs;
                self.grid.for_each_neighbor4(u, |s, idx| {
                    let succ = &mut costs[idx];
                    if rhs < succ[1] {
                        let candidate = rhs + tcosts[idx] as f64;
                        if candidate < succ[1] {
                            succ[1] = candidate;
                            let sg = succ[0];
                            if sg != candidate {
                                wide_push(heap, idx, s, goal, sg.min(candidate));
                            }
                        }
                    }
                });
            } else {
                let old_g = g;
                costs[u_idx][0] = f64::INFINITY;
                if rhs != f64::INFINITY {
                    wide_push(heap, u_idx, u, goal, rhs);
                }
                self.grid.for_each_neighbor4(u, |s, s_idx| {
                    if s != start {
                        let current_rhs = costs[s_idx][1];
                        if current_rhs.is_finite() {
                            let cost = tcosts[s_idx] as f64;
                            if current_rhs >= old_g + cost {
                                let mut best = f64::INFINITY;
                                self.grid.for_each_neighbor4(s, |_, pred_idx| {
                                    best = best.min(costs[pred_idx][0] + cost);
                                });
                                if best != current_rhs {
                                    costs[s_idx][1] = best;
                                    let sg = costs[s_idx][0];
                                    if sg != best {
                                        wide_push(heap, s_idx, s, goal, sg.min(best));
                                    }
                                }
                            }
                        }
                    }
                });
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

        let goal_unreachable = match &self.storage {
            SearchStorage::Compact { costs, .. } => costs[goal_idx][0] == INF_U32,
            SearchStorage::Wide { costs, .. } => costs[goal_idx][0] == f64::INFINITY,
        };
        if goal_unreachable {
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

        // Wide labels above 2^53 can tie, so the walk to the cheapest
        // predecessor can loop. Moving the checkpoint at power-of-two lengths
        // (Brent) catches a cycle without a visited set.
        match &self.storage {
            SearchStorage::Compact { costs, .. } => {
                let width = self.grid.width();
                let height = self.grid.height();
                let cells = self.grid.cells();
                let tcosts = self.grid.traversal_costs();
                while current != self.request.start {
                    let mut best_neighbor = None;
                    let mut min_pred_g = INF_U32;
                    if cells[current_idx] != Cell::Open {
                        return None;
                    }
                    let step_cost_raw = tcosts[current_idx];

                    for_each_open_neighbor4_raw(
                        cells,
                        width,
                        height,
                        current.x,
                        current.y,
                        current_idx,
                        |nx, ny, neighbor_idx| {
                            let pg = costs[neighbor_idx][0];
                            if pg < min_pred_g {
                                min_pred_g = pg;
                                best_neighbor = Some((Point::new(nx, ny), neighbor_idx));
                            }
                        },
                    );

                    (current, current_idx) = best_neighbor?;
                    if current_idx == checkpoint {
                        return None;
                    }
                    total_cost = total_cost.saturating_add(step_cost_raw);
                    steps.push(current);
                    if steps.len().is_power_of_two() {
                        checkpoint = current_idx;
                    }
                }
            }
            SearchStorage::Wide { costs, .. } => {
                while current != self.request.start {
                    let mut best_neighbor = None;
                    let mut min_candidate_cost = f64::INFINITY;
                    let step_cost_raw = self.grid.traversal_cost_at_index(current_idx)?;
                    let step_cost = step_cost_raw as f64;

                    self.grid
                        .for_each_neighbor4(current, |neighbor, neighbor_idx| {
                            let candidate_cost = costs[neighbor_idx][0] + step_cost;
                            if candidate_cost < min_candidate_cost {
                                min_candidate_cost = candidate_cost;
                                best_neighbor = Some((neighbor, neighbor_idx));
                            }
                        });

                    (current, current_idx) = best_neighbor?;
                    if current_idx == checkpoint {
                        return None;
                    }
                    total_cost = total_cost.saturating_add(step_cost_raw);
                    steps.push(current);
                    if steps.len().is_power_of_two() {
                        checkpoint = current_idx;
                    }
                }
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
        self.visited_nodes = 0;

        let start_idx = self
            .grid
            .index_of(request.start)
            .expect("validated start has a grid index");
        let n = self.grid.cell_count();
        // Compact entries hold a `u32` index and two `u16` coordinates.
        let can_compact = n < INF_U32 as usize
            && self.grid.width() <= u16::MAX as usize
            && self.grid.height() <= u16::MAX as usize;

        if !can_compact && matches!(self.storage, SearchStorage::Compact { .. }) {
            self.storage = SearchStorage::Wide {
                costs: Vec::new(),
                heap: BinaryHeap::new(),
            };
        }

        match &mut self.storage {
            SearchStorage::Compact { costs, heap } => {
                heap.clear();
                if costs.len() == n {
                    costs.fill([INF_U32, INF_U32]);
                } else {
                    *costs = vec![[INF_U32, INF_U32]; n];
                }
                costs[start_idx][1] = 0;
                if request.start == request.goal {
                    costs[start_idx][0] = 0;
                    return crate::search::found(
                        Path::from_steps(vec![request.start])
                            .expect("path contains at least one point"),
                        1,
                    );
                }
                if !compact_push(
                    heap,
                    start_idx,
                    request.start.x,
                    request.start.y,
                    request.goal.x,
                    request.goal.y,
                    0,
                ) {
                    self.promote_to_wide();
                    if let SearchStorage::Wide { heap, .. } = &mut self.storage {
                        wide_push(heap, start_idx, request.start, request.goal, 0.0);
                    }
                }
            }
            SearchStorage::Wide { costs, heap } => {
                heap.clear();
                if costs.len() == n {
                    costs.fill([f64::INFINITY, f64::INFINITY]);
                } else {
                    *costs = vec![[f64::INFINITY, f64::INFINITY]; n];
                }
                costs[start_idx][1] = 0.0;
                if request.start == request.goal {
                    costs[start_idx][0] = 0.0;
                    return crate::search::found(
                        Path::from_steps(vec![request.start])
                            .expect("path contains at least one point"),
                        1,
                    );
                }
                wide_push(heap, start_idx, request.start, request.goal, 0.0);
            }
        }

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
        // Large heaps discard stale entries in bulk using the same consistency
        // and key checks as a pop. Smaller heaps defer removal until the pop.
        let compact_threshold = (self.grid.cell_count() >> 3).max(512);
        match &mut self.storage {
            SearchStorage::Compact { costs, heap } if heap.len() > compact_threshold => {
                heap.retain(|e| {
                    let [g, rhs] = costs[e.index as usize];
                    g != rhs && (e.key as u32) == g.min(rhs)
                });
            }
            SearchStorage::Wide { costs, heap } if heap.len() > compact_threshold => {
                heap.retain(|e| {
                    let [g, rhs] = costs[e.index];
                    g != rhs && f64::from_bits(e.key as u64) == g.min(rhs)
                });
            }
            _ => {}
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
    fn detours_around_a_cell_with_the_maximum_cost() {
        let mut grid = Grid::new(4, 2).expect("grid dimensions are valid");
        let toll = Point::new(2, 0);
        let request = SearchRequest::new(Point::new(0, 0), Point::new(3, 0));

        let mut edited = LifelongPlanningAStar::new();
        let initial = edited.initialize(&grid, request);
        assert_eq!(initial.expect("valid search request").cost(), Some(3));
        edited.update_cost(toll, usize::MAX).expect("valid edit");
        let repaired = edited.replan().expect("valid search request");
        assert_eq!(repaired.cost(), Some(5));

        grid.set_traversal_cost(toll, usize::MAX)
            .expect("valid grid edit");
        let cold = LifelongPlanningAStar::new().initialize(&grid, request);
        assert_eq!(cold.expect("valid search request").cost(), Some(5));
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
