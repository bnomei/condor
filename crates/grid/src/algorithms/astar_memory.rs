//! Private candidate: reduce A* scratch memory with lazily packed blocks.
//!
//! Preserve the ordered path, price, visits, errors and expansion cutoffs of
//! four-way A*, including on fallback. Next compare peak bytes and complete
//! searches on real target workloads, including tiny maps and narrow strips.
//! Require parity in `just test-grid-lib astar_memory` and `grid_core` before
//! considering promotion. Wall-clock deadlines still depend on elapsed time.

use std::cmp::Ordering;

use super::{dijkstra::first_budget_check, jps_cardinal::manhattan_distance};
use crate::{AStar, BudgetWatch, Cell, Grid, Path, Pathfinder, Point, SearchRequest, SearchResult};

pub(super) struct AStarMemory;

impl AStarMemory {
    pub const CANDIDATE_ID: &str = "static-weighted-grid/astar-memory";
}

impl Pathfinder for AStarMemory {
    fn name(&self) -> &'static str {
        "astar-memory"
    }

    fn search(&self, grid: &Grid, request: SearchRequest) -> SearchResult {
        crate::search::validate_request(grid, request)?;
        if request.start != request.goal
            && grid.is_reachable(request.start, request.goal)
            && let Some(result) = search_packed(grid, request)
        {
            return result;
        }
        // Keep trivial trips, disconnections and unrepresentable layouts or
        // prices on the ordinary solver, including its checked arithmetic.
        AStar.search(grid, request)
    }
}

/// A* for all but enormous grids and prices. Ranks cells like `FrontierEntry`,
/// so it expands the same sequence as `search_impl`.
///
/// Every step changes the heuristic by one and costs at least one, so estimates
/// never fall, and a step keeps the estimate only at price one toward the goal.
/// It is then closer than every tied cell still waiting, and ranks first: the
/// current estimate is a stack. Only cells of later estimates need sorting,
/// once, when their estimate comes up.
fn search_packed(grid: &Grid, request: SearchRequest) -> Option<SearchResult> {
    // Positions need 31 bits of a key, and links a `u32` index.
    if stride_bits(grid) + usize::BITS - (grid.height() + 1).leading_zeros() > 31 {
        return None;
    }
    if grid.is_unit_cost() {
        return Some(search_blocks::<u8, u32, true>(grid, request, 1));
    }
    // A route enters each cell at most once, so no cost or estimate saturates.
    let price = grid.max_assigned_cost() as u64;
    if price.checked_mul(grid.cell_count() as u64)? >= (usize::MAX / 2) as u64 {
        return None;
    }
    Some(if price <= u8::PRICES {
        search_blocks::<u8, u32, false>(grid, request, price)
    } else if price <= u16::PRICES
        || grid.cell_count() <= 1 << 17 && price <= u64::from(u32::MAX / 2)
    {
        search_blocks::<u16, u32, false>(grid, request, price)
    } else if price <= u64::from(u32::MAX / 2) {
        search_blocks::<u32, u32, false>(grid, request, price)
    } else {
        search_blocks::<u16, u64, false>(grid, request, price)
    })
}

// Direction from a cell to its parent, in the low two bits of a seen node.
const LEFT: u64 = 0;
const RIGHT: u64 = 1;
const UP: u64 = 2;
const DOWN: u64 = 3;
const DIRECTION: u64 = 3;
/// Set while a step from the far side may still improve a cell.
const OPEN: u64 = 4;

/// All a search knows about a cell: `UNSEEN | price`, a direction once its cost
/// is final, or `level << 3 | OPEN | direction` in between. Walls are zero, and
/// so is a price without room.
///
/// Costs need no room. Both neighbors `a` and `b` of a cell add the same price,
/// so the later `b` improves it only by a lower cost of its own. Its estimate
/// is no lower, and the two heuristics differ by two at most. So `a` lies on
/// the goal's side, `b` on the far side, and the estimate has risen by zero or
/// one since. Counting the estimates that came up, in turns, decides that.
trait Node: Copy + Into<u64> {
    const UNSEEN: u64;
    /// Whether levels count the estimates that came up, not the estimates.
    const COUNTS: bool;
    /// Levels in a turn.
    const TURN: u64 = Self::UNSEEN >> 3;
    /// Highest price whose wait of up to `price + 1` levels is below a turn.
    const PRICES: u64 = Self::TURN - 2;
    fn cut(word: u64) -> Self;
}

/// Tells apart the estimates that wait at the same time.
trait Estimate: Copy {
    fn pack(estimate: u64) -> Self;
    /// The estimate, which is not below `now`.
    fn unpack(self, now: u64) -> u64;
}

macro_rules! node {
    ($word:ty, $counts:expr) => {
        impl Node for $word {
            const UNSEEN: u64 = 1 << (<$word>::BITS - 1);
            const COUNTS: bool = $counts;

            #[inline(always)]
            fn cut(word: u64) -> Self {
                word as Self
            }
        }
    };
}

macro_rules! estimate {
    ($word:ty) => {
        impl Estimate for $word {
            #[inline(always)]
            fn pack(estimate: u64) -> Self {
                estimate as Self
            }

            #[inline(always)]
            fn unpack(self, now: u64) -> u64 {
                now + u64::from(self.wrapping_sub(now as Self))
            }
        }
    };
}

node!(u8, false);
node!(u16, true);
node!(u32, true);
estimate!(u32);
estimate!(u64);

const BLOCK: usize = 128;
/// No link, or a block not set up. Shifts are multiples of `BLOCK`.
const NONE: u32 = u32::MAX;

/// Bits of a column in a position: a power of two, with room for a wall.
fn stride_bits(grid: &Grid) -> u32 {
    usize::BITS - grid.width().leading_zeros()
}

/// Nodes of the map with walls all around, by position. Set up in blocks when
/// the search first gets near, so that a short search on a large map pays for
/// little of it.
struct Blocks<'g, N, const UNIT: bool> {
    grid: &'g Grid,
    nodes: Vec<N>,
    /// From a position on the map to its node, for every block.
    shifts: &'g mut [u32],
    stride_bits: u32,
    /// Node of a block that is all wall, if one is set up.
    wall: u32,
    /// Whether a node has room for every price.
    fits: bool,
}

impl<'g, N: Node, const UNIT: bool> Blocks<'g, N, UNIT> {
    fn count(grid: &Grid) -> usize {
        ((grid.height() + 2) << stride_bits(grid)).div_ceil(BLOCK)
    }

    fn new(grid: &'g Grid, shifts: &'g mut [u32], price: u64) -> Self {
        Self {
            grid,
            nodes: Vec::with_capacity(BLOCK * shifts.len().min(8)),
            shifts,
            stride_bits: stride_bits(grid),
            wall: NONE,
            fits: price < N::UNSEEN,
        }
    }

    #[inline(always)]
    fn position(&self, x: usize, y: usize) -> usize {
        (y + 1) << self.stride_bits | x
    }

    /// Index of a node the search has been to or next to.
    #[inline(always)]
    fn seen(&self, at: usize) -> usize {
        (at as u32).wrapping_add(self.shifts[at / BLOCK]) as usize
    }

    /// Indices of the nodes above, left, right and below.
    #[inline(always)]
    fn around(&mut self, at: usize) -> [usize; 4] {
        let stride = 1 << self.stride_bits;
        let (above, below) = (at - stride, at + stride);
        let shifts = [above, at, below].map(|at| self.shifts[at / BLOCK]);
        if (shifts[0] | shifts[1] | shifts[2]) % 2 != 0 || (at + 1) % BLOCK < 2 {
            return self.set_up_around(at);
        }
        let index = |at: usize, shift: u32| (at as u32).wrapping_add(shift) as usize;
        let here = index(at, shifts[1]);
        [
            index(above, shifts[0]),
            here - 1,
            here + 1,
            index(below, shifts[2]),
        ]
    }

    #[cold]
    #[inline(never)]
    fn set_up_around(&mut self, at: usize) -> [usize; 4] {
        let stride = 1 << self.stride_bits;
        [at - stride, at - 1, at + 1, at + stride].map(|at| self.index(at))
    }

    #[inline(always)]
    fn index(&mut self, at: usize) -> usize {
        if self.shifts[at / BLOCK] == NONE {
            self.set_up(at / BLOCK);
        }
        self.seen(at)
    }

    #[inline(never)]
    fn set_up(&mut self, block: usize) {
        let (width, height) = (self.grid.width(), self.grid.height());
        let stride = 1 << self.stride_bits;
        let first = block * BLOCK;
        let left = first % stride;
        // Rows of the map in the block, counted from the wall above it.
        let top = (first / stride).max(1);
        let end = (first + BLOCK).div_ceil(stride).min(height + 1);
        let all_wall = left >= width || top >= end;
        if all_wall && self.wall != NONE {
            self.shifts[block] = self.wall.wrapping_sub(first as u32);
            return;
        }
        let start = self.nodes.len();
        self.shifts[block] = (start as u32).wrapping_sub(first as u32);
        // Double the space, but not past the whole map.
        if self.nodes.capacity() == start {
            let whole = self.shifts.len() * BLOCK;
            self.nodes.reserve_exact(start.min(whole - start));
        }
        self.nodes.resize(start + BLOCK, N::cut(0));
        if all_wall {
            self.wall = start as u32;
            return;
        }
        let inline = |cost: usize| {
            if cost as u64 >= N::UNSEEN {
                0
            } else {
                cost as u64
            }
        };
        let node = |cell: Cell, cost: usize| {
            let open = N::UNSEEN | if UNIT { 1 } else { inline(cost) };
            N::cut(if cell == Cell::Open { open } else { 0 })
        };
        let from = (top - 1) * width + left;
        let nodes = &mut self.nodes[start + top * stride + left - first..];
        if stride <= 8 {
            let cells = from..(end - 1) * width;
            let costs = &self.grid.traversal_costs()[cells.clone()];
            let (mut to, mut column) = (0, 0);
            for (&cell, &cost) in self.grid.cells()[cells].iter().zip(costs) {
                nodes[to] = node(cell, cost);
                to += 1;
                column += 1;
                if column == width {
                    column = 0;
                    to += stride - width;
                }
            }
        } else {
            for line in 0..end - top {
                let cells = from + line * width..from + line * width + BLOCK.min(width - left);
                let costs = &self.grid.traversal_costs()[cells.clone()];
                let cells = &self.grid.cells()[cells];
                let nodes = &mut nodes[line * stride..][..cells.len()];
                if !UNIT && self.fits {
                    for (node, &cost) in nodes.iter_mut().zip(costs) {
                        *node = N::cut(cost as u64);
                    }
                } else if !UNIT {
                    for (node, &cost) in nodes.iter_mut().zip(costs) {
                        *node = N::cut(inline(cost));
                    }
                }
                for (node, &cell) in nodes.iter_mut().zip(cells) {
                    let open = N::UNSEEN | if UNIT { 1 } else { (*node).into() };
                    *node = N::cut(if cell == Cell::Open { open } else { 0 });
                }
            }
        }
    }
}

#[derive(Clone, Copy)]
struct Link<E> {
    key: u64,
    estimate: E,
    next: u32,
}

const FEW: usize = 16;

/// Cells of later estimates.
struct Later<E> {
    /// Up to `FEW` cells wait here in order, in a ring between `from` and `to`.
    /// Estimates and keys lie apart because the next pop reads a fresh store.
    estimates: [u64; FEW],
    keys: [u64; FEW],
    from: usize,
    to: usize,
    /// Whether they wait in linked lists instead, each in the slot of the
    /// highest base-64 digit in which its estimate differs from the current one.
    many: bool,
    links: Vec<Link<E>>,
    free: u32,
    slots: Vec<[u32; 64]>,
    occupied: [u64; 11],
    /// Digits of the highest estimate.
    digits: usize,
}

impl<E: Estimate> Later<E> {
    #[inline(always)]
    fn slot(now: u64, estimate: u64) -> (usize, usize) {
        let changed = now ^ estimate;
        if changed < 64 {
            return (0, estimate as usize % 64);
        }
        let digit = changed.ilog2() / 6;
        (digit as usize, (estimate >> (6 * digit)) as usize % 64)
    }

    #[inline(always)]
    fn push(&mut self, now: u64, estimate: u64, key: u64) {
        if self.many {
            self.link(now, estimate, key);
        } else {
            self.insert(now, estimate, key);
        }
    }

    #[inline(always)]
    fn insert(&mut self, now: u64, estimate: u64, key: u64) {
        if self.to - self.from == FEW {
            self.link_all(now);
            return self.link(now, estimate, key);
        }
        let mut at = self.to;
        self.to += 1;
        while at > self.from {
            let (last, last_key) = (self.estimates[(at - 1) % FEW], self.keys[(at - 1) % FEW]);
            if (last, last_key) < (estimate, key) {
                break;
            }
            (self.estimates[at % FEW], self.keys[at % FEW]) = (last, last_key);
            at -= 1;
        }
        (self.estimates[at % FEW], self.keys[at % FEW]) = (estimate, key);
    }

    #[cold]
    #[inline(never)]
    fn link_all(&mut self, now: u64) {
        self.many = true;
        if self.slots.is_empty() {
            self.slots = vec![[NONE; 64]; self.digits];
            self.links.reserve(2 * FEW);
        }
        for at in 0..FEW {
            self.link(now, self.estimates[at], self.keys[at]);
        }
        self.from = self.to;
    }

    #[inline(always)]
    fn link(&mut self, now: u64, estimate: u64, key: u64) {
        let (digit, slot) = Self::slot(now, estimate);
        self.occupied[digit] |= 1 << slot;
        let head = &mut self.slots[digit][slot];
        let link = Link {
            key,
            estimate: E::pack(estimate),
            next: *head,
        };
        if let Some(old) = self.links.get_mut(self.free as usize) {
            *head = self.free;
            self.free = old.next;
            *old = link;
        } else {
            *head = self.links.len() as u32;
            self.links.push(link);
        }
    }

    /// Keeps cells that have been open for longer from passing for fresh ones
    /// a turn later.
    #[cold]
    #[inline(never)]
    fn sweep<N: Node, const UNIT: bool>(&self, blocks: &mut Blocks<N, UNIT>, level: u64) {
        let few = (self.from..self.to).map(|at| self.keys[at % FEW]);
        for key in few.chain(self.links.iter().map(|link| link.key)) {
            let node = blocks.seen((key as u32 >> 1) as usize);
            let node = &mut blocks.nodes[node];
            let word: u64 = (*node).into();
            if (OPEN..N::UNSEEN).contains(&word) && (level - word / 8) % N::TURN >= 2 {
                *node = N::cut((((level - 2) % N::TURN) << 3) | (word % 8));
            }
        }
    }

    /// Moves `now` to the least estimate left and returns the first of its links.
    #[inline(always)]
    fn take(&mut self, now: &mut u64) -> u32 {
        while self.occupied[0] == 0 {
            self.spread(now);
        }
        let slot = self.occupied[0].trailing_zeros();
        self.occupied[0] &= self.occupied[0] - 1;
        if self.occupied[0] == 0 {
            self.many = self.occupied != [0; 11];
        }
        *now = *now & !63 | u64::from(slot);
        std::mem::replace(&mut self.slots[0][slot as usize], NONE)
    }

    /// Moves `now` to the start of the next slot and its links to lower digits.
    #[inline(never)]
    fn spread(&mut self, now: &mut u64) {
        let digit = (self.occupied.iter().position(|&slots| slots != 0)).expect("a cell waits");
        let slot = self.occupied[digit].trailing_zeros();
        self.occupied[digit] &= self.occupied[digit] - 1;
        let old = *now;
        *now = ((old >> (6 * digit)) & !63 | u64::from(slot)) << (6 * digit);
        let mut at = std::mem::replace(&mut self.slots[digit][slot as usize], NONE);
        while let Some(link) = self.links.get_mut(at as usize) {
            let (digit, slot) = Self::slot(*now, link.estimate.unpack(old));
            self.occupied[digit] |= 1 << slot;
            let next = link.next;
            link.next = std::mem::replace(&mut self.slots[digit][slot], at);
            at = next;
        }
    }
}

/// Named, so that every kind of node shares one sort.
fn last_first(a: &u64, b: &u64) -> Ordering {
    b.cmp(a)
}

#[cold]
#[inline(never)]
fn doubled(keys: &[u64]) -> Vec<u64> {
    let mut longer = vec![0; 2 * keys.len()];
    longer[..keys.len()].copy_from_slice(keys);
    longer
}

/// Keys hold the heuristic, row and column from high to low bits, and in the
/// lowest whether the cell was open when it began to wait.
fn search_blocks<N: Node, E: Estimate, const UNIT: bool>(
    grid: &Grid,
    request: SearchRequest,
    price: u64,
) -> SearchResult {
    const FARTHER: u64 = 1 << 32;
    const CLOSER: u64 = FARTHER.wrapping_neg();
    let (start, goal) = (request.start, request.goal);
    let initial_heuristic = manhattan_distance(start, goal);
    let stride_bits = stride_bits(grid);
    let column = |at: usize| at & ((1 << stride_bits) - 1);

    // Small searches keep all but their nodes on the stack.
    let (mut few_shifts, mut many_shifts);
    let count = Blocks::<N, UNIT>::count(grid);
    let shifts = if count <= 64 {
        few_shifts = [NONE; 64];
        &mut few_shifts[..count]
    } else {
        many_shifts = vec![NONE; count];
        &mut many_shifts[..]
    };
    let mut blocks = Blocks::<N, UNIT>::new(grid, shifts, price);
    let from = blocks.position(start.x, start.y);
    let first = blocks.index(from);
    blocks.nodes[first] = N::cut(0);

    // Keys of the current estimate, last one first, and `ready` of them left.
    let (mut short, mut long);
    short = [0u64; 16];
    let mut level = &mut short[..];
    level[0] = (initial_heuristic as u64) << 32 | (from as u64) << 1;
    let mut ready = 1;
    // At price one an estimate stays or rises by two, so one list is enough.
    let (mut short_next, mut long_next);
    short_next = [0u64; 16];
    let mut next = &mut short_next[..];
    let mut waiting = 0;
    let mut later = Later::<E> {
        estimates: [0; FEW],
        keys: [0; FEW],
        from: 0,
        to: 0,
        many: false,
        links: Vec::new(),
        free: NONE,
        slots: Vec::new(),
        occupied: [0; 11],
        digits: ((price + 2) * grid.cell_count() as u64).ilog2() as usize / 6 + 1,
    };
    let mut estimate = initial_heuristic as u64;
    // Counts the estimates that came up. `fresh` masks the direction, and the
    // lowest bit of the level if the last estimate was lower by one.
    let mut level_count = 0u64;
    let mut fresh = 1 << 3 | DIRECTION;
    let mut sweep_at = if price <= N::PRICES {
        u64::MAX
    } else {
        N::TURN - 3
    };
    let mut visited_nodes = 0;
    let watch = BudgetWatch::start(request.budget);
    let check_at = first_budget_check(request.budget);
    let goal_row = goal.y + 1;

    loop {
        let key = if ready > 0 {
            ready -= 1;
            level[ready]
        } else {
            // Closes a cell. False if a better step has closed it since.
            let close = |blocks: &mut Blocks<N, UNIT>, key: u64| {
                let node = blocks.seen((key as u32 >> 1) as usize);
                let node = &mut blocks.nodes[node];
                let word = (*node).into();
                *node = N::cut(word & DIRECTION);
                key & 1 <= word / OPEN
            };
            if UNIT {
                if waiting == 0 {
                    return crate::search::not_found(visited_nodes);
                }
                estimate += 2;
                // Half of the keys can be stale, so sift before the copy.
                for at in 0..std::mem::take(&mut waiting) {
                    let key = next[at];
                    next[ready] = key & !1;
                    ready += usize::from(close(&mut blocks, key));
                }
                if level.len() < ready {
                    long = vec![0; ready.next_power_of_two()];
                    level = &mut long;
                }
                level[..ready].copy_from_slice(&next[..ready]);
                level[..ready].sort_unstable_by(last_first);
                continue;
            } else if later.many {
                let last = estimate;
                let first = later.take(&mut estimate);
                // The ring may have held more cells of the last one.
                if N::COUNTS && estimate != last {
                    level_count += 1;
                    fresh = DIRECTION | u64::from(estimate - last == 1) << 3;
                }
                let mut at = first;
                loop {
                    let link = &mut later.links[at as usize];
                    if ready == level.len() {
                        long = doubled(level);
                        level = &mut long;
                    }
                    level[ready] = link.key & !1;
                    ready += usize::from(close(&mut blocks, link.key));
                    if link.next == NONE {
                        link.next = later.free;
                        break;
                    }
                    at = link.next;
                }
                later.free = first;
                level[..ready].sort_unstable_by(last_first);
                if N::COUNTS && level_count >= sweep_at {
                    sweep_at += N::TURN - 3;
                    later.sweep(&mut blocks, level_count);
                }
                continue;
            } else {
                if later.from == later.to {
                    return crate::search::not_found(visited_nodes);
                }
                let reached = later.estimates[later.from % FEW];
                if N::COUNTS && reached != estimate {
                    level_count += 1;
                    fresh = DIRECTION | u64::from(reached - estimate == 1) << 3;
                    if level_count >= sweep_at {
                        sweep_at += N::TURN - 3;
                        later.sweep(&mut blocks, level_count);
                    }
                }
                estimate = reached;
                let key = later.keys[later.from % FEW];
                later.from += 1;
                if !close(&mut blocks, key) {
                    continue;
                }
                key & !1
            }
        };
        let at = (key as u32 >> 1) as usize;
        let [above, left, right, below] = blocks.around(at);
        let heuristic = key >> 32;

        visited_nodes += 1;
        if heuristic == 0 {
            // Makes room for a long route.
            drop(later);
            // At price one the cost is the length, otherwise no more is known.
            let length = if UNIT {
                estimate as usize
            } else {
                initial_heuristic
            };
            let mut steps = Vec::with_capacity(length + 1);
            append_route(&blocks, start, goal, &mut steps);
            steps.reverse();
            return crate::search::found(
                Path::from_steps_with_cost(steps, estimate as usize)
                    .expect("path contains at least one point"),
                visited_nodes,
            );
        }
        if visited_nodes >= check_at
            && let Err(reason) = watch.check(visited_nodes)
        {
            return Err(crate::search::budget_error(reason));
        }

        let (x, line) = (column(at), at >> stride_bits);
        // Room for two steps toward the goal and four of the next estimate.
        if level.len() < ready + 2 {
            long = doubled(level);
            level = &mut long;
        }
        if UNIT && next.len() < waiting + 4 {
            long_next = doubled(next);
            next = &mut long_next;
        }
        let now = if N::COUNTS { level_count } else { estimate };
        let open = (now << 3 | OPEN) & (N::UNSEEN - 1);
        macro_rules! step {
            ($node:expr, $direction:expr, $change:expr, $closer:expr) => {
                let node = &mut blocks.nodes[$node];
                let word: u64 = (*node).into();
                let closer = $closer;
                let better = if UNIT {
                    word >= if closer { OPEN } else { N::UNSEEN }
                } else {
                    // Unseen, or open since this estimate or the one before.
                    let age = (open | DIRECTION).wrapping_sub(word) & (N::UNSEEN - 1);
                    word >= N::UNSEEN || closer && age & !fresh == 0
                };
                if better {
                    let key = key.wrapping_add($change);
                    let price = if UNIT {
                        1
                    } else if word > N::UNSEEN {
                        word - N::UNSEEN
                    } else {
                        let at = (key as u32 >> 1) as usize;
                        let row = (at >> stride_bits) - 1;
                        grid.traversal_costs()[row * grid.width() + column(at)] as u64
                    };
                    *node = N::cut(if closer {
                        $direction
                    } else {
                        open | $direction
                    });
                    let key = key.wrapping_add(if closer { CLOSER } else { FARTHER | 1 });
                    if closer && price == 1 {
                        level[ready] = key;
                        ready += 1;
                    } else if UNIT {
                        next[waiting] = key;
                        waiting += 1;
                    } else {
                        let entered = estimate + price;
                        let reached = if closer { entered - 1 } else { entered + 1 };
                        later.push(estimate, reached, key);
                    }
                }
            };
        }
        // Tied successors leave the stack in index order: up, left, right, down.
        step!(below, UP, 2 << stride_bits, line < goal_row);
        step!(right, LEFT, 2, x < goal.x);
        step!(left, RIGHT, 2u64.wrapping_neg(), x > goal.x);
        step!(
            above,
            DOWN,
            (2u64 << stride_bits).wrapping_neg(),
            line > goal_row
        );
    }
}

fn append_route<N: Node, const UNIT: bool>(
    blocks: &Blocks<N, UNIT>,
    start: Point,
    mut point: Point,
    steps: &mut Vec<Point>,
) {
    steps.push(point);
    while point != start {
        let node = blocks.nodes[blocks.seen(blocks.position(point.x, point.y))];
        match node.into() & DIRECTION {
            LEFT => point.x -= 1,
            RIGHT => point.x += 1,
            UP => point.y -= 1,
            _ => point.y += 1,
        }
        steps.push(point);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SearchBudget;

    #[test]
    fn matches_astar_across_widths_and_prices() {
        let mut seed = 7u32;
        let mut roll = |sides: usize| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 16) as usize % sides
        };
        for width in [1, 2, 63, 64, 65, 127, 128, 130] {
            for prices in [
                &[1][..],
                &[1, 1, 2, 14],
                &[1, 1, 2, 15],
                &[1, 9, 4094],
                &[1, 9, 4095],
                &[1, 1 << 20, 3 << 20],
            ] {
                let mut grid = Grid::new(width, 11).unwrap();
                for y in 0..11 {
                    for x in 0..width {
                        let point = Point::new(x, y);
                        let price = prices[roll(prices.len())];
                        grid.set_traversal_cost(point, price).unwrap();
                        if width > 1 && roll(4) == 0 {
                            grid.set_cell(point, Cell::Blocked).unwrap();
                        }
                    }
                }
                for _ in 0..12 {
                    let mut end = || Point::new(roll(width), roll(11));
                    let mut request = SearchRequest::new(end(), end());
                    let whole = AStarMemory.search(&grid, request);
                    assert_eq!(whole, AStar.search(&grid, request));
                    let Ok(result) = whole else { continue };
                    let visits = result.stats().visited_nodes;
                    for limit in [visits / 2, visits.saturating_sub(1), visits] {
                        request.budget = SearchBudget::max_expansions(limit);
                        let limited = AStarMemory.search(&grid, request);
                        assert_eq!(limited, AStar.search(&grid, request));
                    }
                }
            }
        }
    }

    #[test]
    fn fallback_preserves_exact_maximum_overflow_and_cutoffs() {
        let mut grid = Grid::new(3, 1).unwrap();
        let trip = SearchRequest::new(Point::new(0, 0), Point::new(2, 0));
        for (toll, cost) in [(usize::MAX - 1, Some(usize::MAX)), (usize::MAX, None)] {
            grid.set_traversal_cost(Point::new(1, 0), toll).unwrap();
            assert!(search_packed(&grid, trip).is_none());
            let result = AStarMemory.search(&grid, trip);
            assert_eq!(result, AStar.search(&grid, trip));
            assert_eq!(result.unwrap().cost(), cost);
            let capped = trip.with_budget(SearchBudget::max_expansions(2));
            assert_eq!(
                AStarMemory.search(&grid, capped),
                AStar.search(&grid, capped)
            );
        }
    }

    #[test]
    fn dear_cells_met_again_after_many_estimates_keep_their_first_price() {
        // A lane runs right and comes back below a row of dear cells. It passes
        // each of them twice, up to 4,200 estimates apart.
        let (width, dear) = (2_100, 20_000);
        let mut grid = Grid::new(width, 4).unwrap();
        for x in 0..width {
            grid.set_cell(Point::new(x, 0), Cell::Blocked).unwrap();
            grid.set_traversal_cost(Point::new(x, 1), 2).unwrap();
            grid.set_traversal_cost(Point::new(x, 2), dear).unwrap();
            grid.set_traversal_cost(Point::new(x, 3), 2).unwrap();
        }
        grid.set_traversal_cost(Point::new(width - 1, 2), 2)
            .unwrap();
        // The goal comes after all dear cells entered from above, and before
        // any entered from below.
        let request = SearchRequest::new(Point::new(0, 1), Point::new(0, 0));
        grid.set_cell(request.goal, Cell::Open).unwrap();
        grid.set_traversal_cost(request.goal, dear + 7_000).unwrap();

        let result = AStarMemory.search(&grid, request).unwrap();
        assert_eq!(result, AStar.search(&grid, request).unwrap());
        assert_eq!(result.cost(), Some(dear + 7_000));
        assert_eq!(result.stats().visited_nodes, 3 * width + 1);

        let door = Point::new(width - 1, 2);
        let atlas = crate::algorithms::astar_door_atlas::DoorAtlas::new(
            &grid,
            request.start,
            request.goal,
            &[door],
        )
        .unwrap();
        let route = atlas.query(&[std::num::NonZeroUsize::new(2)]).unwrap();
        assert_eq!(route.as_ref(), result.path());
    }
}
