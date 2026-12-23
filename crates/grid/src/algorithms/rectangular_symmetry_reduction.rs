//! Static-grid [`Pathfinder`]: Rectangular Symmetry Reduction (RSR).
//!
//! Each search builds a transient room decomposition, only as far down the grid as
//! it needs. It searches perimeter and macro edges, and materializes a concrete path
//! with the standard invalid/found/no-path outcome. Its final cost sums per-cell
//! [`traversal_cost`](crate::Grid::traversal_cost) over path steps. Prefer
//! [`super::astar::AStar`] as the general default; use RSR only when the grid’s
//! rectangular free space is the relevant structure.

use std::{cmp::Reverse, collections::BinaryHeap};

use super::{
    UNSEEN,
    bfs::check_first_expansion,
    dijkstra::{Dijkstra, first_budget_check},
    jps_cardinal::manhattan_distance,
    theta_star::FastDiv,
};
use crate::{
    grid::{Cell, Grid},
    path::Path,
    point::Point,
    search::{Pathfinder, SearchRequest, SearchResult},
};

const UNSEEN_U32: u32 = u32::MAX;

/// Searches room perimeters and shortcuts across rectangular open space.
///
/// Each query builds its own rooms. A fully open grid counts as one room. Within
/// one room, a direct path costs one visit unless its entry costs exceed its hop
/// count, in which case the query restarts with [`Dijkstra`]. Across rooms, the
/// search ranks paths by hops and charges cell costs only on the returned path,
/// saturating at `usize::MAX`. Use [`Dijkstra`] or
/// [`super::astar::AStar`] when you need the cheapest weighted route.
#[derive(Debug, Default, Clone, Copy)]
pub struct RectangularSymmetryReduction;

impl Pathfinder for RectangularSymmetryReduction {
    fn name(&self) -> &'static str {
        "rectangular-symmetry-reduction"
    }

    fn search(&self, grid: &Grid, request: SearchRequest) -> SearchResult {
        crate::search::validate_request(grid, request)?;
        let Some(start_index) = grid.index_of(request.start) else {
            return crate::search::not_found(0);
        };
        let Some(goal_index) = grid.index_of(request.goal) else {
            return crate::search::not_found(0);
        };

        if !grid.is_walkable(request.start) || !grid.is_walkable(request.goal) {
            return crate::search::not_found(0);
        }

        if !grid.is_reachable(request.start, request.goal) {
            return crate::search::not_found(0);
        }

        if request.start == request.goal {
            return crate::search::found(
                Path::from_steps(vec![request.start]).expect("path contains at least one point"),
                1,
            );
        }

        let estimate = manhattan_distance(request.start, request.goal);
        if grid.is_all_open() {
            let path = room_path(grid, request.goal, estimate, [request.start]);
            if path.cost() > estimate {
                return Dijkstra.search(grid, request);
            }
            return crate::search::found(path, 1);
        }

        // Room codes stay below four times the cell count, so smaller grids
        // can store them, their indices and their costs in 32 bits.
        if grid.cell_count() <= (u32::MAX as usize) / 4 {
            search_rooms::<u32>(
                grid,
                request,
                start_index,
                goal_index,
                estimate,
                run_search_fast,
            )
        } else {
            search_rooms::<usize>(
                grid,
                request,
                start_index,
                goal_index,
                estimate,
                run_search_wide,
            )
        }
    }
}

type RoomSearch<I> =
    fn(&Grid, SearchRequest, &mut RoomDecomposition<I>, usize, SearchGoal, usize) -> SearchResult;

fn search_rooms<I: RoomCode>(
    grid: &Grid,
    request: SearchRequest,
    start_index: usize,
    goal_index: usize,
    estimate: usize,
    search_across: RoomSearch<I>,
) -> SearchResult {
    let mut decomposition = RoomDecomposition::<I>::new(grid);
    decomposition.decompose_through(grid, request.start.y.max(request.goal.y));
    let goal_room_id = decomposition.room_id(goal_index);

    if decomposition.room_id(start_index) == goal_room_id {
        let path = room_path(grid, request.goal, estimate, [request.start]);
        if path.cost() > estimate {
            return Dijkstra.search(grid, request);
        }
        return crate::search::found(path, 1);
    }

    check_first_expansion(request.budget)?;
    let goal = SearchGoal {
        point: request.goal,
        index: goal_index,
        interior_room: (!decomposition.is_perimeter(goal_index)).then_some(goal_room_id),
    };
    search_across(
        grid,
        request,
        &mut decomposition,
        start_index,
        goal,
        estimate,
    )
}

/// `run_search_wide` with `u32` storage, inlined successors and buckets in place
/// of most heap traffic. It expands cells in the same (estimate, cost, index)
/// order, where cost counts hops.
///
/// `current` holds one (estimate, cost) layer and `next` the cells one hop later.
/// At the same estimate, `same_f_ring` takes costs up to 63 hops ahead, one cost
/// per slot, and `same_f_overflow` the rest. A move and the distance it covers
/// share parity, so estimates rise in steps of two. `later_by_df` therefore
/// buckets them by half their excess over `base_f`, up to 63 buckets ahead, and
/// `later_overflow` takes the rest. Packed entries are `cost << 32 | index`.
fn run_search_fast(
    grid: &Grid,
    request: SearchRequest,
    decomposition: &mut RoomDecomposition<u32>,
    start_index: usize,
    goal: SearchGoal,
    base_f: usize,
) -> SearchResult {
    let width = grid.width();
    let height = grid.height();
    let cell_count = grid.cell_count();
    let fast_div = FastDiv::new(width);
    let check_at = first_budget_check(request.budget);
    let watch = crate::search::BudgetWatch::start(request.budget);
    let gx = goal.point.x;
    let gy = goal.point.y;
    let goal_index = goal.index;

    let mut estimate = base_f;
    let mut cur_df = 0usize;
    let mut cost = 0usize;
    let mut current: Vec<u32> = vec![start_index as u32];
    let mut next: Vec<u32> = Vec::new();
    let mut same_f_ring: [Vec<u32>; 64] = std::array::from_fn(|_| Vec::new());
    let mut ring_mask = 0u64;
    let mut same_f_overflow: BinaryHeap<Reverse<u64>> = BinaryHeap::new();
    let mut later_by_df: [Vec<u64>; 64] = std::array::from_fn(|_| Vec::new());
    let mut later_mask = 0u64;
    let mut later_overflow = Deferred::new(cell_count);
    // `[!cost, parent]` per cell. The complement makes an untouched zero mean an
    // unseen cell with cost `u32::MAX`.
    let mut state = vec![[0u32; 2]; cell_count];
    state[start_index] = [!0u32, UNSEEN_U32];
    let mut visited_nodes = 0usize;

    'search: loop {
        next.clear();
        for &index_u32 in &current {
            let index = index_u32 as usize;
            let [inv_cost, parent_u32] = state[index];
            if cost != (!inv_cost) as usize {
                continue;
            }

            visited_nodes += 1;
            if index == goal_index {
                break 'search;
            }

            if visited_nodes >= check_at {
                watch
                    .check(visited_nodes)
                    .map_err(crate::search::budget_error)?;
            }

            let (cy, cx) = fast_div.div_rem(index);
            // A missing room code reads as a wall or interior, so the row below
            // must be decomposed before this cell looks at its neighbors.
            let need_y = (cy + 1).min(height - 1);
            if decomposition.decomposed_rows <= need_y {
                decomposition.decompose_through(grid, need_y);
            }

            let raw = decomposition.room_by_index[index];
            if raw == 0 {
                let room_id = decomposition.room_id(index);
                let current_pt = Point::new(cx, cy);
                for target in decomposition.rooms[room_id].connections(current_pt) {
                    let target_index = target.y * width + target.x;
                    let edge_cost = manhattan_distance(current_pt, target);
                    let next_cost = cost + edge_cost;
                    if next_cost >= (!state[target_index][0]) as usize {
                        continue;
                    }
                    state[target_index] = [!(next_cost as u32), index_u32];
                    let est = next_cost + manhattan_distance(target, goal.point);
                    if est == estimate {
                        let delta = edge_cost;
                        if delta == 1 {
                            next.push(target_index as u32);
                        } else if delta < 64 {
                            let slot = next_cost & 63;
                            same_f_ring[slot].push(target_index as u32);
                            ring_mask |= 1u64 << slot;
                        } else {
                            same_f_overflow
                                .push(Reverse(((next_cost as u64) << 32) | target_index as u64));
                        }
                    } else {
                        let df_delta = (est - estimate) >> 1;
                        if df_delta < 64 {
                            let slot = (cur_df + df_delta) & 63;
                            later_by_df[slot]
                                .push(((next_cost as u64) << 32) | target_index as u64);
                            later_mask |= 1u64 << slot;
                        } else {
                            later_overflow.push(est, next_cost, target_index);
                        }
                    }
                }
                continue;
            }

            // Cardinal perimeter neighbors: edge_cost == 1, so est is either
            // `estimate` (step toward goal) or `estimate + 2` (step away).
            let next_unit_cost = cost + 1;
            let next_unit_inv = !(next_unit_cost as u32);
            let detour_slot = (cur_df + 1) & 63;
            let detour_bit = 1u64 << detour_slot;
            let detour_hi = (next_unit_cost as u64) << 32;
            let room_by_index = decomposition.room_by_index.as_slice();

            macro_rules! relax_cardinal {
                ($target_idx:expr, $same_f:expr) => {{
                    let target_index = $target_idx;
                    if room_by_index[target_index] != 0
                        && next_unit_cost < (!state[target_index][0]) as usize
                    {
                        state[target_index] = [next_unit_inv, index_u32];
                        if $same_f {
                            next.push(target_index as u32);
                        } else {
                            later_by_df[detour_slot].push(detour_hi | target_index as u64);
                            later_mask |= detour_bit;
                        }
                    }
                }};
            }

            if cx > 0 {
                relax_cardinal!(index - 1, cx > gx);
            }
            if cx + 1 < width {
                relax_cardinal!(index + 1, cx < gx);
            }
            if cy > 0 {
                relax_cardinal!(index - width, cy > gy);
            }
            if cy + 1 < height {
                relax_cardinal!(index + width, cy < gy);
            }

            let room_id = raw as usize - 1;
            let Some(room) = decomposition.rooms.get(room_id) else {
                continue;
            };

            // Cross a room only from its first node, as `for_each_successor` explains.
            let enter_room = parent_u32 == UNSEEN_U32 || {
                let p_raw = room_by_index[parent_u32 as usize];
                if p_raw != 0 {
                    p_raw != raw
                } else {
                    decomposition.room_id(parent_u32 as usize) != room_id
                }
            };

            if enter_room {
                macro_rules! relax_macro {
                    ($target_idx:expr, $edge_cost:expr, $h:expr) => {{
                        let target_index = $target_idx;
                        let edge_cost = $edge_cost;
                        let next_cost = cost + edge_cost;
                        if next_cost < (!state[target_index][0]) as usize {
                            state[target_index] = [!(next_cost as u32), index_u32];
                            let est = next_cost + $h;
                            if est == estimate {
                                if edge_cost == 1 {
                                    next.push(target_index as u32);
                                } else if edge_cost < 64 {
                                    let slot = next_cost & 63;
                                    same_f_ring[slot].push(target_index as u32);
                                    ring_mask |= 1u64 << slot;
                                } else {
                                    same_f_overflow.push(Reverse(
                                        ((next_cost as u64) << 32) | target_index as u64,
                                    ));
                                }
                            } else {
                                let df_delta = (est - estimate) >> 1;
                                if df_delta < 64 {
                                    let slot = (cur_df + df_delta) & 63;
                                    later_by_df[slot]
                                        .push(((next_cost as u64) << 32) | target_index as u64);
                                    later_mask |= 1u64 << slot;
                                } else {
                                    later_overflow.push(est, next_cost, target_index);
                                }
                            }
                        }
                    }};
                }

                let opposite_x = if cx == room.x1 {
                    Some(room.x2)
                } else if cx == room.x2 {
                    Some(room.x1)
                } else {
                    None
                };
                if let Some(ox) = opposite_x {
                    let base_dx = room.x2 - room.x1;
                    let goal_dx = ox.abs_diff(gx);
                    let mut idx = room.y1 * width + ox;
                    for y in room.y1..=room.y2 {
                        relax_macro!(idx, base_dx + cy.abs_diff(y), goal_dx + y.abs_diff(gy));
                        idx += width;
                    }
                }
                let opposite_y = if cy == room.y1 {
                    Some(room.y2)
                } else if cy == room.y2 {
                    Some(room.y1)
                } else {
                    None
                };
                if let Some(oy) = opposite_y {
                    let base_dy = room.y2 - room.y1;
                    let goal_dy = oy.abs_diff(gy);
                    let row_base = oy * width;
                    for x in room.x1..=room.x2 {
                        if Some(x) != opposite_x {
                            relax_macro!(
                                row_base + x,
                                base_dy + cx.abs_diff(x),
                                x.abs_diff(gx) + goal_dy
                            );
                        }
                    }
                }
            }

            if goal.interior_room == Some(room_id) && (cx == gx || cy == gy) {
                let edge_cost = cx.abs_diff(gx) + cy.abs_diff(gy);
                let next_cost = cost + edge_cost;
                if next_cost < (!state[goal_index][0]) as usize {
                    state[goal_index] = [!(next_cost as u32), index_u32];
                    let est = next_cost;
                    if est == estimate {
                        if edge_cost == 1 {
                            next.push(goal_index as u32);
                        } else if edge_cost < 64 {
                            let slot = next_cost & 63;
                            same_f_ring[slot].push(goal_index as u32);
                            ring_mask |= 1u64 << slot;
                        } else {
                            same_f_overflow
                                .push(Reverse(((next_cost as u64) << 32) | goal_index as u64));
                        }
                    } else {
                        let df_delta = (est - estimate) >> 1;
                        if df_delta < 64 {
                            let slot = (cur_df + df_delta) & 63;
                            later_by_df[slot].push(((next_cost as u64) << 32) | goal_index as u64);
                            later_mask |= 1u64 << slot;
                        } else {
                            later_overflow.push(est, next_cost, goal_index);
                        }
                    }
                }
            }
        }

        // Merge every source of the next layer, `cost + 1` at this estimate, then
        // sort it by index to break ties.
        let next_cost = cost + 1;
        let next_slot = next_cost & 63;
        if (ring_mask & (1u64 << next_slot)) != 0 {
            ring_mask &= !(1u64 << next_slot);
            if next.is_empty() {
                std::mem::swap(&mut next, &mut same_f_ring[next_slot]);
            } else {
                next.append(&mut same_f_ring[next_slot]);
            }
        }
        while let Some(&Reverse(packed)) = same_f_overflow.peek()
            && (packed >> 32) as usize == next_cost
        {
            next.push(packed as u32);
            same_f_overflow.pop();
        }
        if !next.is_empty() {
            cost = next_cost;
            next.sort_unstable();
            std::mem::swap(&mut current, &mut next);
            continue;
        }

        // That layer is empty. Jump to the lowest queued cost at this estimate.
        let ring_next_cost = if ring_mask != 0 {
            let rot = ring_mask.rotate_right(next_slot as u32);
            Some(next_cost + rot.trailing_zeros() as usize)
        } else {
            None
        };
        let ov_next_cost = same_f_overflow.peek().map(|&Reverse(p)| (p >> 32) as usize);
        if let Some(nc) = match (ring_next_cost, ov_next_cost) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        } {
            cost = nc;
            if ring_next_cost == Some(nc) {
                let slot = nc & 63;
                ring_mask &= !(1u64 << slot);
                std::mem::swap(&mut next, &mut same_f_ring[slot]);
            }
            while let Some(&Reverse(packed)) = same_f_overflow.peek()
                && (packed >> 32) as usize == nc
            {
                next.push(packed as u32);
                same_f_overflow.pop();
            }
            next.sort_unstable();
            std::mem::swap(&mut current, &mut next);
            continue;
        }

        // This estimate has no cells left. Raise it and spread the cells of the new
        // one over `next`, the ring and the overflow heap. Dropping stale bucket
        // entries first keeps them from setting the starting cost.
        loop {
            let bucket_df = if later_mask != 0 {
                let rot = later_mask.rotate_right(((cur_df + 1) & 63) as u32);
                Some(cur_df + 1 + rot.trailing_zeros() as usize)
            } else {
                None
            };
            let bucket_est = bucket_df.map(|df| base_f + (df << 1));
            let ov_layer = later_overflow.first_layer();
            let ov_est = ov_layer.map(|(e, _)| e);

            let Some(new_est) = (match (bucket_est, ov_est) {
                (Some(a), Some(b)) => Some(a.min(b)),
                (a, b) => a.or(b),
            }) else {
                break 'search;
            };

            let new_df = (new_est - base_f) >> 1;
            let mut min_cost = usize::MAX;
            let mut bucket = Vec::new();
            let took_bucket = bucket_est == Some(new_est);
            if took_bucket {
                let slot = new_df & 63;
                later_mask &= !(1u64 << slot);
                std::mem::swap(&mut bucket, &mut later_by_df[slot]);
                let mut write = 0;
                for i in 0..bucket.len() {
                    let packed = bucket[i];
                    let c = (packed >> 32) as usize;
                    let idx = packed as u32 as usize;
                    if c == (!state[idx][0]) as usize {
                        bucket[write] = packed;
                        write += 1;
                        if c < min_cost {
                            min_cost = c;
                        }
                    }
                }
                bucket.truncate(write);
            }
            if let Some((oe, oc)) = ov_layer
                && oe == new_est
                && oc < min_cost
            {
                min_cost = oc;
            }
            if min_cost == usize::MAX {
                if took_bucket {
                    std::mem::swap(&mut bucket, &mut later_by_df[new_df & 63]);
                }
                cur_df = new_df;
                continue;
            }

            estimate = new_est;
            cur_df = new_df;
            cost = min_cost;

            for &packed in &bucket {
                let c = (packed >> 32) as usize;
                let idx = packed as u32;
                let delta = c - min_cost;
                if delta == 0 {
                    next.push(idx);
                } else if delta < 64 {
                    let slot = c & 63;
                    same_f_ring[slot].push(idx);
                    ring_mask |= 1u64 << slot;
                } else {
                    same_f_overflow.push(Reverse(packed));
                }
            }
            bucket.clear();
            if took_bucket {
                std::mem::swap(&mut bucket, &mut later_by_df[new_df & 63]);
            }

            while let Some((oe, oc)) = later_overflow.first_layer()
                && oe == new_est
            {
                let mut tmp = Vec::new();
                later_overflow.drain_layer(oe, oc, &mut tmp);
                for idx in tmp {
                    if oc != (!state[idx][0]) as usize {
                        continue;
                    }
                    let delta = oc - min_cost;
                    if delta == 0 {
                        next.push(idx as u32);
                    } else if delta < 64 {
                        let slot = oc & 63;
                        same_f_ring[slot].push(idx as u32);
                        ring_mask |= 1u64 << slot;
                    } else {
                        same_f_overflow.push(Reverse(((oc as u64) << 32) | idx as u64));
                    }
                }
            }

            if next.is_empty() {
                let ring_next_cost = if ring_mask != 0 {
                    let rot = ring_mask.rotate_right(((cost + 1) & 63) as u32);
                    Some(cost + 1 + rot.trailing_zeros() as usize)
                } else {
                    None
                };
                let ov_next_cost = same_f_overflow.peek().map(|&Reverse(p)| (p >> 32) as usize);
                if let Some(nc) = match (ring_next_cost, ov_next_cost) {
                    (Some(a), Some(b)) => Some(a.min(b)),
                    (a, b) => a.or(b),
                } {
                    cost = nc;
                    if ring_next_cost == Some(nc) {
                        let slot = nc & 63;
                        ring_mask &= !(1u64 << slot);
                        std::mem::swap(&mut next, &mut same_f_ring[slot]);
                    }
                    while let Some(&Reverse(packed)) = same_f_overflow.peek()
                        && (packed >> 32) as usize == nc
                    {
                        next.push(packed as u32);
                        same_f_overflow.pop();
                    }
                } else {
                    continue;
                }
            }

            next.sort_unstable();
            std::mem::swap(&mut current, &mut next);
            break;
        }
    }

    if state[goal_index][0] == 0 {
        return crate::search::not_found(visited_nodes);
    }

    let ancestors = std::iter::successors(Some(goal_index), |&index| {
        let parent = state[index][1];
        (parent != UNSEEN_U32).then_some(parent as usize)
    })
    .skip(1)
    .map(|index| {
        let (y, x) = fast_div.div_rem(index);
        Point::new(x, y)
    });
    crate::search::found(
        room_path(grid, request.goal, cost, ancestors),
        visited_nodes,
    )
}

/// Layered A* over room perimeters and macro edges, for grids whose room codes
/// may not fit `u32`. Each layer shares one estimate and one hop cost.
fn run_search_wide(
    grid: &Grid,
    request: SearchRequest,
    decomposition: &mut RoomDecomposition<usize>,
    start_index: usize,
    goal: SearchGoal,
    mut estimate: usize,
) -> SearchResult {
    let check_at = first_budget_check(request.budget);
    let goal_index = goal.index;
    let mut cost = 0;
    let mut current = vec![start_index];
    let mut next = Vec::new();
    let mut later = Deferred::new(grid.cell_count());
    // Complement the hop counts so an untouched zero means usize::MAX.
    // Both tables can share one zeroed allocation, even on a short search.
    let mut records = vec![0usize; 2 * grid.cell_count()];
    let (inverse_costs, parents) = records.split_at_mut(grid.cell_count());
    let mut visited_nodes = 0;
    let watch = crate::search::BudgetWatch::start(request.budget);

    inverse_costs[start_index] = !cost;
    parents[start_index] = UNSEEN;

    'search: loop {
        next.clear();
        for &index in &current {
            if cost != !inverse_costs[index] {
                continue;
            }

            visited_nodes += 1;
            if index == goal_index {
                break 'search;
            }

            if visited_nodes >= check_at {
                watch
                    .check(visited_nodes)
                    .map_err(crate::search::budget_error)?;
            }

            for_each_successor(
                grid,
                decomposition,
                index,
                parents[index],
                goal,
                |target_index, target, edge_cost| {
                    let next_cost = cost + edge_cost;
                    if next_cost >= !inverse_costs[target_index] {
                        return;
                    }

                    inverse_costs[target_index] = !next_cost;
                    parents[target_index] = index;

                    let estimated_total_cost = next_cost + manhattan_distance(target, request.goal);
                    if edge_cost == 1 && estimated_total_cost == estimate {
                        next.push(target_index);
                    } else {
                        later.push(estimated_total_cost, next_cost, target_index);
                    }
                },
            );
        }

        // Manhattan edges cannot decrease the estimate. A unit step that
        // preserves it belongs to the very next (estimate, cost) layer.
        let heap_only = next.is_empty();
        if heap_only {
            let Some(layer) = later.first_layer() else {
                break;
            };
            (estimate, cost) = layer;
        } else {
            cost += 1;
        }
        later.drain_layer(estimate, cost, &mut next);
        if !heap_only {
            next.sort_unstable();
        }
        std::mem::swap(&mut current, &mut next);
    }

    if inverse_costs[goal_index] == 0 {
        return crate::search::not_found(visited_nodes);
    }

    let ancestors = std::iter::successors(Some(goal_index), |&index| {
        let parent = parents[index];
        (parent != UNSEEN).then_some(parent)
    })
    .skip(1)
    .map(|index| grid.point_from_index(index));
    crate::search::found(
        room_path(grid, request.goal, cost, ancestors),
        visited_nodes,
    )
}

struct Deferred {
    compact: BinaryHeap<Reverse<u64>>,
    full: BinaryHeap<Reverse<(usize, usize, usize)>>,
    compact_limit: usize,
}

impl Deferred {
    // Rank by estimate, distance, then row-major cell. Distance never
    // exceeds the estimate, so one limit covers both 21-bit fields. Grids with
    // more than 2^22 cells use only the full-width heap.
    const COST_BITS: u32 = 21;
    const INDEX_BITS: u32 = u64::BITS - 2 * Self::COST_BITS;
    const COST_MASK: usize = (1 << Self::COST_BITS) - 1;
    const INDEX_MASK: usize = (1 << Self::INDEX_BITS) - 1;

    fn new(cells: usize) -> Self {
        Self {
            compact: BinaryHeap::new(),
            full: BinaryHeap::new(),
            compact_limit: if cells - 1 <= Self::INDEX_MASK {
                Self::COST_MASK
            } else {
                0
            },
        }
    }

    fn push(&mut self, estimate: usize, cost: usize, index: usize) {
        if estimate <= self.compact_limit {
            // A room crossing can enqueue an entire side. Reserve the first
            // batch lazily so straight corridors still need no heap storage.
            if self.compact.capacity() == 0 {
                self.compact.reserve(128);
            }
            let layer = ((estimate as u64) << Self::COST_BITS) | cost as u64;
            self.compact
                .push(Reverse((layer << Self::INDEX_BITS) | index as u64));
        } else {
            self.full.push(Reverse((estimate, cost, index)));
        }
    }

    fn first_layer(&self) -> Option<(usize, usize)> {
        // Every compact estimate precedes every full-width estimate.
        if let Some(&Reverse(rank)) = self.compact.peek() {
            let layer = rank >> Self::INDEX_BITS;
            Some((
                (layer >> Self::COST_BITS) as usize,
                layer as usize & Self::COST_MASK,
            ))
        } else {
            self.full
                .peek()
                .map(|&Reverse((estimate, cost, _))| (estimate, cost))
        }
    }

    fn drain_layer(&mut self, estimate: usize, cost: usize, next: &mut Vec<usize>) {
        if estimate <= self.compact_limit {
            let layer = ((estimate as u64) << Self::COST_BITS) | cost as u64;
            while let Some(&Reverse(rank)) = self.compact.peek()
                && rank >> Self::INDEX_BITS == layer
            {
                next.push(rank as usize & Self::INDEX_MASK);
                self.compact.pop();
            }
        } else {
            while let Some(&Reverse((total, distance, index))) = self.full.peek()
                && (total, distance) == (estimate, cost)
            {
                next.push(index);
                self.full.pop();
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SearchGoal {
    point: Point,
    index: usize,
    /// Room that has the goal off its perimeter. Only perimeter cells in the
    /// goal's row or column connect to such a goal.
    interior_room: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Room {
    x1: usize,
    y1: usize,
    x2: usize,
    y2: usize,
}

impl Room {
    fn connections(&self, point: Point) -> [Point; 4] {
        [
            Point::new(self.x1, point.y),
            Point::new(self.x2, point.y),
            Point::new(point.x, self.y1),
            Point::new(point.x, self.y2),
        ]
    }

    fn emit_macro_edges(
        &self,
        point: Point,
        stride: usize,
        mut f: impl FnMut(usize, Point, usize),
    ) {
        let opposite_x = if point.x == self.x1 {
            Some(self.x2)
        } else if point.x == self.x2 {
            Some(self.x1)
        } else {
            None
        };
        if let Some(x) = opposite_x {
            let base_dx = self.x2 - self.x1;
            let mut idx = self.y1 * stride + x;
            for y in self.y1..=self.y2 {
                f(idx, Point::new(x, y), base_dx + point.y.abs_diff(y));
                idx += stride;
            }
        }

        let y = if point.y == self.y1 {
            self.y2
        } else if point.y == self.y2 {
            self.y1
        } else {
            return;
        };
        let base_dy = self.y2 - self.y1;
        let row_base = y * stride;
        for x in self.x1..=self.x2 {
            // At a corner, the opposite column already emitted the diagonal corner.
            if Some(x) != opposite_x {
                f(
                    row_base + x,
                    Point::new(x, y),
                    base_dy + point.x.abs_diff(x),
                );
            }
        }
    }
}

/// Storage for `room_id + 1`, with zero meaning no code.
trait RoomCode: Copy + Default + PartialEq {
    fn encode(code: usize) -> Self;
    fn decode(self) -> usize;
}

impl RoomCode for u32 {
    #[inline(always)]
    fn encode(code: usize) -> Self {
        code as Self
    }

    #[inline(always)]
    fn decode(self) -> usize {
        self as usize
    }
}

impl RoomCode for usize {
    #[inline(always)]
    fn encode(code: usize) -> Self {
        code
    }

    #[inline(always)]
    fn decode(self) -> usize {
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct RoomDecomposition<I> {
    /// Rooms with an interior. Trivial rooms, at most two cells wide or high,
    /// exist only as IDs that lie past the end of this list.
    rooms: Vec<Room>,
    /// Room code of every perimeter cell. Zero covers walls, room interiors and
    /// cells that no room covers yet.
    room_by_index: Vec<I>,
    /// Rows above this one have all their open cells in a room.
    decomposed_rows: usize,
    trivial_stride: usize,
}

impl<I: RoomCode> RoomDecomposition<I> {
    fn new(grid: &Grid) -> Self {
        Self {
            rooms: Vec::new(),
            room_by_index: vec![I::default(); grid.cell_count()],
            decomposed_rows: 0,
            // A trivial room needs only a unique ID and its right edge for
            // skipping assigned runs. Encode its top-right corner in a second,
            // padded grid after all possible room indices. The power-of-two
            // stride lets a mask recover the right edge.
            trivial_stride: grid.width().next_power_of_two(),
        }
    }

    fn decompose_through(&mut self, grid: &Grid, target_y: usize) {
        if self.decomposed_rows > target_y {
            return;
        }
        let width_grid = grid.width();
        let height_grid = grid.height();
        let cells = grid.cells();
        let trivial_stride = self.trivial_stride;
        let trivial_mask = trivial_stride - 1;
        let limit = target_y.min(height_grid - 1);

        while self.decomposed_rows <= limit {
            let y = self.decomposed_rows;
            let row_start = y * width_grid;
            let mut x = 0;
            while x < width_grid {
                let assigned = self.room_by_index[row_start + x].decode();
                if assigned != 0 {
                    let id = assigned - 1;
                    let right = self.rooms.get(id).map_or(id & trivial_mask, |room| room.x2);
                    x = right + 1;
                    continue;
                }
                if cells[row_start + x] != Cell::Open {
                    x += 1;
                    continue;
                }

                let point = Point::new(x, y);
                let (width, height) = best_room_from(grid, &self.room_by_index, point);
                let x2 = x + width - 1;
                let y2 = y + height - 1;
                let room_id = if width <= 2 || height <= 2 {
                    (height_grid + y) * trivial_stride + x2
                } else {
                    let id = self.rooms.len();
                    self.rooms.push(Room {
                        x1: x,
                        y1: y,
                        x2,
                        y2,
                    });
                    id
                };
                let encoded = I::encode(room_id + 1);

                for yy in y..=y2 {
                    let left = yy * width_grid + x;
                    let right = left + width - 1;
                    // Both construction scans encounter the left edge before
                    // any interior cell. Only the perimeter needs room IDs.
                    let ids = &mut self.room_by_index[left..=right];
                    if yy == y || yy == y2 {
                        ids.fill(encoded);
                    } else {
                        ids[0] = encoded;
                        ids[width - 1] = encoded;
                    }
                }

                x += width;
            }
            self.decomposed_rows = y + 1;
        }
    }

    // All search nodes are walkable. Only an interior endpoint needs to
    // look left to its room's perimeter; other nodes already have an ID.
    #[inline]
    fn room_id(&self, index: usize) -> usize {
        let raw = self.room_by_index[index].decode();
        if raw != 0 {
            return raw - 1;
        }
        self.room_by_index[..index]
            .iter()
            .rev()
            .map(|id| id.decode())
            .find(|&id| id != 0)
            .expect("a walkable cell has a left perimeter")
            - 1
    }

    #[inline(always)]
    fn is_perimeter(&self, index: usize) -> bool {
        self.room_by_index[index] != I::default()
    }
}

fn best_room_from<I: RoomCode>(grid: &Grid, room_by_index: &[I], origin: Point) -> (usize, usize) {
    // Earlier rooms start at or above this row. Any that overlap a lower
    // row in these columns must already occupy the first row here.
    let grid_w = grid.width();
    let grid_h = grid.height();
    let cells = grid.cells();
    let first = origin.y * grid_w + origin.x;
    let mut min_width = cells[first..origin.y * grid_w + grid_w]
        .iter()
        .zip(&room_by_index[first..])
        .take_while(|&(&cell, &room)| cell == Cell::Open && room == I::default())
        .count();
    if min_width == 1 {
        // A single column can only grow taller, never gain an interior.
        let mut idx = first + grid_w;
        let mut below = 0;
        for _ in origin.y + 1..grid_h {
            if cells[idx] != Cell::Open {
                break;
            }
            below += 1;
            idx += grid_w;
        }
        return (1, below + 1);
    }
    let mut best = (min_width, 1);
    let mut best_score = (0, min_width);
    let mut consider = |width, height| {
        let score = (interior_node_count(width, height), width * height);
        if score > best_score {
            best_score = score;
            best = (width, height);
        }
    };

    for y in origin.y + 1..grid_h {
        let row_start = y * grid_w + origin.x;
        let row = &cells[row_start..row_start + min_width];
        // Test complete 8-cell blocks without branching on each cell, then locate
        // the first wall in the remaining prefix.
        let (blocks, _) = row.as_chunks::<8>();
        let clear = blocks
            .iter()
            .take_while(|block| *block == &[Cell::Open; 8])
            .count()
            * 8;
        let Some(wall) = row[clear..].iter().position(|&cell| cell == Cell::Blocked) else {
            continue;
        };
        // At a fixed width the tallest rectangle wins on interior or area.
        // Score it just before a wall narrows the next row.
        consider(min_width, y - origin.y);
        min_width = clear + wall;
        if min_width == 0 {
            return best;
        }
    }

    consider(min_width, grid_h - origin.y);
    best
}

fn interior_node_count(width: usize, height: usize) -> usize {
    width.saturating_sub(2) * height.saturating_sub(2)
}

fn for_each_successor<I: RoomCode>(
    grid: &Grid,
    decomposition: &mut RoomDecomposition<I>,
    current_index: usize,
    parent_index: usize,
    goal: SearchGoal,
    mut f: impl FnMut(usize, Point, usize),
) {
    let current = grid.point_from_index(current_index);
    let need_y = (current.y + 1).min(grid.height() - 1);
    decomposition.decompose_through(grid, need_y);

    let raw = decomposition.room_by_index[current_index].decode();
    if raw == 0 {
        let room_id = decomposition.room_id(current_index);
        // Only an interior start is expanded. Its four projections include
        // any adjacent perimeter cells; no edge can improve the start cost.
        for target in decomposition.rooms[room_id].connections(current) {
            f(
                target.y * grid.width() + target.x,
                target,
                manhattan_distance(current, target),
            );
        }
        return;
    }

    let room_id = raw - 1;
    for_each_cardinal_successor(grid, decomposition, current, current_index, &mut f);
    let Some(room) = decomposition.rooms.get(room_id) else {
        return;
    };

    // Only the first node in a room needs to cross it. A parent on this
    // side already offered the opposite targets. From anywhere else in
    // the room, going to this side and back is strictly longer.
    if parent_index == UNSEEN || decomposition.room_id(parent_index) != room_id {
        room.emit_macro_edges(current, grid.width(), &mut f);
    }

    if goal.interior_room == Some(room_id)
        && (current.x == goal.point.x || current.y == goal.point.y)
    {
        f(
            goal.index,
            goal.point,
            manhattan_distance(current, goal.point),
        );
    }
}

fn for_each_cardinal_successor<I: RoomCode>(
    grid: &Grid,
    decomposition: &RoomDecomposition<I>,
    current: Point,
    current_index: usize,
    mut f: impl FnMut(usize, Point, usize),
) {
    if current.x > 0 {
        let target_index = current_index - 1;
        if decomposition.is_perimeter(target_index) {
            f(target_index, Point::new(current.x - 1, current.y), 1);
        }
    }

    if current.x + 1 < grid.width() {
        let target_index = current_index + 1;
        if decomposition.is_perimeter(target_index) {
            f(target_index, Point::new(current.x + 1, current.y), 1);
        }
    }

    if current.y > 0 {
        let target_index = current_index - grid.width();
        if decomposition.is_perimeter(target_index) {
            f(target_index, Point::new(current.x, current.y - 1), 1);
        }
    }

    if current.y + 1 < grid.height() {
        let target_index = current_index + grid.width();
        if decomposition.is_perimeter(target_index) {
            f(target_index, Point::new(current.x, current.y + 1), 1);
        }
    }
}

fn room_path(
    grid: &Grid,
    goal: Point,
    hops: usize,
    ancestors: impl IntoIterator<Item = Point>,
) -> Path {
    let mut steps = Vec::with_capacity(hops + 1);
    let mut current = goal;
    steps.push(current);
    for parent in ancestors {
        // Trace vertically first so each forward macro edge still moves
        // horizontally first, including which weighted cells it crosses.
        while current.y != parent.y {
            if current.y < parent.y {
                current.y += 1;
            } else {
                current.y -= 1;
            }
            steps.push(current);
        }
        while current.x != parent.x {
            if current.x < parent.x {
                current.x += 1;
            } else {
                current.x -= 1;
            }
            steps.push(current);
        }
    }

    steps.reverse();
    let cost = if grid.is_unit_cost() {
        hops
    } else {
        steps.iter().skip(1).fold(0usize, |total, point| {
            total.saturating_add(grid.traversal_cost(*point).unwrap_or(1))
        })
    };
    Path::from_steps_with_cost(steps, cost).expect("path contains at least one point")
}

#[cfg(test)]
mod tests {
    use crate::{
        algorithms::rectangular_symmetry_reduction::RectangularSymmetryReduction,
        grid::{Cell, Grid},
        point::Point,
        search::{Pathfinder, SearchRequest},
    };

    #[test]
    fn charges_per_cell_traversal_cost_matching_dijkstra() {
        let mut grid = Grid::new(8, 1).expect("grid dimensions are valid");
        assert_eq!(grid.set_traversal_cost(Point::new(4, 0), 5), Ok(()));

        let request = SearchRequest::new(Point::new(0, 0), Point::new(7, 0));
        let result = RectangularSymmetryReduction.search(&grid, request);

        assert!(result.as_ref().expect("valid search request").is_found());
        assert_eq!(
            result.as_ref().expect("valid search request").cost(),
            Some(11)
        );

        let path = result
            .as_ref()
            .expect("valid search request")
            .path()
            .expect("path should exist");
        let manual: usize = path
            .steps()
            .iter()
            .skip(1)
            .map(|p| grid.traversal_cost(*p).expect("walkable cell has cost"))
            .sum();
        assert_eq!(
            Some(manual),
            result.as_ref().expect("valid search request").cost()
        );

        let dijkstra_cost = crate::Dijkstra
            .search(&grid, request)
            .as_ref()
            .expect("valid search request")
            .cost();
        assert_eq!(
            result.as_ref().expect("valid search request").cost(),
            dijkstra_cost
        );
    }

    #[test]
    fn finds_a_shortest_path_through_the_only_gap() {
        let mut grid = Grid::new(5, 5).expect("grid dimensions are valid");
        for y in 0..5 {
            if y != 2 {
                grid.set_cell(Point::new(2, y), Cell::Blocked)
                    .expect("valid grid edit");
            }
        }

        let rsr = RectangularSymmetryReduction;
        let result = rsr.search(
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
    fn breaks_equal_estimate_and_distance_ties_by_cell_index() {
        let grid = Grid::try_from_rows(["....", "..##"]).expect("valid grid");
        let start = Point::new(0, 1);
        let goal = Point::new(2, 0);
        let result = RectangularSymmetryReduction
            .search(&grid, SearchRequest::new(start, goal))
            .expect("valid request");

        // The right neighbor is generated first, but the upper one wins the tie.
        let path = result.path().expect("reachable goal");
        assert_eq!(
            path.steps(),
            &[start, Point::new(0, 0), Point::new(1, 0), goal]
        );
        assert_eq!(result.stats().visited_nodes, 5);
    }

    #[test]
    fn checks_the_first_expansion_only_when_room_search_is_needed() {
        use crate::{BudgetExhausted, GridSearchError, SearchBudget};

        let grid = Grid::try_from_rows(["..#", "...", "..#", "..."]).unwrap();
        let request = SearchRequest::new(Point::new(0, 1), Point::new(1, 0))
            .with_budget(SearchBudget::max_expansions(1));
        let direct = RectangularSymmetryReduction.search(&grid, request).unwrap();
        assert_eq!(direct.cost(), Some(2));
        assert_eq!(direct.stats().visited_nodes, 1);

        // The two singletons share a right edge but belong to different rooms.
        for start in [request.start, Point::new(2, 3)] {
            let across = SearchRequest {
                start,
                goal: Point::new(2, 1),
                ..request
            };
            assert_eq!(
                RectangularSymmetryReduction
                    .search(&grid, across)
                    .unwrap_err(),
                GridSearchError::BudgetExhausted(BudgetExhausted::Expansions {
                    limit: 1,
                    expansions: 1,
                })
            );
        }
    }

    #[test]
    fn orders_deferred_layers_across_cost_and_cell_limits() {
        use super::Deferred;

        let limit = Deferred::COST_MASK;
        for last in [Deferred::INDEX_MASK, Deferred::INDEX_MASK + 1] {
            let mut later = Deferred::new(last + 1);
            later.push(limit + 1, 1, 0);
            later.push(limit, limit, last);
            later.push(limit, limit - 1, last - 1);
            later.push(limit, limit, 2);

            let mut layer = Vec::new();
            for (total, cost, expected) in [
                (limit, limit - 1, &[last - 1][..]),
                (limit, limit, &[2, last]),
                (limit + 1, 1, &[0]),
            ] {
                assert_eq!(later.first_layer(), Some((total, cost)));
                layer.clear();
                later.drain_layer(total, cost, &mut layer);
                assert_eq!(layer, expected);
            }
            assert_eq!(later.first_layer(), None);
        }
    }

    #[test]
    fn reports_when_no_path_exists() {
        let mut grid = Grid::new(3, 3).expect("grid dimensions are valid");
        for x in 0..3 {
            grid.set_cell(Point::new(x, 1), Cell::Blocked)
                .expect("valid grid edit");
        }

        let rsr = RectangularSymmetryReduction;
        let result = rsr.search(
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
    fn directly_connects_points_inside_the_same_empty_room() {
        let grid = Grid::new(6, 5).expect("grid dimensions are valid");
        let start = Point::new(1, 1);
        let goal = Point::new(4, 3);
        let result = RectangularSymmetryReduction
            .search(&grid, SearchRequest::new(start, goal))
            .expect("valid search request");

        assert_eq!(result.cost(), Some(5));
        assert_eq!(result.stats().visited_nodes, 1);
        assert_eq!(
            result.path().expect("reachable goal").steps(),
            &[
                start,
                Point::new(2, 1),
                Point::new(3, 1),
                Point::new(4, 1),
                Point::new(4, 2),
                goal,
            ]
        );
    }

    #[test]
    fn same_room_weighted_route_matches_dijkstra() {
        let mut grid = Grid::new(3, 3).expect("grid dimensions are valid");
        assert_eq!(grid.set_traversal_cost(Point::new(1, 1), 100), Ok(()));

        let request = SearchRequest::new(Point::new(0, 1), Point::new(2, 1));
        let result = RectangularSymmetryReduction.search(&grid, request);
        let dijkstra = crate::Dijkstra.search(&grid, request);

        assert!(result.as_ref().expect("valid search request").is_found());
        assert_eq!(
            result.as_ref().expect("valid search request").cost(),
            Some(4)
        );
        assert_eq!(
            result.as_ref().expect("valid search request").cost(),
            dijkstra.as_ref().expect("valid search request").cost()
        );
        assert!(
            !result
                .as_ref()
                .expect("valid search request")
                .path()
                .expect("path should exist")
                .steps()
                .contains(&Point::new(1, 1))
        );
    }

    #[test]
    fn connects_inserted_room_endpoints_through_a_doorway() {
        let mut grid = Grid::new(8, 5).expect("grid dimensions are valid");
        for y in 0..5 {
            if y != 2 {
                grid.set_cell(Point::new(4, y), Cell::Blocked)
                    .expect("valid grid edit");
            }
        }

        let rsr = RectangularSymmetryReduction;
        let result = rsr.search(
            &grid,
            SearchRequest::new(Point::new(1, 1), Point::new(6, 3)),
        );

        assert!(result.as_ref().expect("valid search request").is_found());
        assert_eq!(
            result.as_ref().expect("valid search request").cost(),
            Some(7)
        );

        let path = result
            .as_ref()
            .expect("valid search request")
            .path()
            .expect("path should exist");
        assert_eq!(path.start(), Point::new(1, 1));
        assert_eq!(path.goal(), Point::new(6, 3));
        assert!(path.steps().contains(&Point::new(4, 2)));
    }

    #[test]
    fn materializes_non_trivial_room_perimeter_metadata() {
        let grid = Grid::new(4, 3).expect("grid dimensions are valid");
        let mut decomposition = super::RoomDecomposition::<u32>::new(&grid);
        decomposition.decompose_through(&grid, grid.height() - 1);
        let room = &decomposition.rooms[0];

        let edges = |index| {
            let mut edges = Vec::new();
            room.emit_macro_edges(
                grid.point_from_index(index),
                grid.width(),
                |target, _pt, cost| edges.push((target, cost)),
            );
            edges
        };
        assert_eq!(edges(0), [(3, 3), (7, 4), (11, 5), (8, 2), (9, 3), (10, 4)]);
        assert_eq!(edges(11), [(0, 5), (4, 4), (8, 3), (1, 4), (2, 3), (3, 2)]);

        let top_left = grid
            .index_of(Point::new(0, 0))
            .expect("top-left should exist");
        let center = grid
            .index_of(Point::new(1, 1))
            .expect("center should exist");

        assert!(decomposition.is_perimeter(top_left));
        assert!(!decomposition.is_perimeter(center));
        let goal = super::SearchGoal {
            point: grid.point_from_index(center),
            index: center,
            interior_room: Some(0),
        };
        let mut targets = Vec::new();
        super::for_each_successor(&grid, &mut decomposition, 1, 0, goal, |i, _pt, cost| {
            targets.push((i, cost))
        });
        assert_eq!(targets, [(top_left, 1), (2, 1), (center, 1)]);
    }

    #[test]
    fn materializes_trivial_rooms_as_search_nodes_without_macro_sides() {
        let grid = Grid::new(2, 2).expect("grid dimensions are valid");
        let mut decomposition = super::RoomDecomposition::<u32>::new(&grid);
        decomposition.decompose_through(&grid, grid.height() - 1);
        let goal = super::SearchGoal {
            point: Point::new(1, 1),
            index: 3,
            interior_room: None,
        };

        for index in 0..grid.cell_count() {
            assert!(decomposition.is_perimeter(index));
            let mut targets = Vec::new();
            super::for_each_successor(
                &grid,
                &mut decomposition,
                index,
                super::UNSEEN,
                goal,
                |i, _pt, cost| targets.push((i, cost)),
            );
            assert_eq!(targets, [(index ^ 1, 1), (index ^ 2, 1)]);
        }
    }
}
