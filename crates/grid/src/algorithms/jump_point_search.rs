//! Static-grid [`Pathfinder`]: online cardinal Jump Point Search.
//!
//! Each search scans its jump rays at query time and returns the standard
//! invalid/found/no-path outcome. Jump-edge cost sums per-cell
//! [`traversal_cost`](crate::Grid::traversal_cost) and uses a Manhattan heuristic.
//! Prefer [`super::astar::AStar`] as the general weighted default, or
//! [`super::jps_plus::JpsPlusBuilder`] when a static map justifies preprocessing.

use std::{cmp::Reverse, collections::BinaryHeap};

use super::{astar::AStarFrontier, bfs::check_first_expansion, dijkstra::first_budget_check};
use crate::{
    algorithms::jps_cardinal::{
        Direction, PointKind, classify_point_kind, manhattan_distance, reconstruct_jump_path, step,
        straight_path,
    },
    grid::{Cell, Grid},
    path::Path,
    point::Point,
    search::{Pathfinder, SearchRequest, SearchResult},
};

/// Online cardinal [`Pathfinder`]: Jump Point Search (4-way).
///
/// Scans jump rays at query time; weighted jump edges sum `traversal_cost` along the
/// ray. Prefer on corridor-heavy maps; open rooms limit pruning. Prefer JPS+ when many
/// queries share a static grid (precomputed jump table).
#[derive(Debug, Default, Clone, Copy)]
pub struct JumpPointSearch;

/// Frontier and jump-scan counters from an instrumented [`JumpPointSearch::inspect`] run.
///
/// Bakeoff/inspect only; not part of public [`crate::SearchStats`].
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct JumpPointSearchDiagnostics {
    /// Open-set inserts (including re-pushes after decrease).
    pub frontier_pushes: usize,
    /// Open-set pops (including stale).
    pub frontier_pops: usize,
    /// Pops discarded because a better cost was already known.
    pub stale_pops_skipped: usize,
    /// Peak open-set size.
    pub peak_frontier_len: usize,
    /// Cardinal ray scan starts.
    pub scan_attempts: usize,
    /// Scans that hit a wall or the grid edge immediately, or whose cost overflowed.
    pub blocked_scans: usize,
    /// Scans that produced a jump stop.
    pub successful_scans: usize,
    /// Candidate jump-edge relaxations considered.
    pub relaxation_attempts: usize,
    /// Relaxations that improved the known cost.
    pub relaxations_accepted: usize,
    /// Sum of jump lengths (cells) over successful scans.
    pub total_jump_length: usize,
    /// Longest single jump observed.
    pub max_jump_length: usize,
    /// Stops after a single-cell jump.
    pub jump_length_1_stops: usize,
    /// Stops after a short jump (2..=4 cells).
    pub jump_length_2_to_4_stops: usize,
    /// Stops after a long jump (≥5 cells).
    pub jump_length_5_plus_stops: usize,
    /// Rays that stopped because the goal was reached.
    pub goal_stops: usize,
    /// Rays that stopped at a branch cell.
    pub branch_stops: usize,
    /// Rays that stopped at an elbow turn.
    pub elbow_turn_stops: usize,
    /// Rays that stopped at a dead-end.
    pub dead_end_stops: usize,
}

/// Search outcome paired with jump-pruning diagnostics.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JumpPointSearchInspection {
    /// Standard found/no-path or invalid/budget result.
    pub result: SearchResult,
    /// Jump-scan tallies for this instrumented run.
    pub diagnostics: JumpPointSearchDiagnostics,
}

impl JumpPointSearch {
    /// Counts scans in all four directions at each expanded jump point.
    ///
    /// This includes the return ray toward the parent that [`Pathfinder::search`]
    /// skips. Use these counters to compare pruning opportunities, not to time
    /// normal search. Invalid endpoints return an error in [`JumpPointSearchInspection::result`].
    #[must_use]
    pub fn inspect(&self, grid: &Grid, request: SearchRequest) -> JumpPointSearchInspection {
        if let Err(error) = crate::search::validate_request(grid, request) {
            return JumpPointSearchInspection {
                result: Err(error),
                diagnostics: JumpPointSearchDiagnostics::default(),
            };
        }
        let execution = search_impl::<true>(grid, request);
        JumpPointSearchInspection {
            result: execution.result,
            diagnostics: execution.diagnostics,
        }
    }
}

impl Pathfinder for JumpPointSearch {
    fn name(&self) -> &'static str {
        "jump-point-search"
    }

    fn search(&self, grid: &Grid, request: SearchRequest) -> SearchResult {
        crate::search::validate_request(grid, request)?;
        search_impl::<false>(grid, request).result
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct SearchExecution {
    result: SearchResult,
    diagnostics: JumpPointSearchDiagnostics,
}

fn search_impl<const TRACK_DIAGNOSTICS: bool>(
    grid: &Grid,
    request: SearchRequest,
) -> SearchExecution {
    let mut diagnostics = JumpPointSearchDiagnostics::default();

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

    // Inspection still records the initial push and pop on an exhausted budget.
    if !TRACK_DIAGNOSTICS && let Err(error) = check_first_expansion(request.budget) {
        return SearchExecution {
            result: Err(error),
            diagnostics,
        };
    }
    let check_at = first_budget_check(request.budget);
    let initial_heuristic = manhattan_distance(request.start, request.goal);
    let count = grid.cell_count();
    let cell_bits = usize::BITS - (count - 1).leading_zeros();
    let max_compact_estimate = u64::MAX
        .checked_shr(2 * cell_bits)
        .unwrap_or(0)
        .min((usize::MAX - 1) as u64) as usize;
    // A path enters each cell at most once, so `max_g` bounds every cost. If it
    // fits `u32` and the estimate fits its key, `search_fast` needs no overflow
    // checks. Inspection and all other grids use the full-width tables.
    if !TRACK_DIAGNOSTICS
        && count <= u32::MAX as usize
        && let Some(max_g) = (count as u64).checked_mul(grid.max_assigned_cost() as u64)
        && max_g < (u32::MAX as u64)
        && (max_g + (grid.width() + grid.height()) as u64) < (max_compact_estimate as u64)
    {
        // A state keeps two bits for a direction, which leaves 30 of a `u32`.
        let search = if max_g >= 1 << 30 {
            search_fast::<false, u64>
        } else if grid.is_unit_cost() {
            search_fast::<true, u32>
        } else {
            search_fast::<false, u32>
        };
        let result = search(grid, request, start_index, goal_index, check_at, cell_bits);
        return SearchExecution {
            result,
            diagnostics,
        };
    }

    let mut frontier = AStarFrontier::new(start_index, initial_heuristic, count);
    // Zero both tables together unless their combined size exceeds Vec's
    // single-allocation limit, which can happen on 32-bit targets.
    let (mut records, mut separate_parents);
    let (best_costs, parents) = if std::alloc::Layout::array::<[usize; 2]>(count).is_ok() {
        records = vec![0; count * 2];
        records.split_at_mut(count)
    } else {
        records = vec![0; count];
        separate_parents = vec![0; count];
        (records.as_mut_slice(), separate_parents.as_mut_slice())
    };
    let mut visited_nodes = 0usize;
    let watch = crate::search::BudgetWatch::start(request.budget);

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
            }
            continue;
        }

        visited_nodes += 1;
        if entry.index == goal_index {
            break;
        }

        if visited_nodes >= check_at
            && let Err(reason) = watch.check(visited_nodes)
        {
            return SearchExecution {
                result: Err(crate::search::budget_error(reason)),
                diagnostics,
            };
        }

        let current = grid.point_from_index(entry.index);
        // Retracing a positive-cost ray cannot improve its parent. If the start
        // is inside a corridor, it also scanned the far end at a lower cost.
        // Inspection still measures all four rays.
        let reverse = if TRACK_DIAGNOSTICS || entry.index == start_index {
            None
        } else {
            let parent = parents[entry.index];
            let horizontal = parent.abs_diff(entry.index) < grid.width();
            Some(match (parent < entry.index, horizontal) {
                (true, true) => Direction::Left,
                (false, true) => Direction::Right,
                (true, false) => Direction::Up,
                (false, false) => Direction::Down,
            })
        };
        // Keep the axis and stride constant throughout each scan.
        let mut scan = {
            #[inline(always)]
            |direction| {
                if reverse == Some(direction) {
                    return;
                }
                if TRACK_DIAGNOSTICS {
                    diagnostics.scan_attempts += 1;
                }

                let Some(scan_stop) = jump_in_direction(grid, current, direction, request.goal)
                else {
                    if TRACK_DIAGNOSTICS {
                        diagnostics.blocked_scans += 1;
                    }
                    return;
                };

                if TRACK_DIAGNOSTICS {
                    let length = manhattan_distance(current, scan_stop.target);
                    diagnostics.successful_scans += 1;
                    diagnostics.total_jump_length += length;
                    diagnostics.max_jump_length = diagnostics.max_jump_length.max(length);
                    match length {
                        0 => {}
                        1 => diagnostics.jump_length_1_stops += 1,
                        2..=4 => diagnostics.jump_length_2_to_4_stops += 1,
                        _ => diagnostics.jump_length_5_plus_stops += 1,
                    }

                    if scan_stop.target_index == goal_index {
                        diagnostics.goal_stops += 1;
                    } else {
                        match classify_point_kind(grid, scan_stop.target) {
                            PointKind::Branch => diagnostics.branch_stops += 1,
                            PointKind::ElbowTurn => diagnostics.elbow_turn_stops += 1,
                            PointKind::DeadEnd => diagnostics.dead_end_stops += 1,
                            PointKind::StraightCorridor => {
                                unreachable!("rays cross straight corridors")
                            }
                        }
                    }
                    diagnostics.relaxation_attempts += 1;
                }

                let Some(next_cost) = entry.cost_so_far.checked_add(scan_stop.edge_weight) else {
                    return;
                };
                // Every jump has positive weight. Only the start is reachable at zero cost.
                let best = best_costs[scan_stop.target_index];
                if scan_stop.target_index == start_index || (best != 0 && next_cost >= best) {
                    return;
                }

                best_costs[scan_stop.target_index] = next_cost;
                parents[scan_stop.target_index] = entry.index;
                let heuristic_cost = manhattan_distance(scan_stop.target, request.goal);
                frontier.push_successor(entry, scan_stop.target_index, next_cost, heuristic_cost);

                if TRACK_DIAGNOSTICS {
                    diagnostics.relaxations_accepted += 1;
                    diagnostics.frontier_pushes += 1;
                    diagnostics.peak_frontier_len =
                        diagnostics.peak_frontier_len.max(frontier.len());
                }
            }
        };
        scan(Direction::Left);
        scan(Direction::Right);
        scan(Direction::Up);
        scan(Direction::Down);
    }

    let goal_cost = best_costs[goal_index];
    let result = if goal_cost != 0 {
        crate::search::found(
            reconstruct_jump_path(grid, parents, start_index, goal_index, goal_cost),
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

/// The lowest cost of a cell and the direction that entered it, as
/// `cost << 2 | direction`.
trait State: Copy + Default + Into<u64> {
    fn pack(state: u64) -> Self;
}

impl State for u32 {
    fn pack(state: u64) -> Self {
        state as Self
    }
}

impl State for u64 {
    fn pack(state: u64) -> Self {
        state
    }
}

/// Estimates less than this far above the current one skip the heap.
const NEAR: usize = u8::BITS as usize;

/// Open keys for `search_fast`. The heuristic is consistent, so estimates never
/// fall and only keys at the current estimate need an order.
struct OpenKeys {
    /// Current estimate.
    f: usize,
    /// Best new key at `f`. The compact estimate bound excludes `u64::MAX`.
    first: u64,
    /// Remaining keys at `f` in descending order. Any others at `f` are larger and in `far`.
    level: Vec<u64>,
    /// Unsorted keys less than `NEAR` above `f`, by estimate modulo `NEAR`.
    near: [Vec<u64>; NEAR],
    /// One bit per nonempty `near` slot.
    occupied: u8,
    /// All other keys.
    far: BinaryHeap<Reverse<u64>>,
    /// Position of the estimate in a key.
    shift: u32,
}

impl OpenKeys {
    #[inline(always)]
    fn pop<S: State>(&mut self, states: &[S]) -> Option<u64> {
        if self.first != u64::MAX {
            return Some(std::mem::replace(&mut self.first, u64::MAX));
        }
        self.level.pop().or_else(|| self.advance(states))
    }

    /// Pops the first key at the next estimate once `level` is empty.
    #[inline(never)]
    fn advance<S: State>(&mut self, states: &[S]) -> Option<u64> {
        loop {
            let offset = self.occupied.rotate_right(self.f as u32).trailing_zeros() as usize;
            let far = self.far.peek().map(|key| (key.0 >> self.shift) as usize);
            if let Some(far) = far
                && (self.occupied == 0 || far - self.f < offset)
            {
                self.f = far;
                return self.far.pop().map(|key| key.0);
            }
            if self.occupied == 0 {
                return None;
            }
            self.f += offset;
            let slot = self.f % NEAR;
            self.occupied &= !(1 << slot);
            std::mem::swap(&mut self.level, &mut self.near[slot]);
            // Reuse the storage. At unit cost, a step away from the goal adds two.
            let next = (slot + 2) % NEAR;
            if self.near[next].capacity() == 0 {
                self.near.swap(slot, next);
            }
            while let Some(&Reverse(key)) = self.far.peek()
                && (key >> self.shift) as usize == self.f
            {
                self.far.pop();
                self.level.push(key);
            }
            // A lower cost never increases again. Discard superseded entries
            // before sorting; a whole level can be stale.
            if self.level.len() > 1 {
                let bits = self.shift / 2;
                let mask = (1u64 << bits) - 1;
                self.level.retain(|&key| {
                    let i = (key & mask) as usize;
                    let h = ((key >> bits) & mask) as usize;
                    (states[i].into() >> 2) as usize == self.f - h
                });
                if self.level.is_empty() {
                    continue;
                }
            }
            // Keys arrive mostly in ascending order. The sort is faster on the reverse.
            self.level.reverse();
            self.level.sort_unstable_by(|a, b| b.cmp(a));
            return self.level.pop();
        }
    }

    #[inline(always)]
    fn push(&mut self, f: usize, key: u64) {
        let append = |keys: &mut Vec<u64>, key| {
            if keys.len() == keys.capacity() {
                keys.reserve(32);
            }
            keys.push(key);
        };
        if f == self.f {
            // The stop is closer to the goal than every key at `f` except perhaps
            // the other stop from the same expansion that kept the estimate.
            if self.first != u64::MAX {
                append(&mut self.level, self.first.max(key));
            }
            self.first = self.first.min(key);
        } else if f - self.f < NEAR {
            append(&mut self.near[f % NEAR], key);
            self.occupied |= 1 << (f % NEAR);
        } else {
            self.far.push(Reverse(key));
        }
    }
}

/// Scans up to the goal, a side exit or a dead end. Returns the full length
/// and the price after `first`, whose cost the caller has already added.
// Out of line because most rays end at their first cell.
#[inline(never)]
fn corridor<const UNIT_COST: bool>(
    grid: &Grid,
    first: usize,
    goal: usize,
    room: usize,
    ahead: usize,
    side: usize,
    (before, after): (bool, bool),
) -> (usize, usize) {
    let cells = grid.cells();
    let costs = grid.traversal_costs();
    // With neither side present, cells are contiguous. On an open line
    // the only stops are the goal and the ends of the grid.
    if !before && !after && grid.is_all_open() {
        let extra = if (goal > first) == (ahead == 1) {
            goal.abs_diff(first)
        } else {
            room - 1
        };
        let price = if UNIT_COST {
            extra
        } else if ahead == 1 {
            costs[first + 1..first + 1 + extra].iter().sum()
        } else {
            costs[first - extra..first].iter().sum()
        };
        return (1 + extra, price);
    }
    let open = |index: usize| cells[index] == Cell::Open;
    let mut index = first;
    let mut len = 1;
    let mut extra = 0;
    while len < room && open(index.wrapping_add(ahead)) {
        index = index.wrapping_add(ahead);
        len += 1;
        if !UNIT_COST {
            extra += costs[index];
        }
        if index == goal || (before && open(index - side)) | (after && open(index + side)) {
            break;
        }
    }
    (len, if UNIT_COST { len - 1 } else { extra })
}

/// Online JPS with one table of packed states. Keys hold the estimate, heuristic
/// and cell index from high to low bits, the last two in `cell_bits` each, so
/// ties break as in the full-width search.
///
/// The caller must prove that every cost and estimate fits.
fn search_fast<const UNIT_COST: bool, S: State>(
    grid: &Grid,
    request: SearchRequest,
    start_index: usize,
    goal_index: usize,
    check_at: usize,
    cell_bits: u32,
) -> SearchResult {
    let width = grid.width();
    let height = grid.height();
    let cells = grid.cells();
    let costs = grid.traversal_costs();
    let goal_x = request.goal.x;
    let goal_y = request.goal.y;
    let mask = (1u64 << cell_bits) - 1;
    // With `ceil(2^64 / width)`, the high half of a product is the exact row
    // of any `u32` index. Only a width of one gives a zero reciprocal.
    let recip = (u64::MAX / width as u64).wrapping_add(1);
    let pack = |f: usize, h: usize, index: usize| {
        (f as u64) << (2 * cell_bits) | (h as u64) << cell_bits | index as u64
    };

    let f = manhattan_distance(request.start, request.goal);
    let mut open_keys = OpenKeys {
        f,
        first: pack(f, f, start_index),
        level: Vec::new(),
        near: [const { Vec::new() }; NEAR],
        occupied: 0,
        far: BinaryHeap::new(),
        shift: 2 * cell_bits,
    };

    // Zero means unseen, so give the start a direction. Every other cost is positive.
    let mut states = vec![S::default(); cells.len()];
    let states = &mut states[..cells.len()];
    states[start_index] = S::pack(1);
    let mut visited_nodes = 0usize;
    let watch = crate::search::BudgetWatch::start(request.budget);

    while let Some(key) = open_keys.pop(states) {
        let idx = (key & mask) as usize;
        let h = ((key >> cell_bits) & mask) as usize;
        let g = open_keys.f - h;

        let state: u64 = states[idx].into();
        if (state >> 2) as usize != g {
            continue;
        }

        visited_nodes += 1;
        if h == 0 {
            break;
        }

        if visited_nodes >= check_at
            && let Err(reason) = watch.check(visited_nodes)
        {
            return Err(crate::search::budget_error(reason));
        }

        // Skip the ray back to the parent, as `search_impl` explains.
        let reverse = if idx == start_index {
            u64::MAX
        } else {
            (state & 3) ^ 1
        };

        let (x, y) = if recip != 0 {
            let y = ((u128::from(idx as u32) * u128::from(recip)) >> 64) as usize;
            (idx - y * width, y)
        } else {
            (0, idx)
        };
        let (right, below) = (width - 1 - x, height - 1 - y);

        // Scans up to `room` cells in one direction and stops where
        // `jump_in_direction` does. The offsets stay constant throughout each scan.
        let mut scan = {
            #[inline(always)]
            |direction: Direction, room: usize, ahead: usize, side: usize, sides: (bool, bool)| {
                if direction as u64 == reverse || room == 0 {
                    return;
                }
                let cost = |index: usize| if UNIT_COST { 1 } else { costs[index] };
                let open = |index: usize| cells[index] == Cell::Open;

                let mut stop = idx.wrapping_add(ahead);
                let mut next_g = g + cost(stop);
                let mut steps = 1;
                // A stop ends every ray that enters it, so a cell with a cost needs
                // no scan. Most first cells already have one that is no worse.
                let mut seen: u64 = states[stop].into();
                if seen == 0 {
                    if !open(stop) {
                        return;
                    }
                    if stop != goal_index
                        && !(sides.0 && open(stop - side))
                        && !(sides.1 && open(stop + side))
                    {
                        let extra;
                        (steps, extra) =
                            corridor::<UNIT_COST>(grid, stop, goal_index, room, ahead, side, sides);
                        stop = idx.wrapping_add(ahead.wrapping_mul(steps));
                        next_g += extra;
                        seen = states[stop].into();
                    }
                }
                if seen != 0 && next_g >= (seen >> 2) as usize {
                    return;
                }
                states[stop] = S::pack((next_g as u64) << 2 | direction as u64);

                // Orient the axis so `from < to` means moving toward the goal.
                // Each step reduces h by one until alignment, then adds one.
                let (from, to) = match direction {
                    Direction::Left => (goal_x, x),
                    Direction::Right => (x, goal_x),
                    Direction::Up => (goal_y, y),
                    Direction::Down => (y, goal_y),
                };
                let (next_f, next_h) = if UNIT_COST && steps == 1 {
                    if from < to {
                        (open_keys.f, h - 1)
                    } else {
                        (open_keys.f + 2, h + 1)
                    }
                } else {
                    let toward = to.saturating_sub(from);
                    let next_h = h + steps - 2 * toward.min(steps);
                    (next_g + next_h, next_h)
                };
                open_keys.push(next_f, pack(next_f, next_h, stop));
            }
        };
        let (columns, rows) = ((x > 0, right > 0), (y > 0, below > 0));
        scan(Direction::Left, x, 1usize.wrapping_neg(), width, rows);
        scan(Direction::Right, right, 1, width, rows);
        scan(Direction::Up, y, width.wrapping_neg(), 1, columns);
        scan(Direction::Down, below, width, 1, columns);
    }

    let goal_cost = (states[goal_index].into() >> 2) as usize;
    if goal_cost == 0 {
        return crate::search::not_found(visited_nodes);
    }
    // If the goal was the second pop, only the start could have reached it.
    if visited_nodes == 2 {
        return crate::search::found(
            straight_path(request.start, request.goal, goal_cost),
            visited_nodes,
        );
    }
    // Unit prices give the exact length. Otherwise reserve the Manhattan lower bound.
    let capacity = if UNIT_COST { goal_cost } else { f };
    let mut steps = Vec::with_capacity(capacity + 1);
    let mut p = request.goal;
    let mut index = goal_index;
    steps.push(p);
    // Interior cells have no state. Keep walking in the same direction
    // until the parent stop, expanding each ray on the way.
    while index != start_index {
        let (back, dx, dy) = match states[index].into() & 3 {
            0 => (1, 1, 0),
            1 => (1usize.wrapping_neg(), -1, 0),
            2 => (width, 0, 1),
            _ => (width.wrapping_neg(), 0, -1),
        };
        let previous =
            |p: Point| Point::new(p.x.wrapping_add_signed(dx), p.y.wrapping_add_signed(dy));
        index = index.wrapping_add(back);
        p = previous(p);
        steps.push(p);
        let mut n = 0usize;
        while states[index].into() == 0 {
            index = index.wrapping_add(back);
            n += 1;
        }
        if n > 0 {
            steps.extend((0..n).map(|_| {
                p = previous(p);
                p
            }));
        }
    }
    steps.reverse();
    crate::search::found(
        Path::from_steps_with_cost(steps, goal_cost).expect("path contains the goal"),
        visited_nodes,
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ScanStop {
    target: Point,
    target_index: usize,
    edge_weight: usize,
}

// Most rays stop after one step. Keep the scan result local to the relaxation loop.
#[inline(always)]
fn jump_in_direction(
    grid: &Grid,
    start: Point,
    direction: Direction,
    goal: Point,
) -> Option<ScanStop> {
    let mut point = start;
    let mut edge_weight = 0usize;

    while let Some((next_point, weight)) = step(grid, point, direction) {
        point = next_point;
        edge_weight = edge_weight.checked_add(weight)?;

        // The cell behind is open. With no side exit, the next step either
        // continues a straight corridor or leaves us at its dead end.
        let side_exit = match direction {
            Direction::Left | Direction::Right => {
                grid.is_walkable(Point::new(point.x, point.y.wrapping_sub(1)))
                    || grid.is_walkable(Point::new(point.x, point.y + 1))
            }
            Direction::Up | Direction::Down => {
                grid.is_walkable(Point::new(point.x.wrapping_sub(1), point.y))
                    || grid.is_walkable(Point::new(point.x + 1, point.y))
            }
        };
        if point == goal || side_exit {
            break;
        }
    }
    (edge_weight != 0).then_some(ScanStop {
        target: point,
        target_index: grid.index_of(point)?,
        edge_weight,
    })
}

#[cfg(test)]
mod tests {
    use crate::{
        algorithms::jps_cardinal::{PointKind, classify_point_kind},
        algorithms::jump_point_search::JumpPointSearch,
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

        let jps = JumpPointSearch;
        let result = jps.search(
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
        assert!(path.steps().contains(&Point::new(2, 2)));
    }

    #[test]
    fn reports_when_no_path_exists() {
        let mut grid = Grid::new(3, 3).expect("grid dimensions are valid");
        for x in 0..3 {
            grid.set_cell(Point::new(x, 1), Cell::Blocked)
                .expect("valid grid edit");
        }

        let jps = JumpPointSearch;
        let result = jps.search(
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
    fn skips_a_straight_corridor() {
        let grid = Grid::new(8, 1).expect("grid dimensions are valid");
        let jps = JumpPointSearch;
        let result = jps.search(
            &grid,
            SearchRequest::new(Point::new(0, 0), Point::new(7, 0)),
        );

        assert!(result.as_ref().expect("valid search request").is_found());
        assert_eq!(
            result.as_ref().expect("valid search request").cost(),
            Some(7)
        );
        assert_eq!(
            result
                .as_ref()
                .expect("valid search request")
                .stats()
                .visited_nodes,
            2
        );
        let path = result
            .as_ref()
            .expect("valid search request")
            .path()
            .expect("path should exist");
        assert_eq!(path.len(), 8);
    }

    #[test]
    fn charges_per_cell_traversal_cost_matching_dijkstra() {
        let mut grid = Grid::new(8, 1).expect("grid dimensions are valid");
        assert_eq!(grid.set_traversal_cost(Point::new(4, 0), 5), Ok(()));

        let request = SearchRequest::new(Point::new(0, 0), Point::new(7, 0));
        let jps_cost = JumpPointSearch
            .search(&grid, request)
            .as_ref()
            .expect("valid search request")
            .cost();
        let dijkstra_cost = crate::Dijkstra
            .search(&grid, request)
            .as_ref()
            .expect("valid search request")
            .cost();

        assert_eq!(jps_cost, Some(11));
        assert_eq!(jps_cost, dijkstra_cost);
    }

    #[test]
    fn supports_maximum_single_edge_cost() {
        let mut grid = Grid::new(2, 1).expect("grid dimensions are valid");
        assert_eq!(
            grid.set_traversal_cost(Point::new(1, 0), usize::MAX),
            Ok(())
        );

        let result = JumpPointSearch.search(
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
    fn skips_overflowing_jump_costs_matching_dijkstra() {
        let mut grid = Grid::new(3, 1).expect("grid dimensions are valid");
        assert_eq!(
            grid.set_traversal_cost(Point::new(1, 0), usize::MAX),
            Ok(())
        );

        let request = SearchRequest::new(Point::new(0, 0), Point::new(2, 0));
        let jps = JumpPointSearch.search(&grid, request);
        let dijkstra = crate::Dijkstra.search(&grid, request);

        assert!(!jps.as_ref().expect("valid search request").is_found());
        assert_eq!(jps.as_ref().expect("valid search request").cost(), None);
        assert_eq!(
            jps.as_ref().expect("valid search request").cost(),
            dijkstra.as_ref().expect("valid search request").cost()
        );
    }

    #[test]
    fn stops_at_goal_inside_a_straight_corridor() {
        let grid = Grid::new(8, 1).expect("grid dimensions are valid");
        let jps = JumpPointSearch;
        let result = jps.search(
            &grid,
            SearchRequest::new(Point::new(0, 0), Point::new(4, 0)),
        );

        assert!(result.as_ref().expect("valid search request").is_found());
        assert_eq!(
            result.as_ref().expect("valid search request").cost(),
            Some(4)
        );
        assert_eq!(
            result
                .as_ref()
                .expect("valid search request")
                .stats()
                .visited_nodes,
            2
        );
        let path = result
            .as_ref()
            .expect("valid search request")
            .path()
            .expect("path should exist");
        assert_eq!(path.len(), 5);
        assert_eq!(path.goal(), Point::new(4, 0));
    }

    #[test]
    fn finds_a_shortest_path_inside_an_open_room() {
        let grid = Grid::new(5, 5).expect("grid dimensions are valid");
        let jps = JumpPointSearch;
        let result = jps.search(
            &grid,
            SearchRequest::new(Point::new(0, 0), Point::new(2, 2)),
        );

        assert!(result.as_ref().expect("valid search request").is_found());
        assert_eq!(
            result.as_ref().expect("valid search request").cost(),
            Some(4)
        );
        let path = result
            .as_ref()
            .expect("valid search request")
            .path()
            .expect("path should exist");
        assert_eq!(path.start(), Point::new(0, 0));
        assert_eq!(path.goal(), Point::new(2, 2));
    }

    #[test]
    fn turns_at_a_t_junction_when_goal_leaves_the_corridor() {
        let mut grid = Grid::new(5, 3).expect("grid dimensions are valid");
        for y in 0..3 {
            for x in 0..5 {
                if y != 1 && x != 2 {
                    grid.set_cell(Point::new(x, y), Cell::Blocked)
                        .expect("valid grid edit");
                }
            }
        }

        let jps = JumpPointSearch;
        let result = jps.search(
            &grid,
            SearchRequest::new(Point::new(0, 1), Point::new(2, 0)),
        );

        assert!(result.as_ref().expect("valid search request").is_found());
        assert_eq!(
            result.as_ref().expect("valid search request").cost(),
            Some(3)
        );
        let path = result
            .as_ref()
            .expect("valid search request")
            .path()
            .expect("path should exist");
        assert!(path.steps().contains(&Point::new(2, 1)));
        assert_eq!(path.goal(), Point::new(2, 0));
    }

    #[test]
    fn turns_at_an_elbow_corridor() {
        let mut grid = Grid::new(5, 5).expect("grid dimensions are valid");
        for y in 0..5 {
            for x in 0..5 {
                if x != 0 && y != 4 {
                    grid.set_cell(Point::new(x, y), Cell::Blocked)
                        .expect("valid grid edit");
                }
            }
        }

        let jps = JumpPointSearch;
        let result = jps.search(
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
        assert!(path.steps().contains(&Point::new(0, 4)));
    }

    #[test]
    fn inspection_counts_the_start_before_the_first_expansion_limit() {
        use crate::{BudgetExhausted, GridSearchError, SearchBudget};

        let grid = Grid::new(8, 1).unwrap();
        let request = SearchRequest::new(Point::new(0, 0), Point::new(7, 0))
            .with_budget(SearchBudget::max_expansions(1));
        let inspection = JumpPointSearch.inspect(&grid, request);
        assert_eq!(inspection.result, JumpPointSearch.search(&grid, request));
        assert_eq!(
            inspection.result.unwrap_err(),
            GridSearchError::BudgetExhausted(BudgetExhausted::Expansions {
                limit: 1,
                expansions: 1,
            })
        );
        assert_eq!(inspection.diagnostics.frontier_pushes, 1);
        assert_eq!(inspection.diagnostics.frontier_pops, 1);
        assert_eq!(inspection.diagnostics.scan_attempts, 0);
    }

    #[test]
    fn inspection_counts_reverse_rays_that_cross_the_start() {
        let grid = Grid::try_from_rows(["..9..", "####.", "####."]).unwrap();
        let request = SearchRequest::new(Point::new(1, 0), Point::new(4, 2));
        let result = JumpPointSearch.search(&grid, request).unwrap();
        let inspection = JumpPointSearch.inspect(&grid, request);

        // The cheap dead end is expanded before the elbow. Both backward
        // scans cross the start and reach the other end of the top row.
        assert_eq!(result.cost(), Some(13));
        assert_eq!(result.stats().visited_nodes, 4);
        assert_eq!(inspection.result.unwrap(), result);
        assert_eq!(inspection.diagnostics.scan_attempts, 12);
        assert_eq!(inspection.diagnostics.total_jump_length, 14);
    }

    #[test]
    fn packed_searches_match_the_full_width_search() {
        // Unit costs, near and distant estimates, then costs too large for 32-bit states.
        for tolls in [
            [1, 1, 1],
            [1, 2, 9],
            [1, 1, 300],
            [1, 3, 1 << 24],
            [1 << 25; 3],
        ] {
            let mut random = 1usize;
            let mut below = |limit: usize| {
                random = random.wrapping_mul(1_103_515_245).wrapping_add(12_345) & 0x7fff_ffff;
                (random >> 12) % limit
            };
            for (width, height) in [(13, 11), (24, 6), (6, 24), (90, 1), (1, 90)] {
                for walls in [0, 20, 45] {
                    let mut grid = Grid::new(width, height).unwrap();
                    for index in 0..grid.cell_count() {
                        let point = grid.point_from_index(index);
                        grid.set_traversal_cost(point, tolls[below(3)]).unwrap();
                        if width.min(height) > 1 && below(100) < walls {
                            grid.set_cell(point, Cell::Blocked).unwrap();
                        }
                    }
                    for _ in 0..12 {
                        let mut point = || Point::new(below(width), below(height));
                        let request = SearchRequest::new(point(), point());
                        // Steps, cost and visits depend on every tie.
                        assert_eq!(
                            JumpPointSearch.search(&grid, request),
                            JumpPointSearch.inspect(&grid, request).result,
                            "{request:?} on {grid:?}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn inspection_tracks_branch_and_jump_length_metrics() {
        let mut grid = Grid::new(8, 1).expect("grid dimensions are valid");
        grid.set_traversal_cost(Point::new(3, 0), 5).unwrap();

        let inspection = JumpPointSearch.inspect(
            &grid,
            SearchRequest::new(Point::new(0, 0), Point::new(7, 0)),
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
            Some(11)
        );
        assert_eq!(inspection.diagnostics.frontier_pushes, 2);
        assert_eq!(inspection.diagnostics.frontier_pops, 2);
        assert_eq!(inspection.diagnostics.successful_scans, 1);
        assert_eq!(inspection.diagnostics.goal_stops, 1);
        assert_eq!(inspection.diagnostics.jump_length_5_plus_stops, 1);
        assert_eq!(inspection.diagnostics.total_jump_length, 7);
        assert_eq!(inspection.diagnostics.max_jump_length, 7);
    }

    #[test]
    fn classifies_open_room_cells_as_branches() {
        let grid = Grid::new(3, 3).expect("grid dimensions are valid");

        assert_eq!(
            classify_point_kind(&grid, Point::new(1, 1)),
            PointKind::Branch
        );
    }
}
