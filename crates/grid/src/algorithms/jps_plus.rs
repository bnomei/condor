//! Cardinal JPS+ for repeated searches on a static, possibly weighted grid.
//!
//! A* uses Manhattan distance to search over jump stops. Straight corridors
//! compress into directed edges, but the returned path includes every cell.
//! Use [`crate::JumpPointSearch`] to scan rays online instead of keeping a table.

use std::{
    cmp::Reverse,
    collections::BinaryHeap,
    num::{NonZeroU32, NonZeroUsize},
};

use super::{astar::AStarFrontier, bfs::check_first_expansion, dijkstra::first_budget_check};
use crate::{
    Cell, Grid, Path, Point,
    algorithms::jps_cardinal::{
        Direction, PointKind, classify_point_kind, manhattan_distance, reconstruct_jump_path,
        reconstruct_jump_path_by, step, straight_path,
    },
    preprocessed_grid::{
        PreparedGridSearch, PreprocessedGridBuildError, PreprocessedGridBuilder,
        PreprocessedGridMetadata, metadata_for_grid,
    },
    search::{SearchRequest, SearchResult},
};

/// Precomputes the next turn, branch or dead end in each cardinal direction.
///
/// Each jump sums [`Grid::traversal_cost`] for cells entered, including the
/// stop but excluding the origin. Reverse jumps can therefore cost a different
/// amount. Rebuild after changing either walkability or traversal costs.
#[derive(Debug, Clone, Copy, Default)]
pub struct JpsPlusBuilder;

impl JpsPlusBuilder {
    /// Creates a builder for a four-way jump table.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl PreprocessedGridBuilder for JpsPlusBuilder {
    type Map = PreparedJpsPlus;

    fn name(&self) -> &'static str {
        "jps-plus"
    }

    fn preprocess(&self, grid: &Grid) -> Result<Self::Map, PreprocessedGridBuildError> {
        let (jumps, has_overflow) = if let Some(compact) = build_compact_jumps(grid) {
            (JumpTable::Compact(compact), false)
        } else {
            let (wide, overflow) = build_wide_jumps(grid);
            (JumpTable::Wide(wide), overflow)
        };

        Ok(PreparedJpsPlus {
            grid: grid.clone(),
            jumps,
            has_overflow,
            metadata: metadata_for_grid(grid, "jps-plus", "jps-plus"),
        })
    }
}

/// Builds the jump table with `u32` targets and weights. Returns `None` when the
/// grid has too many cells or any entry or jump cost exceeds `u32::MAX`.
fn build_compact_jumps(grid: &Grid) -> Option<Vec<[Option<CompactJumpEdge>; 4]>> {
    let width = grid.width();
    let height = grid.height();
    let cell_count = grid.cell_count();
    if cell_count > u32::MAX as usize {
        return None;
    }
    let cells = grid.cells();
    let costs = grid.traversal_costs();
    let mut jumps = vec![[None; 4]; cell_count];

    for y in 0..height {
        let row = y * width;
        let has_up = y > 0;
        let has_down = y + 1 < height;
        for x in 0..width {
            let index = row + x;
            if cells[index] != Cell::Open {
                continue;
            }
            let weight = u32::try_from(costs[index]).ok().and_then(NonZeroU32::new)?;
            let left = x > 0 && cells[index - 1] == Cell::Open;
            let right = x + 1 < width && cells[index + 1] == Cell::Open;
            let up = has_up && cells[index - width] == Cell::Open;
            let down = has_down && cells[index + width] == Cell::Open;
            let straight = (left && right && !up && !down) || (up && down && !left && !right);
            let step = CompactJumpEdge {
                target_index: index as u32,
                edge_weight: weight,
            };
            // In row-major order, left and up jumps are final once written. A
            // straight cell has no right or down stop yet, so that slot holds the
            // cell's own entry cost until the scan reaches the stop.
            if straight {
                let (back, ahead, stride) = if right {
                    (Direction::Left, Direction::Right, 1)
                } else {
                    (Direction::Up, Direction::Down, width)
                };
                jumps[index][ahead as usize] = Some(step);
                if let Some(tail) = jumps[index][back as usize] {
                    jumps[index + stride][back as usize] = Some(tail.prepend(weight)?);
                }
                continue;
            }
            if right {
                jumps[index + 1][Direction::Left as usize] = Some(step);
            }
            if down {
                jumps[index + width][Direction::Up as usize] = Some(step);
            }
            // This cell is a stop. Walk back over the held entry costs and replace
            // them with real jumps. The first empty slot belongs to the stop at the
            // other end of the corridor and receives the last jump.
            let mut finish = |direction: Direction, stride: usize| -> Option<()> {
                let mut edge = step;
                let mut from = index;
                loop {
                    from -= stride;
                    let slot = &mut jumps[from][direction as usize];
                    let Some(pending) = slot.replace(edge) else {
                        return Some(());
                    };
                    edge = edge.prepend(pending.edge_weight)?;
                }
            };
            if left {
                finish(Direction::Right, 1)?;
            }
            if up {
                finish(Direction::Down, width)?;
            }
        }
    }

    Some(jumps)
}

/// Same pass as `build_compact_jumps` with `usize` fields. A jump whose cost
/// overflows leaves an empty slot, like a wall; the flag reports that this happened.
fn build_wide_jumps(grid: &Grid) -> (Vec<[Option<JumpEdge>; 4]>, bool) {
    let width = grid.width();
    let height = grid.height();
    let cells = grid.cells();
    let costs = grid.traversal_costs();
    let mut jumps = vec![[None; 4]; grid.cell_count()];
    let mut has_overflow = false;

    for y in 0..height {
        let row = y * width;
        let has_up = y > 0;
        let has_down = y + 1 < height;
        for x in 0..width {
            let index = row + x;
            if cells[index] != Cell::Open {
                continue;
            }
            let Some(weight) = NonZeroUsize::new(costs[index]) else {
                continue;
            };
            let left = x > 0 && cells[index - 1] == Cell::Open;
            let right = x + 1 < width && cells[index + 1] == Cell::Open;
            let up = has_up && cells[index - width] == Cell::Open;
            let down = has_down && cells[index + width] == Cell::Open;
            let straight = (left && right && !up && !down) || (up && down && !left && !right);
            let step = JumpEdge {
                target_index: index,
                edge_weight: weight,
            };
            if straight {
                let (back, ahead, stride) = if right {
                    (Direction::Left, Direction::Right, 1)
                } else {
                    (Direction::Up, Direction::Down, width)
                };
                jumps[index][ahead as usize] = Some(step);
                let prev = jumps[index][back as usize];
                let next = prev.and_then(|tail| tail.prepend(weight));
                if prev.is_some() && next.is_none() {
                    has_overflow = true;
                }
                jumps[index + stride][back as usize] = next;
                continue;
            }
            if right {
                jumps[index + 1][Direction::Left as usize] = Some(step);
            }
            if down {
                jumps[index + width][Direction::Up as usize] = Some(step);
            }
            let mut finish = |direction: Direction, stride: usize| {
                let mut edge = Some(step);
                let mut from = index;
                loop {
                    from -= stride;
                    let slot = &mut jumps[from][direction as usize];
                    let Some(pending) = std::mem::replace(slot, edge) else {
                        break;
                    };
                    let next = edge.and_then(|tail| tail.prepend(pending.edge_weight));
                    if edge.is_some() && next.is_none() {
                        has_overflow = true;
                    }
                    edge = next;
                }
            };
            if left {
                finish(Direction::Right, 1);
            }
            if up {
                finish(Direction::Down, width);
            }
        }
    }

    (jumps, has_overflow)
}

/// One row per cell, one slot per direction. Weights are never zero, so an empty
/// slot needs no extra space and a compact slot takes 8 bytes. Preprocessing
/// uses `Wide` when a cell index or jump cost does not fit `u32`.
#[derive(Debug, Clone)]
enum JumpTable {
    Compact(Vec<[Option<CompactJumpEdge>; 4]>),
    Wide(Vec<[Option<JumpEdge>; 4]>),
}

#[derive(Debug, Clone, Copy)]
struct CompactJumpEdge {
    target_index: u32,
    edge_weight: NonZeroU32,
}

impl CompactJumpEdge {
    #[inline(always)]
    fn prepend(self, weight: NonZeroU32) -> Option<Self> {
        Some(Self {
            target_index: self.target_index,
            edge_weight: self.edge_weight.checked_add(weight.get())?,
        })
    }

    #[inline(always)]
    fn unwrap_pair(self) -> (usize, usize) {
        (self.target_index as usize, self.edge_weight.get() as usize)
    }
}

/// Immutable grid snapshot and goal-independent JPS+ jump table.
///
/// A goal inside a corridor shortens the jump for this query only. If the full
/// jump cost overflowed `usize`, search can still scan toward the goal for a
/// representable prefix.
///
/// `visited_nodes` counts non-stale frontier pops, not the cells crossed by
/// each jump. Without a deadline, a direct jump can return after the first
/// budget check if no other initial jump has a lower estimate. It reports two
/// visits: the start and the goal.
#[derive(Debug, Clone)]
pub struct PreparedJpsPlus {
    grid: Grid,
    /// Each cell stores its jump stops in `Direction::ALL` order.
    jumps: JumpTable,
    /// Some empty slot stands for an overflowed jump rather than a wall.
    has_overflow: bool,
    metadata: PreprocessedGridMetadata,
}

impl PreparedJpsPlus {
    /// Creates a builder for the grid snapshot and its jump table.
    #[must_use]
    pub fn builder() -> JpsPlusBuilder {
        JpsPlusBuilder::new()
    }
}

impl PreparedGridSearch for PreparedJpsPlus {
    fn name(&self) -> &'static str {
        "jps-plus"
    }

    fn grid(&self) -> &Grid {
        &self.grid
    }

    fn metadata(&self) -> &PreprocessedGridMetadata {
        &self.metadata
    }

    fn search(&self, request: SearchRequest) -> SearchResult {
        crate::search::validate_request(&self.grid, request)?;
        // Only a straight corridor can contain a goal between two jump stops.
        if classify_point_kind(&self.grid, request.goal) == PointKind::StraightCorridor {
            search_with_tables::<true>(&self.grid, &self.jumps, self.has_overflow, request)
        } else {
            search_with_tables::<false>(&self.grid, &self.jumps, self.has_overflow, request)
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct JumpEdge {
    target_index: usize,
    // All entered cells have positive cost, leaving zero for a missing jump.
    edge_weight: NonZeroUsize,
}

impl JumpEdge {
    fn prepend(self, weight: NonZeroUsize) -> Option<Self> {
        Some(Self {
            target_index: self.target_index,
            edge_weight: self.edge_weight.checked_add(weight.get())?,
        })
    }
}

#[inline(always)]
fn stop_at_goal(
    edge: (usize, usize),
    before_goal: bool,
    goal_index: usize,
    tail: Option<(usize, usize)>,
) -> (usize, usize) {
    // A crossing jump with the same stop in this direction contains
    // the goal. Subtract its tail, which excludes the goal's cost.
    if (edge.0 < goal_index) != before_goal
        && let Some((tail_target, tail_weight)) = tail
        && edge.0 == tail_target
    {
        return (goal_index, edge.1 - tail_weight);
    }
    edge
}

trait JumpSlot: Copy {
    fn unpack(self) -> Option<(usize, usize)>;
}

impl JumpSlot for Option<CompactJumpEdge> {
    #[inline(always)]
    fn unpack(self) -> Option<(usize, usize)> {
        self.map(CompactJumpEdge::unwrap_pair)
    }
}

impl JumpSlot for Option<JumpEdge> {
    #[inline(always)]
    fn unpack(self) -> Option<(usize, usize)> {
        self.map(|e| (e.target_index, e.edge_weight.get()))
    }
}

fn search_with_tables<const CORRIDOR_GOAL: bool>(
    grid: &Grid,
    jumps: &JumpTable,
    has_overflow: bool,
    request: SearchRequest,
) -> SearchResult {
    match jumps {
        JumpTable::Compact(table) => {
            let cell_count = grid.cell_count();
            let cell_bits = usize::BITS - (cell_count - 1).leading_zeros();
            let max_compact_estimate = u64::MAX
                .checked_shr(2 * cell_bits)
                .unwrap_or(0)
                .min((usize::MAX - 1) as u64) as usize;
            // Individual jumps can fit `u32` even when their sum does not.
            // `max_g` allows one entry per cell, enough for a simple path.
            if cell_count <= u32::MAX as usize
                && let Some(max_g) =
                    (cell_count as u64).checked_mul(grid.max_assigned_cost() as u64)
                && max_g < (u32::MAX as u64)
                && (max_g + (grid.width() + grid.height()) as u64) < (max_compact_estimate as u64)
            {
                return search_compact_fast::<CORRIDOR_GOAL>(grid, table, request, cell_bits);
            }
            search_with_slice::<CORRIDOR_GOAL, false, _>(grid, table, request)
        }
        JumpTable::Wide(table) => {
            if has_overflow {
                search_with_slice::<CORRIDOR_GOAL, true, _>(grid, table, request)
            } else {
                search_with_slice::<CORRIDOR_GOAL, false, _>(grid, table, request)
            }
        }
    }
}

/// `search_with_slice` with `u32` costs and parents and one `u64` heap. Keys hold
/// the estimate, heuristic and cell index from high to low bits, the last two in
/// `cell_bits` each, so ties break the same way.
///
/// The caller must prove that every cost and estimate fits.
fn search_compact_fast<const CORRIDOR_GOAL: bool>(
    grid: &Grid,
    jumps: &[[Option<CompactJumpEdge>; 4]],
    request: SearchRequest,
    cell_bits: u32,
) -> SearchResult {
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

    check_first_expansion(request.budget)?;
    let check_at = first_budget_check(request.budget);
    let initial_heuristic = manhattan_distance(request.start, request.goal);
    let goal_edges = jumps[goal_index].map(JumpSlot::unpack);
    if request.budget.max_duration.is_none()
        && (request.start.x == request.goal.x || request.start.y == request.goal.y)
    {
        let edges = jumps[start_index].map(JumpSlot::unpack);
        for (slot, &edge) in edges.iter().enumerate() {
            let Some(edge) = edge else { continue };
            let (target_index, weight) =
                stop_at_goal(edge, start_index < goal_index, goal_index, goal_edges[slot]);
            // `search_with_slice` explains why this direct jump can win at once.
            if target_index == goal_index
                && edges.iter().flatten().all(|&(other_target, other_weight)| {
                    let target = grid.point_from_index(other_target);
                    let remaining = manhattan_distance(target, request.goal);
                    other_weight.saturating_add(remaining) >= weight
                })
            {
                return crate::search::found(straight_path(request.start, request.goal, weight), 2);
            }
        }
    }

    let width = grid.width();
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

        // The jump back ends at the parent or, past a start inside a corridor, at
        // a stop the start already reached for less. Indices in one row differ by
        // less than `width`, which gives the jump's axis.
        let skip_slot = if idx == start_index {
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

        let before_goal = idx < goal_index;
        let edges = jumps[idx];
        for (slot, raw) in edges.into_iter().enumerate() {
            if slot == skip_slot {
                continue;
            }
            let Some(compact_edge) = raw else {
                continue;
            };
            let precomputed = compact_edge.unwrap_pair();
            let (target_index, edge_weight) = if CORRIDOR_GOAL {
                stop_at_goal(precomputed, before_goal, goal_index, goal_edges[slot])
            } else {
                precomputed
            };
            let next_g = g + edge_weight;
            let best = states[target_index].0 as usize;
            if target_index == start_index || (best != 0 && next_g >= best) {
                continue;
            }
            states[target_index] = (next_g as u32, idx as u32);
            // A jump changes one coordinate. Only a vertical jump of several rows
            // has to decode the stop's index.
            let next_h = match slot {
                0 => (x - (idx - target_index)).abs_diff(goal_x) + y.abs_diff(goal_y),
                1 => (x + (target_index - idx)).abs_diff(goal_x) + y.abs_diff(goal_y),
                2 => {
                    let ty = if idx - target_index == width {
                        y - 1
                    } else if recip != 0 {
                        ((u128::from(target_index as u32) * u128::from(recip)) >> 64) as usize
                    } else if width == 1 {
                        target_index
                    } else {
                        target_index / width
                    };
                    x.abs_diff(goal_x) + ty.abs_diff(goal_y)
                }
                _ => {
                    let ty = if target_index - idx == width {
                        y + 1
                    } else if recip != 0 {
                        ((u128::from(target_index as u32) * u128::from(recip)) >> 64) as usize
                    } else if width == 1 {
                        target_index
                    } else {
                        target_index / width
                    };
                    x.abs_diff(goal_x) + ty.abs_diff(goal_y)
                }
            };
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

fn search_with_slice<const CORRIDOR_GOAL: bool, const HAS_OVERFLOW: bool, S: JumpSlot>(
    grid: &Grid,
    jumps: &[[S; 4]],
    request: SearchRequest,
) -> SearchResult {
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

    check_first_expansion(request.budget)?;
    let check_at = first_budget_check(request.budget);
    let initial_heuristic = manhattan_distance(request.start, request.goal);
    let goal_edges = jumps[goal_index].map(JumpSlot::unpack);
    if request.budget.max_duration.is_none()
        && (request.start.x == request.goal.x || request.start.y == request.goal.y)
    {
        let edges = jumps[start_index].map(JumpSlot::unpack);
        for (slot, &edge) in edges.iter().enumerate() {
            let Some(edge) = edge else { continue };
            let (target_index, weight) =
                stop_at_goal(edge, start_index < goal_index, goal_index, goal_edges[slot]);
            // Only this ray can cross the goal. Its zero remaining distance wins
            // ties, so a direct jump beats every competing estimate at or above it.
            // Searches with a deadline skip this shortcut and check the clock instead.
            if target_index == goal_index
                && edges.iter().flatten().all(|&(other_target, other_weight)| {
                    let target = grid.point_from_index(other_target);
                    let remaining = manhattan_distance(target, request.goal);
                    other_weight.saturating_add(remaining) >= weight
                })
            {
                return crate::search::found(straight_path(request.start, request.goal, weight), 2);
            }
        }
    }
    let mut frontier = AStarFrontier::new(start_index, initial_heuristic, grid.cell_count());
    let mut best_costs = vec![0; grid.cell_count()];
    let mut parents = vec![0; grid.cell_count()];
    let mut visited_nodes = 0usize;
    let watch = crate::search::BudgetWatch::start(request.budget);

    while let Some(entry) = frontier.pop() {
        if best_costs[entry.index] != entry.cost_so_far {
            continue;
        }
        visited_nodes += 1;
        if entry.index == goal_index {
            break;
        }

        if visited_nodes >= check_at
            && let Err(reason) = watch.check(visited_nodes)
        {
            return Err(crate::search::budget_error(reason));
        }

        let before_goal = entry.index < goal_index;
        let edges = &jumps[entry.index];
        for (direction, &raw) in Direction::ALL.into_iter().zip(edges) {
            let precomputed = raw.unpack();
            let edge = match precomputed {
                _ if !CORRIDOR_GOAL => precomputed,
                Some(edge) => Some(stop_at_goal(
                    edge,
                    before_goal,
                    goal_index,
                    goal_edges[direction as usize],
                )),
                // An overflowed jump may still have a representable prefix.
                None if HAS_OVERFLOW => jump_toward_goal(
                    grid,
                    grid.point_from_index(entry.index),
                    direction,
                    request.goal,
                    goal_index,
                ),
                None => None,
            };
            let Some((target_index, edge_weight)) = edge else {
                continue;
            };
            let Some(next_cost) = entry.cost_so_far.checked_add(edge_weight) else {
                continue;
            };
            // Every jump has positive weight. Only the start is reachable at zero cost.
            let best = best_costs[target_index];
            if target_index == start_index || (best != 0 && next_cost >= best) {
                continue;
            }
            best_costs[target_index] = next_cost;
            parents[target_index] = entry.index;
            let target = grid.point_from_index(target_index);
            let heuristic_cost = manhattan_distance(target, request.goal);
            frontier.push_successor(entry, target_index, next_cost, heuristic_cost);
        }
    }

    let goal_cost = best_costs[goal_index];
    if goal_cost != 0 {
        crate::search::found(
            reconstruct_jump_path(grid, &parents, start_index, goal_index, goal_cost),
            visited_nodes,
        )
    } else {
        crate::search::not_found(visited_nodes)
    }
}

fn jump_toward_goal(
    grid: &Grid,
    start: Point,
    direction: Direction,
    goal: Point,
    goal_index: usize,
) -> Option<(usize, usize)> {
    let aligned = match direction {
        Direction::Left => start.y == goal.y && goal.x < start.x,
        Direction::Right => start.y == goal.y && goal.x > start.x,
        Direction::Up => start.x == goal.x && goal.y < start.y,
        Direction::Down => start.x == goal.x && goal.y > start.y,
    };
    if !aligned {
        return None;
    }

    let mut point = start;
    let mut edge_weight = 0usize;
    loop {
        let (next_point, weight) = step(grid, point, direction)?;
        point = next_point;
        edge_weight = edge_weight.checked_add(weight)?;
        if point == goal {
            return (edge_weight != 0).then_some((goal_index, edge_weight));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AStar, JumpPointSearch, Pathfinder, SearchRequest};

    #[test]
    fn only_a_search_that_needs_to_expand_the_start_hits_the_first_limit() {
        use crate::{BudgetExhausted, GridSearchError, SearchBudget};

        let mut grid = Grid::try_from_rows(["...#."]).unwrap();
        grid.index_reachability();
        let prepared = JpsPlusBuilder.preprocess(&grid).unwrap();
        let search = |x| {
            let request = SearchRequest::new(Point::new(0, 0), Point::new(x, 0))
                .with_budget(SearchBudget::max_expansions(1));
            prepared.search(request)
        };
        assert_eq!(search(0).unwrap().cost(), Some(0));
        assert_eq!(search(4).unwrap().stats().visited_nodes, 0);
        assert_eq!(
            search(1).unwrap_err(),
            GridSearchError::BudgetExhausted(BudgetExhausted::Expansions {
                limit: 1,
                expansions: 1,
            })
        );
    }

    #[test]
    fn direct_jump_wins_a_tied_estimate_but_waits_for_a_cheaper_one() {
        use crate::{BudgetExhausted, GridSearchError, SearchBudget};

        let request = SearchRequest::new(Point::new(0, 0), Point::new(1, 0))
            .with_budget(SearchBudget::max_expansions(2));
        let search = |top| {
            let grid = Grid::try_from_rows([top, ".."]).unwrap();
            JpsPlusBuilder.preprocess(&grid).unwrap().search(request)
        };
        let tied = search(".3").unwrap();
        assert_eq!(tied.cost(), Some(3));
        assert_eq!(tied.stats().visited_nodes, 2);
        assert_eq!(
            search(".4").unwrap_err(),
            GridSearchError::BudgetExhausted(BudgetExhausted::Expansions {
                limit: 2,
                expansions: 2,
            })
        );
    }

    #[test]
    fn both_directions_charge_each_entered_cell_once_at_a_turn() {
        let grid = Grid::try_from_rows(["345", "2##", "7##"]).unwrap();
        let prepared = JpsPlusBuilder.preprocess(&grid).unwrap();
        let a = Point::new(0, 2);
        let b = Point::new(2, 0);
        for (start, goal, cost) in [(a, b, 14), (b, a, 16)] {
            let result = prepared.search(SearchRequest::new(start, goal)).unwrap();
            assert_eq!(result.cost(), Some(cost));
            assert_eq!(result.stats().visited_nodes, 3);
        }
    }

    #[test]
    fn shared_jump_stop_only_shortens_the_ray_toward_the_goal() {
        let grid = Grid::try_from_rows(["273849"]).unwrap();
        let prepared = JpsPlusBuilder.preprocess(&grid).unwrap();
        for (from, to, cost) in [(1, 4, 3 + 8 + 4), (4, 1, 8 + 3 + 7)] {
            let request = SearchRequest::new(Point::new(from, 0), Point::new(to, 0));
            assert_eq!(prepared.search(request).unwrap().cost(), Some(cost));
        }
    }

    #[test]
    fn stops_at_a_weighted_goal_before_the_end_of_the_ray() {
        let mut grid = Grid::new(4, 1).unwrap();
        let request = SearchRequest::new(Point::new(0, 0), Point::new(2, 0));
        for cost in [7, usize::MAX - 1] {
            grid.set_traversal_cost(request.goal, cost).unwrap();
            let prepared = JpsPlusBuilder.preprocess(&grid).unwrap();
            let result = prepared.search(request).unwrap();
            assert_eq!(result.cost(), Some(cost + 1));
            assert_eq!(result.stats().visited_nodes, 2);
        }
    }

    #[test]
    fn jps_plus_matches_astar_and_online_jps_on_open_field() {
        let grid = Grid::new(32, 32).unwrap();
        let prepared = JpsPlusBuilder::new().preprocess(&grid).unwrap();
        let request = SearchRequest::new(Point::new(0, 0), Point::new(31, 31));
        let plus = prepared.search(request);
        let jps = JumpPointSearch.search(&grid, request);
        let astar = AStar.search(&grid, request);
        assert!(
            plus.as_ref().expect("valid search request").is_found()
                && jps.as_ref().expect("valid search request").is_found()
                && astar.as_ref().expect("valid search request").is_found()
        );
        assert_eq!(
            plus.as_ref().expect("valid search request").cost(),
            astar.as_ref().expect("valid search request").cost()
        );
        assert_eq!(
            plus.as_ref().expect("valid search request").cost(),
            jps.as_ref().expect("valid search request").cost()
        );
        assert_eq!(prepared.metadata().builder_name, "jps-plus");
        assert_eq!(PreparedJpsPlus::builder().name(), "jps-plus");
    }

    #[test]
    fn jps_plus_matches_astar_and_online_jps_on_weighted_corridor() {
        use crate::Cell;

        let mut grid = Grid::new(8, 3).expect("grid dimensions are valid");
        for x in 0..8 {
            grid.set_cell(Point::new(x, 0), Cell::Blocked)
                .expect("top corridor wall should be valid");
            grid.set_cell(Point::new(x, 2), Cell::Blocked)
                .expect("bottom corridor wall should be valid");
        }
        grid.set_traversal_cost(Point::new(3, 1), 5)
            .expect("weighted corridor cost should be valid");

        let prepared = JpsPlusBuilder::new()
            .preprocess(&grid)
            .expect("weighted grid should preprocess");
        let request = SearchRequest::new(Point::new(0, 1), Point::new(7, 1));
        let plus = prepared.search(request).expect("valid search request");
        let astar = AStar.search(&grid, request).expect("valid search request");
        let jps = JumpPointSearch
            .search(&grid, request)
            .expect("valid search request");

        assert!(plus.is_found());
        assert_eq!(
            plus.path().map(|path| path.cost()),
            astar.path().map(|path| path.cost())
        );
        assert_eq!(
            plus.path().map(|path| path.cost()),
            jps.path().map(|path| path.cost())
        );
    }
}
