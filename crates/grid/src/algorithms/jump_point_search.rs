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
        Direction, PointKind, classify_point_kind, manhattan_distance, reconstruct_jump_path,
        reconstruct_jump_path_by, step,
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
    // fits `u32` and the estimate fits its heap key, `search_fast` needs no
    // overflow checks. Inspection and all other grids use the full-width tables.
    if !TRACK_DIAGNOSTICS
        && count <= u32::MAX as usize
        && let Some(max_g) = (count as u64).checked_mul(grid.max_assigned_cost() as u64)
        && max_g < (u32::MAX as u64)
        && (max_g + (grid.width() + grid.height()) as u64) < (max_compact_estimate as u64)
    {
        let result = if grid.is_unit_cost() {
            search_fast::<true>(
                grid,
                request,
                start_index,
                goal_index,
                initial_heuristic,
                check_at,
                cell_bits,
            )
        } else {
            search_fast::<false>(
                grid,
                request,
                start_index,
                goal_index,
                initial_heuristic,
                check_at,
                cell_bits,
            )
        };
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

/// Online JPS with `u32` costs and parents and one `u64` heap. Keys hold the
/// estimate, heuristic and cell index from high to low bits, the last two in
/// `cell_bits` each, so ties break as in the full-width search.
///
/// The caller must prove that every cost and estimate fits.
fn search_fast<const UNIT_COST: bool>(
    grid: &Grid,
    request: SearchRequest,
    start_index: usize,
    goal_index: usize,
    initial_heuristic: usize,
    check_at: usize,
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
    // of any `u32` index. Zero selects ordinary arithmetic.
    let recip = if width >= 2 && width <= u32::MAX as usize {
        (1u128 << 64).div_ceil(width as u128) as u64
    } else {
        0
    };

    let mut heap: BinaryHeap<Reverse<u64>> = BinaryHeap::new();
    // The preferred slot holds the next pop outside the heap, unless `pref_idx`
    // is `usize::MAX`. A stop that keeps the estimate and is no farther from the
    // goal than the popped cell outranks every heap entry. Two such stops rank
    // by heuristic, then index.
    let mut pref_idx = start_index;
    let mut pref_g = 0usize;
    let mut pref_h = initial_heuristic;
    let mut pref_f = initial_heuristic;

    // `(best_cost, parent)` per cell. Every jump has positive weight, so cost zero
    // means unseen for all cells except the start.
    let mut states = vec![(0u32, 0u32); grid.cell_count()];
    let mut visited_nodes = 0usize;
    let watch = crate::search::BudgetWatch::start(request.budget);

    loop {
        let (idx, g, h, f) = if pref_idx != usize::MAX {
            let entry = (pref_idx, pref_g, pref_h, pref_f);
            pref_idx = usize::MAX;
            entry
        } else if let Some(Reverse(key)) = heap.pop() {
            let idx = (key & mask) as usize;
            let h = ((key >> shift1) & mask) as usize;
            let f = (key >> shift2) as usize;
            (idx, f - h, h, f)
        } else {
            break;
        };

        let (best_cost, parent_u32) = states[idx];
        if best_cost as usize != g {
            continue;
        }

        visited_nodes += 1;
        if idx == goal_index {
            break;
        }

        if visited_nodes >= check_at
            && let Err(reason) = watch.check(visited_nodes)
        {
            return Err(crate::search::budget_error(reason));
        }

        // Skip the ray back to the parent, as `search_impl` explains. Indices in
        // one row differ by less than `width`, which gives the ray's axis.
        let skip_dir = if idx == start_index {
            usize::MAX
        } else {
            let parent = parent_u32 as usize;
            let horizontal = parent.abs_diff(idx) < width;
            match (parent < idx, horizontal) {
                (true, true) => 0,   // Left
                (false, true) => 1,  // Right
                (true, false) => 2,  // Up
                (false, false) => 3, // Down
            }
        };

        let (x, y) = if recip != 0 {
            let y = ((u128::from(idx as u32) * u128::from(recip)) >> 64) as usize;
            (idx - y * width, y)
        } else if width == 1 {
            (0, idx)
        } else {
            (idx % width, idx / width)
        };

        // Each entry is `(index, x, y, weight)`. The scans stop where
        // `jump_in_direction` does: at the goal, a side exit or a dead end.
        let mut stops = [(0usize, 0usize, 0usize, 0usize); 4];
        let mut stop_count = 0usize;

        let has_up = y > 0;
        let has_down = y + 1 < height;
        let has_left = x > 0;
        let has_right = x + 1 < width;

        // Direction::Left (slot 0)
        if skip_dir != 0 && has_left {
            let mut nidx = idx;
            let mut nx = x;
            let mut weight = 0usize;
            while nx > 0 && cells[nidx - 1] == Cell::Open {
                nidx -= 1;
                nx -= 1;
                if !UNIT_COST {
                    weight += costs[nidx];
                }
                if nidx == goal_index
                    || (has_up && cells[nidx - width] == Cell::Open)
                    || (has_down && cells[nidx + width] == Cell::Open)
                {
                    break;
                }
            }
            if nidx != idx {
                let w = if UNIT_COST { x - nx } else { weight };
                stops[stop_count] = (nidx, nx, y, w);
                stop_count += 1;
            }
        }

        // Direction::Right (slot 1)
        if skip_dir != 1 && has_right {
            let mut nidx = idx;
            let mut nx = x;
            let mut weight = 0usize;
            while nx + 1 < width && cells[nidx + 1] == Cell::Open {
                nidx += 1;
                nx += 1;
                if !UNIT_COST {
                    weight += costs[nidx];
                }
                if nidx == goal_index
                    || (has_up && cells[nidx - width] == Cell::Open)
                    || (has_down && cells[nidx + width] == Cell::Open)
                {
                    break;
                }
            }
            if nidx != idx {
                let w = if UNIT_COST { nx - x } else { weight };
                stops[stop_count] = (nidx, nx, y, w);
                stop_count += 1;
            }
        }

        // Direction::Up (slot 2)
        if skip_dir != 2 && has_up {
            let mut nidx = idx;
            let mut ny = y;
            let mut weight = 0usize;
            while ny > 0 && cells[nidx - width] == Cell::Open {
                nidx -= width;
                ny -= 1;
                if !UNIT_COST {
                    weight += costs[nidx];
                }
                if nidx == goal_index
                    || (has_left && cells[nidx - 1] == Cell::Open)
                    || (has_right && cells[nidx + 1] == Cell::Open)
                {
                    break;
                }
            }
            if nidx != idx {
                let w = if UNIT_COST { y - ny } else { weight };
                stops[stop_count] = (nidx, x, ny, w);
                stop_count += 1;
            }
        }

        // Direction::Down (slot 3)
        if skip_dir != 3 && has_down {
            let mut nidx = idx;
            let mut ny = y;
            let mut weight = 0usize;
            while ny + 1 < height && cells[nidx + width] == Cell::Open {
                nidx += width;
                ny += 1;
                if !UNIT_COST {
                    weight += costs[nidx];
                }
                if nidx == goal_index
                    || (has_left && cells[nidx - 1] == Cell::Open)
                    || (has_right && cells[nidx + 1] == Cell::Open)
                {
                    break;
                }
            }
            if nidx != idx {
                let w = if UNIT_COST { ny - y } else { weight };
                stops[stop_count] = (nidx, x, ny, w);
                stop_count += 1;
            }
        }

        for &(target_index, tx, ty, edge_weight) in &stops[..stop_count] {
            let next_g = g + edge_weight;
            let best = states[target_index].0 as usize;
            if target_index == start_index || (best != 0 && next_g >= best) {
                continue;
            }
            states[target_index] = (next_g as u32, idx as u32);
            let next_h = tx.abs_diff(goal_x) + ty.abs_diff(goal_y);
            let next_f = next_g + next_h;
            let push_key = if next_f == f && next_h <= h {
                if pref_idx == usize::MAX {
                    pref_idx = target_index;
                    pref_g = next_g;
                    pref_h = next_h;
                    pref_f = next_f;
                    continue;
                } else if (next_h, target_index) < (pref_h, pref_idx) {
                    let old_key =
                        ((pref_f as u64) << shift2) | ((pref_h as u64) << shift1) | pref_idx as u64;
                    pref_idx = target_index;
                    pref_g = next_g;
                    pref_h = next_h;
                    pref_f = next_f;
                    old_key
                } else {
                    ((next_f as u64) << shift2) | ((next_h as u64) << shift1) | target_index as u64
                }
            } else {
                ((next_f as u64) << shift2) | ((next_h as u64) << shift1) | target_index as u64
            };
            heap.push(Reverse(push_key));
        }
    }

    let goal_cost = states[goal_index].0 as usize;
    if goal_cost != 0 {
        crate::search::found(
            reconstruct_jump_path_by(
                grid,
                |i| states[i].1 as usize,
                start_index,
                goal_index,
                goal_cost,
            ),
            visited_nodes,
        )
    } else {
        crate::search::not_found(visited_nodes)
    }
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
