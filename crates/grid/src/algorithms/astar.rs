//! Static-grid [`Pathfinder`]: weighted 4-connected A*.
//!
//! Each search is independent and uses the standard invalid/found/no-path contract.
//! Cost sums per-cell [`traversal_cost`](crate::Grid::traversal_cost) with a Manhattan
//! heuristic. Prefer this curated default for one static weighted query; use
//! [`crate::PreparedGridSearch`] for repeated static queries or [`super::dijkstra::Dijkstra`]
//! as the no-heuristic weighted baseline.
//!
//! # Examples
//!
//! ```
//! use condor_grid::{AStar, Cell, Grid, Pathfinder, Point, SearchRequest};
//!
//! let mut grid = Grid::new(3, 3).expect("grid dimensions are valid");
//! grid.set_cell(Point::new(1, 1), Cell::Blocked)
//!     .expect("point is in bounds");
//! let request = SearchRequest::new(Point::new(0, 0), Point::new(2, 2));
//! let result = AStar.search(&grid, request).expect("request is valid");
//! assert!(result.is_found());
//! ```
use std::{
    cmp::{Ordering, Reverse},
    collections::{BTreeMap, BinaryHeap},
};

use super::bfs::{Parent, append_ancestors};
use super::jps_cardinal::manhattan_distance;
use crate::{
    grid::{Cell, Grid},
    path::Path,
    point::Point,
    search::{BudgetWatch, Pathfinder, SearchRequest, SearchResult},
};

/// Weighted static-grid [`Pathfinder`]: A* with Manhattan heuristic.
///
/// Cost model: sums per-cell `traversal_cost` on 4-connected edges. Prefer as the
/// default online weighted baseline; use BFS family for pure hop count, JPS/JPS+ for
/// open-room cardinal pruning, Dijkstra when no heuristic is wanted.
#[derive(Debug, Default, Clone, Copy)]
pub struct AStar;

/// Open-set and relaxation counters from an instrumented [`AStar::inspect`] run.
///
/// Bakeoff/inspect only; raw event tallies, not normalized rates. Not part of
/// public [`crate::SearchStats`]. The overall, before-discovery, after-discovery
/// and first-touch slack sums each saturate independently at [`usize::MAX`].
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct AStarDiagnostics {
    pub frontier_pushes: usize,
    pub frontier_pops: usize,
    pub stale_pops_skipped: usize,
    pub stale_pops_before_goal_discovery: usize,
    pub stale_pops_after_goal_discovery: usize,
    pub stale_pops_after_goal_discovery_below_goal_cost: usize,
    pub stale_pops_after_goal_discovery_at_goal_cost: usize,
    pub stale_pops_after_goal_discovery_above_goal_cost: usize,
    pub peak_frontier_len: usize,
    pub relaxation_attempts: usize,
    pub relaxation_attempts_after_goal_discovery: usize,
    pub relaxations_accepted: usize,
    pub relaxations_accepted_after_goal_discovery: usize,
    pub relaxations_accepted_after_goal_discovery_first_touch: usize,
    pub relaxations_accepted_after_goal_discovery_improved: usize,
    pub relaxations_accepted_after_goal_discovery_first_touch_slack_zero: usize,
    pub relaxations_accepted_after_goal_discovery_first_touch_slack_1_to_4: usize,
    pub relaxations_accepted_after_goal_discovery_first_touch_slack_5_to_16: usize,
    pub relaxations_accepted_after_goal_discovery_first_touch_slack_17_plus: usize,
    pub relaxations_accepted_after_goal_discovery_first_touch_slack_sum: usize,
    pub relaxations_accepted_after_goal_discovery_first_touch_max_slack: usize,
    pub distinct_estimated_total_costs_popped: usize,
    pub max_equal_f_pop_run: usize,
    pub goal_cost_plateau_pops: usize,
    pub goal_first_discovery_visited_nodes: Option<usize>,
    pub goal_first_discovery_path_cost: Option<usize>,
    pub goal_first_discovery_frontier_len: Option<usize>,
    pub goal_first_discovery_frontier_below_goal_cost: Option<usize>,
    pub goal_first_discovery_frontier_at_goal_cost: Option<usize>,
    pub goal_first_discovery_frontier_above_goal_cost: Option<usize>,
    pub visited_nodes_before_goal_discovery: usize,
    pub visited_nodes_after_goal_discovery: usize,
    pub visited_nodes_after_goal_discovery_below_goal_cost: usize,
    pub visited_nodes_after_goal_discovery_at_goal_cost: usize,
    pub visited_nodes_after_goal_discovery_above_goal_cost: usize,
    pub heuristic_slack_zero_pops: usize,
    pub heuristic_slack_1_to_4_pops: usize,
    pub heuristic_slack_5_to_16_pops: usize,
    pub heuristic_slack_17_plus_pops: usize,
    pub heuristic_slack_sum: usize,
    pub heuristic_slack_sum_before_goal_discovery: usize,
    pub heuristic_slack_sum_after_goal_discovery: usize,
    pub max_heuristic_slack: usize,
}

/// A* search result paired with [`AStarDiagnostics`] from one instrumented run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AStarInspection {
    /// Standard found/no-path or invalid/budget result.
    pub result: SearchResult,
    /// Open-set and relaxation tallies for this inspect run.
    pub diagnostics: AStarDiagnostics,
}

impl AStar {
    /// Measures frontier activity and the gap between the heuristic and actual remaining cost.
    ///
    /// Inspection builds a reverse cost map and counts even the edges normal search
    /// can rule out early. Use [`Pathfinder::search`] for timing. Invalid endpoints
    /// produce the same error in [`AStarInspection::result`] with empty counters.
    #[must_use]
    pub fn inspect(&self, grid: &Grid, request: SearchRequest) -> AStarInspection {
        if let Err(error) = crate::search::validate_request(grid, request) {
            return AStarInspection {
                result: Err(error),
                diagnostics: AStarDiagnostics::default(),
            };
        }
        let execution = search_impl::<true>(grid, request);
        AStarInspection {
            result: execution.result,
            diagnostics: execution.diagnostics,
        }
    }
}

impl Pathfinder for AStar {
    fn name(&self) -> &'static str {
        "astar"
    }

    fn search(&self, grid: &Grid, request: SearchRequest) -> SearchResult {
        crate::search::validate_request(grid, request)?;
        search_impl::<false>(grid, request).result
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct SearchExecution {
    result: SearchResult,
    diagnostics: AStarDiagnostics,
}

fn search_impl<const TRACK_DIAGNOSTICS: bool>(
    grid: &Grid,
    request: SearchRequest,
) -> SearchExecution {
    let mut diagnostics = AStarDiagnostics::default();

    let Some(start_index) = grid.index_of(request.start) else {
        return SearchExecution {
            result: crate::search::not_found(0),
            diagnostics,
        };
    };
    let Some(goal_index) = grid.index_of(request.goal) else {
        return SearchExecution {
            result: crate::search::not_found(0),
            diagnostics,
        };
    };

    if !grid.is_walkable(request.start) || !grid.is_walkable(request.goal) {
        return SearchExecution {
            result: crate::search::not_found(0),
            diagnostics,
        };
    }

    if !grid.is_reachable(request.start, request.goal) {
        return SearchExecution {
            result: crate::search::not_found(0),
            diagnostics,
        };
    }

    if request.start == request.goal {
        return SearchExecution {
            result: crate::search::found(
                Path::from_steps(vec![request.start]).expect("path contains at least one point"),
                1,
            ),
            diagnostics,
        };
    }

    let initial_heuristic = manhattan_distance(request.start, request.goal);
    let cell_count = grid.cell_count();
    let cell_bits = usize::BITS - (cell_count - 1).leading_zeros();
    let max_compact_estimate = u64::MAX
        .checked_shr(2 * cell_bits)
        .unwrap_or(0)
        .min((usize::MAX - 1) as u64) as usize;
    // A path enters each cell at most once, so `max_g` bounds every cost. If it
    // fits the 29 cost bits of a packed state, and the estimate fits its heap
    // key, `search_fast` needs no overflow checks. Inspection and all other
    // grids use the full-width tables below.
    if !TRACK_DIAGNOSTICS
        && cell_count <= u32::MAX as usize
        && let Some(max_g) = (cell_count as u64).checked_mul(grid.max_assigned_cost() as u64)
        && max_g < ((1u64 << 29) - 2)
        && (max_g + (grid.width() + grid.height()) as u64) < (max_compact_estimate as u64)
    {
        let result = if grid.is_unit_cost() {
            search_fast::<true>(
                grid,
                request,
                start_index,
                goal_index,
                initial_heuristic,
                cell_bits,
            )
        } else {
            search_fast::<false>(
                grid,
                request,
                start_index,
                goal_index,
                initial_heuristic,
                cell_bits,
            )
        };
        return SearchExecution {
            result,
            diagnostics,
        };
    }

    let mut frontier = AStarFrontier::new(start_index, initial_heuristic, cell_count);
    let mut best_costs = vec![0; grid.cell_count()];
    let mut parents = vec![Parent::Unseen; grid.cell_count()];
    parents[start_index] = Parent::Root;
    let mut visited_nodes = 0;
    let mut last_popped_estimated_total_cost = None;
    let mut current_equal_f_pop_run = 0usize;
    let mut popped_by_estimated_total_cost = TRACK_DIAGNOSTICS.then(BTreeMap::new);
    let goal_distance_map =
        TRACK_DIAGNOSTICS.then(|| reverse_cost_map_from_goal(grid, request.goal));
    let watch = BudgetWatch::start(request.budget);

    if TRACK_DIAGNOSTICS {
        diagnostics.frontier_pushes = 1;
        diagnostics.peak_frontier_len = 1;
    }

    while let Some(entry) = frontier.pop() {
        if TRACK_DIAGNOSTICS {
            diagnostics.frontier_pops += 1;
        }

        if best_costs[entry.index] != entry.cost_so_far {
            if TRACK_DIAGNOSTICS {
                diagnostics.stale_pops_skipped += 1;
                if let Some(goal_cost) = diagnostics.goal_first_discovery_path_cost {
                    diagnostics.stale_pops_after_goal_discovery += 1;
                    increment_goal_cost_band(
                        entry.estimated_total_cost,
                        goal_cost,
                        &mut diagnostics.stale_pops_after_goal_discovery_below_goal_cost,
                        &mut diagnostics.stale_pops_after_goal_discovery_at_goal_cost,
                        &mut diagnostics.stale_pops_after_goal_discovery_above_goal_cost,
                    );
                } else {
                    diagnostics.stale_pops_before_goal_discovery += 1;
                }
            }
            continue;
        }

        let before_goal_discovery =
            TRACK_DIAGNOSTICS && diagnostics.goal_first_discovery_visited_nodes.is_none();

        if TRACK_DIAGNOSTICS {
            if last_popped_estimated_total_cost == Some(entry.estimated_total_cost) {
                current_equal_f_pop_run += 1;
            } else {
                last_popped_estimated_total_cost = Some(entry.estimated_total_cost);
                current_equal_f_pop_run = 1;
                diagnostics.distinct_estimated_total_costs_popped += 1;
            }

            diagnostics.max_equal_f_pop_run =
                diagnostics.max_equal_f_pop_run.max(current_equal_f_pop_run);

            if let Some(histogram) = &mut popped_by_estimated_total_cost {
                *histogram.entry(entry.estimated_total_cost).or_default() += 1;
            }
        }

        let current = grid.point_from_index(entry.index);
        if let Some(goal_distances) = &goal_distance_map
            && let Some(true_remaining_cost) = goal_distances[entry.index]
        {
            let heuristic_slack = true_remaining_cost.saturating_sub(entry.heuristic_cost);
            diagnostics.heuristic_slack_sum = diagnostics
                .heuristic_slack_sum
                .saturating_add(heuristic_slack);
            let phase_sum = if before_goal_discovery {
                &mut diagnostics.heuristic_slack_sum_before_goal_discovery
            } else {
                &mut diagnostics.heuristic_slack_sum_after_goal_discovery
            };
            *phase_sum = phase_sum.saturating_add(heuristic_slack);
            diagnostics.max_heuristic_slack = diagnostics.max_heuristic_slack.max(heuristic_slack);

            match heuristic_slack {
                0 => diagnostics.heuristic_slack_zero_pops += 1,
                1..=4 => diagnostics.heuristic_slack_1_to_4_pops += 1,
                5..=16 => diagnostics.heuristic_slack_5_to_16_pops += 1,
                _ => diagnostics.heuristic_slack_17_plus_pops += 1,
            }
        }

        visited_nodes += 1;
        if TRACK_DIAGNOSTICS {
            if before_goal_discovery {
                diagnostics.visited_nodes_before_goal_discovery += 1;
            } else {
                diagnostics.visited_nodes_after_goal_discovery += 1;
                let goal_cost = diagnostics
                    .goal_first_discovery_path_cost
                    .expect("post-goal counters require a discovered goal cost");
                increment_goal_cost_band(
                    entry.estimated_total_cost,
                    goal_cost,
                    &mut diagnostics.visited_nodes_after_goal_discovery_below_goal_cost,
                    &mut diagnostics.visited_nodes_after_goal_discovery_at_goal_cost,
                    &mut diagnostics.visited_nodes_after_goal_discovery_above_goal_cost,
                );
            }
        }

        if entry.index == goal_index {
            break;
        }

        if watch.has_limits()
            && let Err(reason) = watch.check(visited_nodes)
        {
            return SearchExecution {
                result: Err(crate::search::budget_error(reason)),
                diagnostics,
            };
        }

        for (neighbor, backstep, closer) in
            ordered_neighbors4::<TRACK_DIAGNOSTICS>(current, request.goal)
        {
            let Some(neighbor_index) = grid.index_of(neighbor) else {
                continue;
            };
            // Entering a cell costs at least one. Inspections still count
            // every walkable edge, even when it cannot improve the path.
            let best = best_costs[neighbor_index];
            if !TRACK_DIAGNOSTICS && entry.cost_so_far >= best.wrapping_sub(1) {
                continue;
            }
            let Some(edge_cost) = grid.traversal_cost_at_index(neighbor_index) else {
                continue;
            };
            let after_goal_discovery =
                TRACK_DIAGNOSTICS && diagnostics.goal_first_discovery_path_cost.is_some();

            if TRACK_DIAGNOSTICS {
                diagnostics.relaxation_attempts += 1;
                if after_goal_discovery {
                    diagnostics.relaxation_attempts_after_goal_discovery += 1;
                }
            }

            let Some(next_cost) = entry.cost_so_far.checked_add(edge_cost) else {
                continue;
            };
            // Outside the start, zero means unseen. Its improvement limit wraps
            // to usize::MAX, allowing a first path with that exact cost.
            if neighbor_index == start_index || next_cost > best.wrapping_sub(1) {
                continue;
            }

            // Only non-goal cells expand. A cardinal step changes their
            // Manhattan distance by exactly one, regardless of its price.
            let heuristic_cost = if closer {
                entry.heuristic_cost - 1
            } else {
                entry.heuristic_cost + 1
            };

            best_costs[neighbor_index] = next_cost;
            parents[neighbor_index] = backstep;
            let first_goal_discovery = TRACK_DIAGNOSTICS
                && neighbor_index == goal_index
                && diagnostics.goal_first_discovery_visited_nodes.is_none();
            frontier.push_successor(entry, neighbor_index, next_cost, heuristic_cost);
            if first_goal_discovery {
                diagnostics.goal_first_discovery_visited_nodes = Some(visited_nodes);
                diagnostics.goal_first_discovery_path_cost = Some(next_cost);
                diagnostics.goal_first_discovery_frontier_len = Some(frontier.len());
                let (below, at, above) = frontier_goal_cost_band_counts(&frontier, next_cost);
                diagnostics.goal_first_discovery_frontier_below_goal_cost = Some(below);
                diagnostics.goal_first_discovery_frontier_at_goal_cost = Some(at);
                diagnostics.goal_first_discovery_frontier_above_goal_cost = Some(above);
            }

            if TRACK_DIAGNOSTICS {
                diagnostics.relaxations_accepted += 1;
                if after_goal_discovery {
                    diagnostics.relaxations_accepted_after_goal_discovery += 1;
                    if best == 0 {
                        diagnostics.relaxations_accepted_after_goal_discovery_first_touch += 1;
                        if let Some(goal_distances) = &goal_distance_map
                            && let Some(true_remaining_cost) = goal_distances[neighbor_index]
                        {
                            let slack = true_remaining_cost.saturating_sub(heuristic_cost);
                            let first_touch_sum = &mut diagnostics
                                .relaxations_accepted_after_goal_discovery_first_touch_slack_sum;
                            *first_touch_sum = first_touch_sum.saturating_add(slack);
                            diagnostics
                                .relaxations_accepted_after_goal_discovery_first_touch_max_slack =
                                diagnostics
                                    .relaxations_accepted_after_goal_discovery_first_touch_max_slack
                                    .max(slack);
                            match slack {
                                0 => {
                                    diagnostics
                                        .relaxations_accepted_after_goal_discovery_first_touch_slack_zero +=
                                        1
                                }
                                1..=4 => {
                                    diagnostics
                                        .relaxations_accepted_after_goal_discovery_first_touch_slack_1_to_4 +=
                                        1
                                }
                                5..=16 => {
                                    diagnostics
                                        .relaxations_accepted_after_goal_discovery_first_touch_slack_5_to_16 +=
                                        1
                                }
                                _ => {
                                    diagnostics
                                        .relaxations_accepted_after_goal_discovery_first_touch_slack_17_plus +=
                                        1
                                }
                            }
                        }
                    } else {
                        diagnostics.relaxations_accepted_after_goal_discovery_improved += 1;
                    }
                }
                diagnostics.frontier_pushes += 1;
                diagnostics.peak_frontier_len = diagnostics.peak_frontier_len.max(frontier.len());
            }
        }
    }

    let result = if parents[goal_index] != Parent::Unseen {
        let goal_cost = best_costs[goal_index];
        if let Some(histogram) = popped_by_estimated_total_cost {
            diagnostics.goal_cost_plateau_pops = histogram.get(&goal_cost).copied().unwrap_or(0);
        }

        let mut steps = Vec::with_capacity(initial_heuristic + 1);
        steps.push(request.goal);
        append_ancestors(grid.width(), &parents, goal_index, &mut steps);
        steps.reverse();
        crate::search::found(
            Path::from_steps_with_cost(steps, goal_cost).expect("path contains at least one point"),
            visited_nodes,
        )
    } else {
        crate::search::not_found(visited_nodes)
    };

    SearchExecution {
        result,
        diagnostics,
    }
}

/// Priority queue for A*, cardinal JPS and JPS+ searches that need full-width
/// costs or diagnostics. Their compact searches order plain `u64` keys instead.
///
/// `compact` takes estimates up to `max_compact_estimate`, `packed` larger ones
/// on grids whose indices fit `u32`, and `full` the rest, including saturated
/// estimates. All three follow `FrontierEntry` order. The preferred slot holds
/// the next pop when a successor outranks the queue, and counts toward its size.
pub(super) struct AStarFrontier {
    compact: BinaryHeap<Reverse<u64>>,
    packed: BinaryHeap<Reverse<u128>>,
    full: BinaryHeap<FrontierEntry>,
    cell_bits: u32,
    max_compact_estimate: usize,
    preferred: Option<FrontierEntry>,
}

impl AStarFrontier {
    pub(super) fn new(start: usize, heuristic: usize, cell_count: usize) -> Self {
        // Index and Manhattan distance are both below the cell count. Give
        // the estimate the remaining bits, reserving saturation for `full`.
        let cell_bits = usize::BITS - (cell_count - 1).leading_zeros();
        let max_compact_estimate = u64::MAX
            .checked_shr(2 * cell_bits)
            .unwrap_or(0)
            .min((usize::MAX - 1) as u64) as usize;
        Self {
            compact: BinaryHeap::new(),
            packed: BinaryHeap::new(),
            full: BinaryHeap::new(),
            cell_bits,
            max_compact_estimate,
            preferred: Some(FrontierEntry {
                estimated_total_cost: heuristic,
                heuristic_cost: heuristic,
                cost_so_far: 0,
                index: start,
            }),
        }
    }

    pub(super) fn len(&self) -> usize {
        self.compact.len()
            + self.packed.len()
            + self.full.len()
            + usize::from(self.preferred.is_some())
    }

    // Let each search consume the preferred entry without a call per expansion.
    #[inline]
    pub(super) fn pop(&mut self) -> Option<FrontierEntry> {
        // The heaps cover disjoint estimate ranges, so we never compare heads.
        self.preferred
            .take()
            .or_else(|| {
                self.compact
                    .pop()
                    .map(|rank| FrontierEntry::unpack_compact(rank, self.cell_bits))
            })
            .or_else(|| self.packed.pop().map(FrontierEntry::unpack))
            .or_else(|| self.full.pop())
    }

    pub(super) fn push_successor(
        &mut self,
        parent: FrontierEntry,
        index: usize,
        cost_so_far: usize,
        heuristic_cost: usize,
    ) {
        let mut candidate = FrontierEntry {
            estimated_total_cost: cost_so_far.saturating_add(heuristic_cost),
            heuristic_cost,
            cost_so_far,
            index,
        };
        // Each step or jump costs at least its Manhattan length, so estimates
        // never decrease. On a tie a closer successor beats the parent and the
        // old heap. At saturation equal distances also win by higher cost so far.
        if candidate.estimated_total_cost == parent.estimated_total_cost
            && heuristic_cost <= parent.heuristic_cost
            && self.preferred.is_none_or(|best| candidate > best)
        {
            let Some(displaced) = self.preferred.replace(candidate) else {
                return;
            };
            candidate = displaced;
        }
        // Below saturation, equal estimates and heuristics imply equal costs
        // so far. The three remaining ordering fields fit in a single key.
        if candidate.estimated_total_cost <= self.max_compact_estimate {
            self.compact.push(Reverse(
                ((candidate.estimated_total_cost as u64) << (2 * self.cell_bits))
                    | ((candidate.heuristic_cost as u64) << self.cell_bits)
                    | candidate.index as u64,
            ));
        } else if self.cell_bits <= u32::BITS && candidate.estimated_total_cost != usize::MAX {
            self.packed.push(Reverse(
                ((candidate.estimated_total_cost as u128) << 64)
                    | ((candidate.heuristic_cost as u128) << 32)
                    | candidate.index as u128,
            ));
        } else {
            self.full.push(candidate);
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct FrontierEntry {
    estimated_total_cost: usize,
    heuristic_cost: usize,
    pub(super) cost_so_far: usize,
    pub(super) index: usize,
}

impl FrontierEntry {
    fn unpack_compact(Reverse(rank): Reverse<u64>, cell_bits: u32) -> Self {
        let mask = (1 << cell_bits) - 1;
        let estimated_total_cost = (rank >> (2 * cell_bits)) as usize;
        let heuristic_cost = ((rank >> cell_bits) & mask) as usize;
        Self {
            estimated_total_cost,
            heuristic_cost,
            cost_so_far: estimated_total_cost - heuristic_cost,
            index: (rank & mask) as usize,
        }
    }

    fn unpack(Reverse(rank): Reverse<u128>) -> Self {
        let estimated_total_cost = (rank >> 64) as usize;
        let heuristic_cost = (rank >> 32) as u32 as usize;
        Self {
            estimated_total_cost,
            heuristic_cost,
            cost_so_far: estimated_total_cost - heuristic_cost,
            index: rank as u32 as usize,
        }
    }
}

impl Ord for FrontierEntry {
    fn cmp(&self, other: &Self) -> Ordering {
        // Compare both costs at once. Saturated estimates can still tie with
        // different costs so far, so keep that tie-break before the cell index.
        let rank = |entry: &Self| {
            ((entry.estimated_total_cost as u128) << usize::BITS) | entry.heuristic_cost as u128
        };
        rank(other).cmp(&rank(self)).then_with(|| {
            self.cost_so_far
                .cmp(&other.cost_so_far)
                .then_with(|| other.index.cmp(&self.index))
        })
    }
}

impl PartialOrd for FrontierEntry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

// Low three bits of a packed state: the direction from a cell to its parent.
const TAG_ROOT: u32 = 1;
const TAG_LEFT: u32 = 2;
const TAG_RIGHT: u32 = 3;
const TAG_UP: u32 = 4;
const TAG_DOWN: u32 = 5;

// The first key that has to wait takes room for this many. That skips the two
// smallest reallocations, and later growth still doubles.
const FIRST_KEYS: usize = 16;

/// A* with one `u32` state per cell. Open keys hold the estimate, heuristic and
/// cell index from high to low bits, the last two in `cell_bits` each. This
/// ranks cells like `FrontierEntry`, so both searches expand the same sequence.
///
/// The caller must prove that every cost and estimate fits.
fn search_fast<const UNIT_COST: bool>(
    grid: &Grid,
    request: SearchRequest,
    start_index: usize,
    goal_index: usize,
    initial_heuristic: usize,
    cell_bits: u32,
) -> SearchResult {
    let width = grid.width();
    let height = grid.height();
    let cells = grid.cells();
    let costs = grid.traversal_costs();
    let goal_x = request.goal.x;
    let goal_y = request.goal.y;
    let shift1 = cell_bits;
    let shift2 = 2 * cell_bits;
    let mask = (1u64 << cell_bits) - 1;
    // With `ceil(2^64 / width)`, the high half of a product is the exact row
    // of any `u32` index. It wraps to zero for a width of one.
    let recip = (u64::MAX / width as u64).wrapping_add(1);

    // A step at unit cost keeps the estimate or adds two. If all costs are one,
    // `level` therefore holds the open keys at the current estimate in descending
    // order, and `later` collects the next estimate unsorted. Any other costs use
    // the heap. None of them allocates before a key has to wait.
    let mut heap: BinaryHeap<Reverse<u64>> = BinaryHeap::new();
    let mut level: Vec<u64> = Vec::new();
    let mut later: Vec<u64> = Vec::new();
    let cost_of = |key: u64| (key >> shift2) - ((key >> shift1) & mask);

    // Each expansion holds back one new key as `preferred`. With unit costs that is
    // the best step toward the goal, and it comes next: it keeps the estimate, and
    // its heuristic is lower than that of every tied open key. Any other costs hold
    // back the smallest key and trade it for the top of the heap if that ranks
    // first, so one sift replaces a push and a pop. The bound on estimates keeps
    // every key below `NONE`.
    const NONE: u64 = u64::MAX;
    let mut key = ((initial_heuristic as u64) << shift2)
        | ((initial_heuristic as u64) << shift1)
        | start_index as u64;
    let mut g = 0usize;

    // What a step adds to a key, besides the index and any cost above one.
    let step_closer = (1u64 << shift1).wrapping_neg();
    let step_away = (2u64 << shift2) + (1 << shift1);

    // A state is `((cost + 1) << 3) | tag`, or zero for an unseen cell.
    // `st.wrapping_sub(1)` maps unseen to `u32::MAX` and keeps a seen state below
    // `((cost + 1) << 3) | 7`. One comparison with that key then rejects every
    // cost that does not improve the cell, and accepts any first visit.
    let mut states = vec![0u32; grid.cell_count()];
    states[start_index] = (1 << 3) | TAG_ROOT;
    let mut visited_nodes = 0usize;
    let watch = BudgetWatch::start(request.budget);
    let check_budget = watch.has_limits();

    loop {
        let idx = (key & mask) as usize;
        visited_nodes += 1;
        if idx == goal_index {
            // With unit costs the path has exactly `g` steps.
            let min_steps = if UNIT_COST { g } else { initial_heuristic };
            // Free the queue first, so that it never adds to the route's memory.
            drop((heap, level, later));
            let mut steps = Vec::with_capacity(min_steps + 1);
            steps.push(request.goal);
            append_ancestors_packed(width, &states, goal_index, &mut steps);
            steps.reverse();
            return crate::search::found(
                Path::from_steps_with_cost(steps, g).expect("path contains at least one point"),
                visited_nodes,
            );
        }

        if check_budget && let Err(reason) = watch.check(visited_nodes) {
            return Err(crate::search::budget_error(reason));
        }

        let (x, y) = if recip != 0 {
            let y = ((u128::from(idx as u32) * u128::from(recip)) >> 64) as usize;
            (idx - y * width, y)
        } else {
            (0, idx)
        };

        let mut preferred = NONE;
        let min_next = g + 1;
        let min_next_key = (((min_next + 1) as u32) << 3) | 7;

        // Expand the step in place for each direction. As a loop over an array,
        // its speed depends on whether the compiler unrolls it.
        macro_rules! enter {
            ($inside:expr, $neighbor:expr, $tag:expr, $closer:expr) => {
                if $inside {
                    let (nidx, closer) = ($neighbor, $closer);
                    // Entering a cell costs at least one, so this neighbor cannot
                    // improve whatever its actual cost.
                    let limit = states[nidx].wrapping_sub(1);
                    if min_next_key < limit && cells[nidx] == Cell::Open {
                        let cost = if UNIT_COST { 1 } else { costs[nidx] };
                        let state = ((g + cost + 1) as u32) << 3;
                        if UNIT_COST || (state | 7) < limit {
                            states[nidx] = state | $tag;
                            let mut next = key
                                .wrapping_add(if closer { step_closer } else { step_away })
                                .wrapping_add(((cost - 1) as u64) << shift2)
                                .wrapping_add(nidx as u64)
                                .wrapping_sub(idx as u64);
                            if UNIT_COST && !closer {
                                if later.len() == later.capacity() {
                                    later.reserve(FIRST_KEYS);
                                }
                                later.push(next);
                            } else {
                                if next < preferred {
                                    std::mem::swap(&mut next, &mut preferred);
                                }
                                if UNIT_COST && next != NONE {
                                    level.push(next);
                                } else if next != NONE {
                                    push_heap(&mut heap, next);
                                }
                            }
                        }
                    }
                }
            };
        }
        // Same order as `ordered_neighbors4::<false>`.
        enter!(x + 1 < width, idx + 1, TAG_LEFT, x < goal_x);
        enter!(x > 0, idx - 1, TAG_RIGHT, x > goal_x);
        enter!(y + 1 < height, idx + width, TAG_UP, y < goal_y);
        enter!(y > 0, idx - width, TAG_DOWN, y > goal_y);

        if UNIT_COST && preferred != NONE {
            // The cell was just improved, so its key is current.
            key = preferred;
            g = min_next;
            continue;
        }
        let is_current =
            |key: u64| u64::from(states[(key & mask) as usize] >> 3) == cost_of(key) + 1;
        if preferred != NONE {
            if let Some(mut top) = heap.peek_mut()
                && top.0 < preferred
            {
                std::mem::swap(&mut top.0, &mut preferred);
            }
            if is_current(preferred) {
                key = preferred;
                g = cost_of(key) as usize;
                continue;
            }
        }
        let next = if UNIT_COST {
            if level.is_empty() {
                // Estimates never fall, so no cell at the new estimate can still
                // improve. Drop stale keys once here, without a branch for each.
                let mut kept = 0;
                for i in 0..later.len() {
                    let key = later[i];
                    later[kept] = key;
                    kept += usize::from(is_current(key));
                }
                later.truncate(kept);
                std::mem::swap(&mut level, &mut later);
                level.sort_unstable_by(|a, b| b.cmp(a));
            }
            level.pop()
        } else {
            std::iter::from_fn(|| heap.pop())
                .map(|Reverse(key)| key)
                .find(|&key| is_current(key))
        };
        let Some(next) = next else {
            return crate::search::not_found(visited_nodes);
        };
        key = next;
        g = cost_of(key) as usize;
    }
}

#[inline(always)]
fn push_heap(heap: &mut BinaryHeap<Reverse<u64>>, key: u64) {
    if heap.len() == heap.capacity() {
        heap.reserve(FIRST_KEYS);
    }
    heap.push(Reverse(key));
}

fn append_ancestors_packed(
    width: usize,
    states: &[u32],
    mut current_index: usize,
    steps: &mut Vec<Point>,
) {
    let mut point = *steps.last().expect("path starts at the goal");
    loop {
        let tag = states[current_index] & 7;
        let (offset, dx, dy) = match tag {
            TAG_ROOT => break,
            TAG_LEFT => (-1isize, -1isize, 0isize),
            TAG_RIGHT => (1, 1, 0),
            TAG_UP => (-(width as isize), 0, -1),
            TAG_DOWN => (width as isize, 0, 1),
            _ => unreachable!("only discovered cells have a path"),
        };
        while (states[current_index] & 7) == tag {
            current_index = current_index.wrapping_add_signed(offset);
            point.x = point.x.wrapping_add_signed(dx);
            point.y = point.y.wrapping_add_signed(dy);
            steps.push(point);
        }
    }
}

fn reverse_cost_map_from_goal(grid: &Grid, goal: Point) -> Vec<Option<usize>> {
    let mut costs = vec![None; grid.cell_count()];
    let Some(goal_index) = grid.index_of(goal) else {
        return costs;
    };
    if !grid.is_walkable(goal) {
        return costs;
    }

    let mut frontier = BinaryHeap::from([FrontierEntry {
        heuristic_cost: 0,
        estimated_total_cost: 0,
        cost_so_far: 0,
        index: goal_index,
    }]);
    costs[goal_index] = Some(0);

    while let Some(entry) = frontier.pop() {
        if costs[entry.index] != Some(entry.cost_so_far) {
            continue;
        }

        let index = entry.index;
        let point = grid.point_from_index(index);
        let cost_from_point = costs[index].expect("queued nodes must have a cost");
        let reverse_edge_cost = grid
            .traversal_cost(point)
            .expect("walkable reverse frontier nodes must have a traversal cost");

        for neighbor in grid.neighbors4(point) {
            let neighbor_index = grid
                .index_of(neighbor)
                .expect("walkable neighbors must exist inside the grid");
            let Some(next_cost) = cost_from_point.checked_add(reverse_edge_cost) else {
                continue;
            };
            if costs[neighbor_index].is_some_and(|best| next_cost >= best) {
                continue;
            }

            costs[neighbor_index] = Some(next_cost);
            frontier.push(FrontierEntry {
                heuristic_cost: 0,
                estimated_total_cost: next_cost,
                cost_so_far: next_cost,
                index: neighbor_index,
            });
        }
    }

    costs
}

fn frontier_goal_cost_band_counts(
    frontier: &AStarFrontier,
    goal_cost: usize,
) -> (usize, usize, usize) {
    let mut below = 0usize;
    let mut at = 0usize;
    let mut above = 0usize;

    let entries = frontier
        .compact
        .iter()
        .copied()
        .map(|rank| FrontierEntry::unpack_compact(rank, frontier.cell_bits))
        .chain(frontier.packed.iter().copied().map(FrontierEntry::unpack))
        .chain(frontier.full.iter().copied())
        .chain(frontier.preferred);
    for entry in entries {
        increment_goal_cost_band(
            entry.estimated_total_cost,
            goal_cost,
            &mut below,
            &mut at,
            &mut above,
        );
    }

    (below, at, above)
}

fn increment_goal_cost_band(
    estimated_total_cost: usize,
    goal_cost: usize,
    below: &mut usize,
    at: &mut usize,
    above: &mut usize,
) {
    match estimated_total_cost.cmp(&goal_cost) {
        Ordering::Less => *below += 1,
        Ordering::Equal => *at += 1,
        Ordering::Greater => *above += 1,
    }
}

fn ordered_neighbors4<const TRACK_DIAGNOSTICS: bool>(
    current: Point,
    goal: Point,
) -> [(Point, Parent, bool); 4] {
    // A step past zero wraps out of bounds, which index_of rejects.
    let right = (
        Point::new(current.x + 1, current.y),
        Parent::Left,
        current.x < goal.x,
    );
    let left = (
        Point::new(current.x.wrapping_sub(1), current.y),
        Parent::Right,
        current.x > goal.x,
    );
    let down = (
        Point::new(current.x, current.y + 1),
        Parent::Up,
        current.y < goal.y,
    );
    let up = (
        Point::new(current.x, current.y.wrapping_sub(1)),
        Parent::Down,
        current.y > goal.y,
    );
    let mut neighbors = [right, left, down, up];
    // FrontierEntry breaks ties by index. Only inspection needs the goal
    // first, so it snapshots the frontier before the other neighbors enter.
    if TRACK_DIAGNOSTICS && let Some(i) = neighbors.iter().position(|&(p, _, _)| p == goal) {
        neighbors.swap(0, i);
    }
    neighbors
}

#[cfg(test)]
mod tests {
    use crate::{
        algorithms::astar::AStar,
        grid::{Cell, Grid},
        point::Point,
        search::{Pathfinder, SearchRequest},
    };

    #[test]
    fn finds_a_shortest_path_through_the_only_gap() {
        let mut grid = Grid::new(5, 5).expect("grid dimensions are valid");
        for y in 0..5 {
            if y != 2 {
                grid.set_cell(Point::new(2, y), Cell::Blocked)
                    .expect("valid grid edit");
            }
        }

        let astar = AStar;
        let result = astar.search(
            &grid,
            SearchRequest::new(Point::new(0, 0), Point::new(4, 4)),
        );

        assert!(result.as_ref().expect("valid search request").is_found());
        assert_eq!(
            result.as_ref().expect("valid search request").cost(),
            Some(8)
        );

        let path = result
            .as_ref()
            .expect("valid search request")
            .path()
            .expect("path should exist");
        assert_eq!(path.start(), Point::new(0, 0));
        assert_eq!(path.goal(), Point::new(4, 4));
        assert!(path.steps().contains(&Point::new(2, 2)));
    }

    #[test]
    fn reports_when_no_path_exists() {
        let mut grid = Grid::new(3, 3).expect("grid dimensions are valid");
        for x in 0..3 {
            grid.set_cell(Point::new(x, 1), Cell::Blocked)
                .expect("valid grid edit");
        }

        let astar = AStar;
        let result = astar.search(
            &grid,
            SearchRequest::new(Point::new(0, 0), Point::new(2, 2)),
        );

        assert!(!result.as_ref().expect("valid search request").is_found());
        assert_eq!(result.as_ref().expect("valid search request").cost(), None);
        assert!(
            result
                .as_ref()
                .expect("valid search request")
                .stats()
                .visited_nodes
                > 0
        );
    }

    #[test]
    fn prefers_a_cheaper_weighted_detour() {
        let mut grid = Grid::new(5, 3).expect("grid dimensions are valid");
        assert_eq!(grid.set_traversal_cost(Point::new(1, 1), 5), Ok(()));
        assert_eq!(grid.set_traversal_cost(Point::new(2, 1), 5), Ok(()));
        assert_eq!(grid.set_traversal_cost(Point::new(3, 1), 5), Ok(()));

        let astar = AStar;
        let result = astar.search(
            &grid,
            SearchRequest::new(Point::new(0, 1), Point::new(4, 1)),
        );

        assert!(result.as_ref().expect("valid search request").is_found());
        assert_eq!(
            result.as_ref().expect("valid search request").cost(),
            Some(6)
        );
        let path = result
            .as_ref()
            .expect("valid search request")
            .path()
            .expect("path should exist");
        assert_eq!(path.cost(), 6);
        assert!(
            path.steps().contains(&Point::new(0, 0)) || path.steps().contains(&Point::new(0, 2))
        );
    }

    #[test]
    fn supports_maximum_single_edge_cost() {
        let mut grid = Grid::new(2, 1).expect("grid dimensions are valid");
        assert_eq!(
            grid.set_traversal_cost(Point::new(1, 0), usize::MAX),
            Ok(())
        );

        let result = AStar.search(
            &grid,
            SearchRequest::new(Point::new(0, 0), Point::new(1, 0)),
        );

        assert!(result.as_ref().expect("valid search request").is_found());
        assert_eq!(
            result.as_ref().expect("valid search request").cost(),
            Some(usize::MAX)
        );
        assert_eq!(
            result
                .as_ref()
                .expect("valid search request")
                .path()
                .expect("path should exist")
                .cost(),
            usize::MAX
        );
    }

    #[test]
    fn inspection_saturates_slack_sums_independently() {
        let max = usize::MAX;
        // Both non-goal pops have slack MAX - 2 before discovering the goal.
        let mut grid = Grid::new(3, 1).unwrap();
        let request = SearchRequest::new(Point::new(0, 0), Point::new(2, 0));
        grid.set_traversal_cost(request.goal, max - 1).unwrap();
        let inspection = AStar.inspect(&grid, request);
        assert_eq!(inspection.result, AStar.search(&grid, request));
        let result = inspection.result.unwrap();
        assert_eq!(result.cost(), Some(max));
        assert_eq!(result.stats().visited_nodes, 3);
        let stats = inspection.diagnostics;
        assert_eq!(stats.heuristic_slack_sum, max);
        assert_eq!(stats.heuristic_slack_sum_before_goal_discovery, max);
        assert_eq!(stats.heuristic_slack_sum_after_goal_discovery, 0);
        assert_eq!(stats.max_heuristic_slack, max - 2);

        // The adjacent goal is discovered first. Two cheaper cells to the left
        // are then discovered and popped, each with the same gap as the start.
        let mut grid = Grid::new(4, 1).unwrap();
        let request = SearchRequest::new(Point::new(2, 0), Point::new(3, 0));
        for (gap, after) in [(max / 2, max - 1), (max / 2 + 1, max)] {
            grid.set_traversal_cost(request.goal, gap + 1).unwrap();
            let inspection = AStar.inspect(&grid, request);
            assert_eq!(inspection.result, AStar.search(&grid, request));
            let stats = inspection.diagnostics;
            assert_eq!(stats.heuristic_slack_sum, max);
            assert_eq!(stats.heuristic_slack_sum_before_goal_discovery, gap);
            assert_eq!(stats.heuristic_slack_sum_after_goal_discovery, after);
            assert_eq!(
                stats.relaxations_accepted_after_goal_discovery_first_touch_slack_sum,
                after
            );
        }
    }

    #[test]
    fn equal_maximum_estimates_still_prefer_the_larger_cost_so_far() {
        let mut grid = Grid::new(3, 2).unwrap();
        let request = SearchRequest::new(Point::new(1, 0), Point::new(2, 1));
        grid.set_cell(Point::new(0, 1), Cell::Blocked).unwrap();
        grid.set_traversal_cost(Point::new(0, 0), usize::MAX - 4)
            .unwrap();
        grid.set_traversal_cost(Point::new(2, 0), usize::MAX - 1)
            .unwrap();
        grid.set_traversal_cost(Point::new(1, 1), usize::MAX)
            .unwrap();

        // The left dead end ranks first. Of the two remaining ties the lower
        // cell overflows on its way to the goal, so both must be visited.
        let inspection = AStar.inspect(&grid, request);
        assert_eq!(inspection.result, AStar.search(&grid, request));
        let result = inspection.result.unwrap();
        assert_eq!(result.cost(), Some(usize::MAX));
        assert_eq!(result.stats().visited_nodes, 5);
        assert_eq!(inspection.diagnostics.peak_frontier_len, 3);
    }

    #[test]
    fn saturated_step_away_from_goal_waits_for_the_closer_branch() {
        let mut grid = Grid::try_from_rows(["##.#", "#..#", "#.##", "#..."]).unwrap();
        let request = SearchRequest::new(Point::new(1, 1), Point::new(3, 3));
        for neighbor in [Point::new(2, 1), Point::new(1, 2)] {
            grid.set_traversal_cost(neighbor, usize::MAX - 3).unwrap();
        }

        // Both branches tie at MAX. The right one wins by index, but its
        // upward step must not jump ahead of the four remaining path cells.
        let result = AStar.search(&grid, request).unwrap();
        assert_eq!(result.cost(), Some(usize::MAX));
        assert_eq!(result.stats().visited_nodes, 6);
    }

    #[cfg(target_pointer_width = "64")]
    #[test]
    fn orders_and_counts_estimates_across_the_compact_limit() {
        let mut grid = Grid::new(3, 3).unwrap();
        let request = SearchRequest::new(Point::new(1, 1), Point::new(2, 2));
        let below = Point::new(1, 2);
        // Nine cells need four bits each for index and distance. The left
        // cell ties the lower cell at the last compact estimate, but is farther.
        let limit = (1usize << 56) - 1;
        grid.set_traversal_cost(below, limit - 1).unwrap();
        grid.set_traversal_cost(Point::new(0, 1), limit - 3)
            .unwrap();
        grid.set_traversal_cost(Point::new(2, 1), limit).unwrap();
        grid.set_traversal_cost(Point::new(1, 0), usize::MAX)
            .unwrap();

        let inspection = AStar.inspect(&grid, request);
        assert_eq!(inspection.result, AStar.search(&grid, request));
        let result = inspection.result.unwrap();
        assert_eq!(result.cost(), Some(limit));
        assert_eq!(
            result.path().unwrap().steps(),
            &[request.start, below, request.goal]
        );
        assert_eq!(result.stats().visited_nodes, 3);
        let stats = inspection.diagnostics;
        assert_eq!(stats.goal_first_discovery_frontier_len, Some(4));
        assert_eq!(stats.goal_first_discovery_frontier_at_goal_cost, Some(2));
        assert_eq!(stats.goal_first_discovery_frontier_above_goal_cost, Some(2));
    }

    #[test]
    fn tied_successors_keep_index_order_and_both_count_at_goal_discovery() {
        let grid = Grid::new(2, 2).unwrap();
        let request = SearchRequest::new(Point::new(0, 1), Point::new(1, 0));
        let inspection = AStar.inspect(&grid, request);
        assert_eq!(inspection.result, AStar.search(&grid, request));
        let result = inspection.result.unwrap();
        assert_eq!(
            result.path().unwrap().steps(),
            &[request.start, Point::new(0, 0), request.goal]
        );
        let stats = inspection.diagnostics;
        assert_eq!(stats.goal_first_discovery_frontier_len, Some(2));
        assert_eq!(stats.goal_first_discovery_frontier_at_goal_cost, Some(2));
    }

    #[test]
    fn search_visits_and_breaks_ties_like_inspection() {
        // Inspection always uses the shared full-width frontier. Both agree on
        // paths and visits only if their queues rank every tie alike.
        let mut state = 1u32;
        let mut below = |bound: usize| {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (state >> 16) as usize % bound
        };
        for round in 0..60 {
            let (width, height) = (1 + below(16), 1 + below(16));
            let mut grid = Grid::new(width, height).unwrap();
            for index in 0..width * height {
                let point = Point::new(index % width, index / width);
                if below(4) == 0 {
                    grid.set_cell(point, Cell::Blocked).unwrap();
                } else if round % 3 > 0 {
                    grid.set_traversal_cost(point, 1 + below(5)).unwrap();
                }
            }
            for _ in 0..20 {
                let start = Point::new(below(width), below(height));
                let goal = Point::new(below(width), below(height));
                let request = SearchRequest::new(start, goal);
                assert_eq!(
                    AStar.search(&grid, request),
                    AStar.inspect(&grid, request).result
                );
            }
        }
    }

    #[test]
    fn inspection_tracks_frontier_churn_metrics() {
        let mut grid = Grid::new(5, 5).expect("grid dimensions are valid");
        for y in 0..5 {
            if y != 2 {
                grid.set_cell(Point::new(2, y), Cell::Blocked)
                    .expect("valid grid edit");
            }
        }

        let inspection = AStar.inspect(
            &grid,
            SearchRequest::new(Point::new(0, 0), Point::new(4, 4)),
        );

        assert!(
            inspection
                .result
                .as_ref()
                .expect("valid search request")
                .is_found()
        );
        assert_eq!(
            inspection
                .result
                .as_ref()
                .expect("valid search request")
                .cost(),
            Some(8)
        );
        assert!(inspection.diagnostics.frontier_pushes > 0);
        assert!(inspection.diagnostics.frontier_pops > 0);
        assert!(inspection.diagnostics.peak_frontier_len > 0);
        assert!(inspection.diagnostics.distinct_estimated_total_costs_popped > 0);
        assert!(inspection.diagnostics.max_equal_f_pop_run > 0);
        assert!(inspection.diagnostics.goal_cost_plateau_pops > 0);
        assert_eq!(
            inspection.diagnostics.heuristic_slack_zero_pops
                + inspection.diagnostics.heuristic_slack_1_to_4_pops
                + inspection.diagnostics.heuristic_slack_5_to_16_pops
                + inspection.diagnostics.heuristic_slack_17_plus_pops,
            inspection
                .result
                .as_ref()
                .expect("valid search request")
                .stats()
                .visited_nodes
        );
        assert!(
            inspection.diagnostics.frontier_pushes > inspection.diagnostics.relaxations_accepted
        );
        assert!(
            inspection.diagnostics.relaxation_attempts
                >= inspection
                    .diagnostics
                    .relaxation_attempts_after_goal_discovery
        );
        assert!(
            inspection.diagnostics.relaxations_accepted
                >= inspection
                    .diagnostics
                    .relaxations_accepted_after_goal_discovery
        );
        assert_eq!(
            inspection
                .diagnostics
                .relaxations_accepted_after_goal_discovery_first_touch
                + inspection
                    .diagnostics
                    .relaxations_accepted_after_goal_discovery_improved,
            inspection
                .diagnostics
                .relaxations_accepted_after_goal_discovery
        );
        assert_eq!(
            inspection
                .diagnostics
                .relaxations_accepted_after_goal_discovery_first_touch_slack_zero
                + inspection
                    .diagnostics
                    .relaxations_accepted_after_goal_discovery_first_touch_slack_1_to_4
                + inspection
                    .diagnostics
                    .relaxations_accepted_after_goal_discovery_first_touch_slack_5_to_16
                + inspection
                    .diagnostics
                    .relaxations_accepted_after_goal_discovery_first_touch_slack_17_plus,
            inspection
                .diagnostics
                .relaxations_accepted_after_goal_discovery_first_touch
        );
        assert!(
            inspection.diagnostics.frontier_pops
                >= inspection
                    .result
                    .as_ref()
                    .expect("valid search request")
                    .stats()
                    .visited_nodes
                    + inspection.diagnostics.stale_pops_skipped
        );
        assert_eq!(
            inspection.diagnostics.stale_pops_before_goal_discovery
                + inspection.diagnostics.stale_pops_after_goal_discovery,
            inspection.diagnostics.stale_pops_skipped
        );
        assert_eq!(
            inspection.diagnostics.visited_nodes_before_goal_discovery
                + inspection.diagnostics.visited_nodes_after_goal_discovery,
            inspection
                .result
                .as_ref()
                .expect("valid search request")
                .stats()
                .visited_nodes
        );
        assert_eq!(
            inspection
                .diagnostics
                .visited_nodes_after_goal_discovery_below_goal_cost
                + inspection
                    .diagnostics
                    .visited_nodes_after_goal_discovery_at_goal_cost
                + inspection
                    .diagnostics
                    .visited_nodes_after_goal_discovery_above_goal_cost,
            inspection.diagnostics.visited_nodes_after_goal_discovery
        );
        assert_eq!(
            inspection
                .diagnostics
                .stale_pops_after_goal_discovery_below_goal_cost
                + inspection
                    .diagnostics
                    .stale_pops_after_goal_discovery_at_goal_cost
                + inspection
                    .diagnostics
                    .stale_pops_after_goal_discovery_above_goal_cost,
            inspection.diagnostics.stale_pops_after_goal_discovery
        );
    }

    #[test]
    fn inspection_reports_weighted_path_cost() {
        let mut grid = Grid::new(5, 3).expect("grid dimensions are valid");
        assert_eq!(grid.set_traversal_cost(Point::new(1, 1), 5), Ok(()));
        assert_eq!(grid.set_traversal_cost(Point::new(2, 1), 5), Ok(()));
        assert_eq!(grid.set_traversal_cost(Point::new(3, 1), 5), Ok(()));

        let inspection = AStar.inspect(
            &grid,
            SearchRequest::new(Point::new(0, 1), Point::new(4, 1)),
        );

        assert!(
            inspection
                .result
                .as_ref()
                .expect("valid search request")
                .is_found()
        );
        assert_eq!(
            inspection
                .result
                .as_ref()
                .expect("valid search request")
                .cost(),
            Some(6)
        );
        assert_eq!(
            inspection
                .result
                .as_ref()
                .expect("valid search request")
                .path()
                .expect("path should exist")
                .cost(),
            6
        );
        assert!(inspection.diagnostics.max_heuristic_slack > 0);
        assert_eq!(
            inspection.diagnostics.goal_first_discovery_path_cost,
            Some(6)
        );
        assert!(
            inspection
                .diagnostics
                .goal_first_discovery_visited_nodes
                .is_some()
        );
        assert!(
            inspection
                .diagnostics
                .goal_first_discovery_frontier_len
                .is_some()
        );
        assert_eq!(
            inspection
                .diagnostics
                .goal_first_discovery_frontier_below_goal_cost
                .zip(
                    inspection
                        .diagnostics
                        .goal_first_discovery_frontier_at_goal_cost
                )
                .zip(
                    inspection
                        .diagnostics
                        .goal_first_discovery_frontier_above_goal_cost
                )
                .map(|((below, at), above)| below + at + above),
            inspection.diagnostics.goal_first_discovery_frontier_len
        );
        assert_eq!(
            inspection.diagnostics.visited_nodes_before_goal_discovery
                + inspection.diagnostics.visited_nodes_after_goal_discovery,
            inspection
                .result
                .as_ref()
                .expect("valid search request")
                .stats()
                .visited_nodes
        );
        assert!(inspection.diagnostics.visited_nodes_after_goal_discovery > 0);
        assert!(
            inspection
                .diagnostics
                .relaxation_attempts_after_goal_discovery
                >= inspection
                    .diagnostics
                    .relaxations_accepted_after_goal_discovery
        );
        assert_eq!(
            inspection
                .diagnostics
                .relaxations_accepted_after_goal_discovery_first_touch
                + inspection
                    .diagnostics
                    .relaxations_accepted_after_goal_discovery_improved,
            inspection
                .diagnostics
                .relaxations_accepted_after_goal_discovery
        );
        assert_eq!(
            inspection
                .diagnostics
                .relaxations_accepted_after_goal_discovery_first_touch_slack_zero
                + inspection
                    .diagnostics
                    .relaxations_accepted_after_goal_discovery_first_touch_slack_1_to_4
                + inspection
                    .diagnostics
                    .relaxations_accepted_after_goal_discovery_first_touch_slack_5_to_16
                + inspection
                    .diagnostics
                    .relaxations_accepted_after_goal_discovery_first_touch_slack_17_plus,
            inspection
                .diagnostics
                .relaxations_accepted_after_goal_discovery_first_touch
        );
        assert_eq!(
            inspection
                .diagnostics
                .visited_nodes_after_goal_discovery_below_goal_cost
                + inspection
                    .diagnostics
                    .visited_nodes_after_goal_discovery_at_goal_cost
                + inspection
                    .diagnostics
                    .visited_nodes_after_goal_discovery_above_goal_cost,
            inspection.diagnostics.visited_nodes_after_goal_discovery
        );
        assert_eq!(
            inspection
                .diagnostics
                .stale_pops_after_goal_discovery_below_goal_cost
                + inspection
                    .diagnostics
                    .stale_pops_after_goal_discovery_at_goal_cost
                + inspection
                    .diagnostics
                    .stale_pops_after_goal_discovery_above_goal_cost,
            inspection.diagnostics.stale_pops_after_goal_discovery
        );
        assert!(
            inspection
                .diagnostics
                .heuristic_slack_sum_before_goal_discovery
                + inspection
                    .diagnostics
                    .heuristic_slack_sum_after_goal_discovery
                == inspection.diagnostics.heuristic_slack_sum
        );
    }
}
