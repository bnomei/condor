//! Private candidate: reduce A* scratch memory with packed blocks and
//! compact waiting lists for low traversal prices.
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
    // Anything but a short trip sees much of a small map anyway.
    let nodes = Blocks::<u8, true, true>::count(grid) * BLOCK;
    let whole = nodes <= WHOLE && nodes / 4096 <= manhattan_distance(request.start, request.goal);
    if grid.is_unit_cost() {
        return Some(if whole {
            search_blocks::<u8, Near, true, true>(grid, request, 1)
        } else {
            search_blocks::<u8, Near, true, false>(grid, request, 1)
        });
    }
    // A route enters each cell at most once, so no cost or estimate saturates.
    let price = grid.max_assigned_cost() as u64;
    if price.checked_mul(grid.cell_count() as u64)? >= (usize::MAX / 2) as u64 {
        return None;
    }
    Some(if price <= u8::PRICES {
        if whole {
            search_blocks::<u8, Near, false, true>(grid, request, price)
        } else {
            search_blocks::<u8, Near, false, false>(grid, request, price)
        }
    } else if price <= u16::PRICES
        || grid.cell_count() <= 1 << 17 && price <= u64::from(u32::MAX / 2)
    {
        search_blocks::<u16, Far<u32>, false, false>(grid, request, price)
    } else if price <= u64::from(u32::MAX / 2) {
        search_blocks::<u32, Far<u32>, false, false>(grid, request, price)
    } else {
        search_blocks::<u16, Far<u64>, false, false>(grid, request, price)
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

/// All a search knows about a cell: `UNSEEN | price << SHIFT`, a direction once
/// its cost is final, or `level << 3 | OPEN | direction` in between, with `PAID`
/// if its price is not one. Walls are zero, and so is a price without room.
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
    /// Keeps `OPEN` clear in unseen cells if there is a flag `PAID`.
    const SHIFT: u32 = 0;
    const PAID: u64 = 0;
    /// Levels in a turn.
    const TURN: u64 = Self::UNSEEN >> 3;
    /// Highest price whose wait of up to `price + 1` levels is below a turn.
    const PRICES: u64 = Self::TURN - 2;
    fn cut(word: u64) -> Self;

    /// Marks those of 64 nodes that match an `OPEN` word in all but direction.
    fn open_since(_: &[Self], _: u8) -> u64 {
        unreachable!("only flat maps")
    }

    #[inline(always)]
    fn is_unseen(word: u64) -> bool {
        if Self::PAID == 0 {
            word >= Self::UNSEEN
        } else {
            word & (Self::UNSEEN | OPEN) == Self::UNSEEN
        }
    }
}

/// Tells apart the estimates that wait at the same time.
trait Estimate: Copy {
    fn pack(estimate: u64) -> Self;
    /// The estimate, which is not below `now`.
    fn unpack(self, now: u64) -> u64;
}

macro_rules! node {
    ($word:ty, $counts:expr $(, $item:item)*) => {
        impl Node for $word {
            const UNSEEN: u64 = 1 << (<$word>::BITS - 1);
            const COUNTS: bool = $counts;
            $($item)*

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

node!(
    u8,
    false,
    const SHIFT: u32 = 3;,
    const PAID: u64 = 1 << 7;,
    #[inline(always)]
    fn open_since(nodes: &[u8], open: u8) -> u64 {
        const EACH: u64 = u64::MAX / 0xff;
        let differs = |node: &u8| node & !(DIRECTION as u8) ^ open;
        let nodes: &[u8; 64] = nodes.try_into().expect("half a block");
        if nodes
            .iter()
            .fold(false, |any, node| any | (differs(node) == 0))
        {
            let mut hits = 0;
            for (i, eight) in nodes.as_chunks::<8>().0.iter().enumerate() {
                let differ = u64::from_le_bytes(eight.map(|node| differs(&node)));
                // The top bit of each byte that is zero, moved down and together.
                let zero = (!(((differ & (EACH * 0x7f)) + EACH * 0x7f) | differ) >> 7) & EACH;
                hits |= (zero.wrapping_mul(0x0102_0408_1020_4080) >> 56) << (8 * i);
            }
            return hits;
        }
        0
    }
);
node!(u16, true);
node!(u32, true);
estimate!(u32);
estimate!(u64);

const BLOCK: usize = 128;
/// Most nodes to hold for a whole map from the start.
const WHOLE: usize = 1 << 15;
/// No link, or a block not set up. Shifts are multiples of `BLOCK`.
const NONE: u32 = u32::MAX;

/// Bits of a column in a position: a power of two, with room for a wall.
fn stride_bits(grid: &Grid) -> u32 {
    usize::BITS - grid.width().leading_zeros()
}

/// Nodes of the map with walls all around, by position. Set up in blocks when
/// the search first gets near, so that a short search on a large map pays for
/// little of it. On a `FLAT` map the node of a position has the same index, and
/// is `UNSEEN` without a price until its block is set up.
struct Blocks<'g, N, const UNIT: bool, const FLAT: bool> {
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

impl<'g, N: Node, const UNIT: bool, const FLAT: bool> Blocks<'g, N, UNIT, FLAT> {
    fn count(grid: &Grid) -> usize {
        ((grid.height() + 2) << stride_bits(grid)).div_ceil(BLOCK)
    }

    fn new(grid: &'g Grid, shifts: &'g mut [u32], price: u64) -> Self {
        Self {
            grid,
            nodes: if FLAT {
                vec![N::cut(N::UNSEEN); Self::count(grid) * BLOCK]
            } else {
                Vec::with_capacity(BLOCK * shifts.len().min(8))
            },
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
        if FLAT {
            return at;
        }
        (at as u32).wrapping_add(self.shifts[at / BLOCK]) as usize
    }

    /// Indices of the nodes above, left, right and below.
    #[inline(always)]
    fn around(&mut self, at: usize) -> [usize; 4] {
        let stride = 1 << self.stride_bits;
        let (above, below) = (at - stride, at + stride);
        if FLAT {
            return [above, at - 1, at + 1, below];
        }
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
        if FLAT || self.shifts[at / BLOCK] == NONE {
            self.set_up(at / BLOCK);
        }
        self.seen(at)
    }

    /// Sets up the block of a node, and returns its word.
    #[cold]
    #[inline(never)]
    fn first_look(&mut self, at: usize) -> u64 {
        self.set_up(at / BLOCK);
        self.nodes[at].into()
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
        if !FLAT && all_wall && self.wall != NONE {
            self.shifts[block] = self.wall.wrapping_sub(first as u32);
            return;
        }
        let start = if FLAT { first } else { self.nodes.len() };
        if FLAT {
            self.nodes[first..first + BLOCK].fill(N::cut(0));
        } else {
            self.shifts[block] = (start as u32).wrapping_sub(first as u32);
            // Double the space, but not past the whole map.
            if self.nodes.capacity() == start {
                let whole = self.shifts.len() * BLOCK;
                self.nodes.reserve_exact(start.min(whole - start));
            }
            self.nodes.resize(start + BLOCK, N::cut(0));
        }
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
            let open = N::UNSEEN | if UNIT { 1 } else { inline(cost) } << N::SHIFT;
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
                        *node = N::cut((cost as u64) << N::SHIFT);
                    }
                } else if !UNIT {
                    for (node, &cost) in nodes.iter_mut().zip(costs) {
                        *node = N::cut(inline(cost));
                    }
                }
                for (node, &cell) in nodes.iter_mut().zip(cells) {
                    let open = N::UNSEEN | if UNIT { 1 << N::SHIFT } else { (*node).into() };
                    *node = N::cut(if cell == Cell::Open { open } else { 0 });
                }
            }
        }
    }
}

const FEW: usize = 16;

/// Cells of later estimates, as `position << 1 | open` in the low half of a key.
struct Later<S> {
    /// Up to `FEW` cells wait here in order, in a ring between `from` and `to`.
    /// Estimates and keys lie apart because the next pop reads a fresh store.
    estimates: [u64; FEW],
    keys: [u64; FEW],
    from: usize,
    to: usize,
    /// Whether they wait in `store` instead, from the first time there are more.
    many: bool,
    store: S,
}

impl<S: Store> Later<S> {
    #[inline(always)]
    fn push(&mut self, now: u64, estimate: u64, cell: u32, distance: impl Fn(u32) -> u64) {
        if self.many {
            self.store.push(now, estimate, cell);
        } else {
            self.insert(now, estimate, distance(cell) << 32 | u64::from(cell));
        }
    }

    #[inline(always)]
    fn insert(&mut self, now: u64, estimate: u64, key: u64) {
        if self.to - self.from == FEW {
            self.store_all(now);
            return self.store.push(now, estimate, key as u32);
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
    fn store_all(&mut self, now: u64) {
        self.many = true;
        for at in 0..FEW {
            self.store
                .push(now, self.estimates[at], self.keys[at] as u32);
        }
        self.from = self.to;
    }

    /// Keeps cells that have been open for longer from passing for fresh ones
    /// a turn later.
    #[cold]
    #[inline(never)]
    fn sweep<N: Node, const UNIT: bool, const FLAT: bool>(
        &self,
        blocks: &mut Blocks<N, UNIT, FLAT>,
        level: u64,
    ) {
        let few = (self.from..self.to).map(|at| self.keys[at % FEW] as u32);
        for cell in few.chain(self.store.cells()) {
            let node = blocks.seen((cell >> 1) as usize);
            let node = &mut blocks.nodes[node];
            let word: u64 = (*node).into();
            if (OPEN..N::UNSEEN).contains(&word) && (level - word / 8) % N::TURN >= 2 {
                *node = N::cut((((level - 2) % N::TURN) << 3) | (word % 8));
            }
        }
    }
}

/// Holds any number of cells, unordered within an estimate.
trait Store {
    /// Takes the highest estimate.
    fn new(highest: u64) -> Self;
    /// Has `take` stop at an estimate even if no cell is pushed there.
    fn stop_at(&mut self, estimate: u64);
    fn push(&mut self, now: u64, estimate: u64, cell: u32);
    /// Moves `now` to the least estimate left. False if there is none.
    fn take(&mut self, now: &mut u64) -> bool;
    /// Returns and frees the next up to `FEW` cells of the estimate taken.
    fn run(&mut self) -> Option<&[u32]>;
    /// All cells that wait, and maybe some that did.
    fn cells(&self) -> impl Iterator<Item = u32>;
}

/// Prices of up to `u8::PRICES`, which leave at most 16 estimates to wait for.
/// Each has a list of chunks: `CHUNK` cells and the index of the next chunk.
struct Near {
    chunks: Vec<[u32; CHUNK + 1]>,
    /// Where the next cell of each estimate goes, counted in words. All words
    /// ahead of it in the same chunk are cells, and all later chunks are full.
    ends: [u32; 16],
    /// Same for the chunks that `take` found.
    taken: u32,
    occupied: u32,
    free: u32,
}

const CHUNK: usize = 15;

impl Near {
    /// Returns the first word of a new chunk, ahead of the one that ends here.
    #[inline(never)]
    fn add_chunk(&mut self, slot: usize) -> usize {
        self.occupied |= 1 << slot;
        let next = self.ends[slot];
        let mut at = self.free as usize;
        if let Some(chunk) = self.chunks.get_mut(at) {
            self.free = std::mem::replace(&mut chunk[CHUNK], next);
        } else {
            at = self.chunks.len();
            if self.chunks.capacity() == at {
                self.chunks.reserve_exact((at / 2).max(8));
            }
            let mut chunk = [0; CHUNK + 1];
            chunk[CHUNK] = next;
            self.chunks.push(chunk);
        }
        at * (CHUNK + 1)
    }
}

impl Store for Near {
    fn new(_: u64) -> Self {
        Self {
            chunks: Vec::new(),
            ends: [NONE; 16],
            taken: NONE,
            occupied: 0,
            free: NONE,
        }
    }

    #[inline(always)]
    fn stop_at(&mut self, estimate: u64) {
        self.occupied |= 1 << (estimate % 16);
    }

    #[inline(always)]
    fn push(&mut self, _: u64, estimate: u64, cell: u32) {
        let slot = estimate as usize % 16;
        let mut at = self.ends[slot] as usize;
        // Holds for `NONE`, too.
        if at % (CHUNK + 1) == CHUNK {
            at = self.add_chunk(slot);
        }
        self.chunks[at / (CHUNK + 1)][at % (CHUNK + 1)] = cell;
        self.ends[slot] = at as u32 + 1;
    }

    #[inline(always)]
    fn take(&mut self, now: &mut u64) -> bool {
        if self.occupied == 0 {
            return false;
        }
        let ahead = (self.occupied | self.occupied << 16) >> (*now % 16);
        *now += u64::from(ahead.trailing_zeros());
        let slot = *now as usize % 16;
        self.occupied &= !(1 << slot);
        self.taken = std::mem::replace(&mut self.ends[slot], NONE);
        true
    }

    #[inline(always)]
    fn run(&mut self) -> Option<&[u32]> {
        let end = self.taken as usize;
        let chunk = self.chunks.get_mut(end / (CHUNK + 1))?;
        self.taken = std::mem::replace(&mut chunk[CHUNK], self.free);
        self.free = (end / (CHUNK + 1)) as u32;
        Some(&chunk[..end % (CHUNK + 1)])
    }

    fn cells(&self) -> impl Iterator<Item = u32> {
        // Levels of these prices are estimates, which need no sweep.
        std::iter::empty()
    }
}

#[derive(Clone, Copy)]
struct Link<E> {
    cell: u32,
    next: u32,
    estimate: E,
}

/// Any price. Cells wait in linked lists, each in the slot of the highest
/// base-64 digit in which its estimate differs from the current one.
struct Far<E> {
    links: Vec<Link<E>>,
    free: u32,
    /// The next of the links that `take` found.
    taken: u32,
    slots: Vec<[u32; 64]>,
    occupied: [u64; 11],
    /// Digits of the highest estimate.
    digits: usize,
}

impl<E: Estimate> Far<E> {
    #[inline(always)]
    fn slot(now: u64, estimate: u64) -> (usize, usize) {
        let changed = now ^ estimate;
        if changed < 64 {
            return (0, estimate as usize % 64);
        }
        let digit = changed.ilog2() / 6;
        (digit as usize, (estimate >> (6 * digit)) as usize % 64)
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

impl<E: Estimate> Store for Far<E> {
    fn new(highest: u64) -> Self {
        Self {
            links: Vec::new(),
            free: NONE,
            taken: NONE,
            slots: Vec::new(),
            occupied: [0; 11],
            digits: highest.ilog2() as usize / 6 + 1,
        }
    }

    fn stop_at(&mut self, _: u64) {
        unreachable!("only small prices");
    }

    #[inline(always)]
    fn push(&mut self, now: u64, estimate: u64, cell: u32) {
        if self.slots.is_empty() {
            self.slots = vec![[NONE; 64]; self.digits];
            self.links.reserve(2 * FEW);
        }
        let (digit, slot) = Self::slot(now, estimate);
        self.occupied[digit] |= 1 << slot;
        let head = &mut self.slots[digit][slot];
        let link = Link {
            cell,
            next: *head,
            estimate: E::pack(estimate),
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

    #[inline(always)]
    fn take(&mut self, now: &mut u64) -> bool {
        if self.occupied == [0; 11] {
            return false;
        }
        while self.occupied[0] == 0 {
            self.spread(now);
        }
        let slot = self.occupied[0].trailing_zeros();
        self.occupied[0] &= self.occupied[0] - 1;
        *now = *now & !63 | u64::from(slot);
        self.taken = std::mem::replace(&mut self.slots[0][slot as usize], NONE);
        true
    }

    #[inline(always)]
    fn run(&mut self) -> Option<&[u32]> {
        let link = self.links.get_mut(self.taken as usize)?;
        let freed = std::mem::replace(&mut self.free, self.taken);
        self.taken = std::mem::replace(&mut link.next, freed);
        Some(std::slice::from_ref(&link.cell))
    }

    fn cells(&self) -> impl Iterator<Item = u32> {
        self.links.iter().map(|link| link.cell)
    }
}

/// Named, so that every kind of node shares one sort.
fn last_first(a: &u64, b: &u64) -> Ordering {
    b.cmp(a)
}

#[cold]
#[inline(never)]
fn doubled<T: Copy + Default>(items: &[T]) -> Vec<T> {
    let mut longer = vec![T::default(); 2 * items.len()];
    longer[..items.len()].copy_from_slice(items);
    longer
}

/// Cells that wait are `position << 1 | 1` if they were open when they began to.
fn search_blocks<N: Node, S: Store, const UNIT: bool, const FLAT: bool>(
    grid: &Grid,
    request: SearchRequest,
    price: u64,
) -> SearchResult {
    let (start, goal) = (request.start, request.goal);
    let initial_heuristic = manhattan_distance(start, goal);
    let stride_bits = stride_bits(grid);
    let stride = 1 << stride_bits;
    let column = |at: usize| at & (stride - 1);
    let goal_row = goal.y + 1;
    let distance = |cell: u32| {
        let at = (cell >> 1) as usize;
        (column(at).abs_diff(goal.x) + (at >> stride_bits).abs_diff(goal_row)) as u64
    };

    // Small searches keep all but their nodes on the stack.
    let (mut few_shifts, mut many_shifts);
    let count = Blocks::<N, UNIT, FLAT>::count(grid);
    let shifts = if FLAT {
        &mut []
    } else if count <= 64 {
        few_shifts = [NONE; 64];
        &mut few_shifts[..count]
    } else {
        many_shifts = vec![NONE; count];
        &mut many_shifts[..]
    };
    let mut blocks = Blocks::<N, UNIT, FLAT>::new(grid, shifts, price);
    let from = blocks.position(start.x, start.y);
    let goal_at = blocks.position(goal.x, goal.y);
    let first = blocks.index(from);
    blocks.nodes[first] = N::cut(0);

    // Positions of the current estimate, last one first, and `ready` of them left.
    let (mut short, mut long);
    short = [0u32; 16];
    let mut level = &mut short[..];
    level[0] = from as u32;
    let mut ready = 1;
    // Sorts them, farthest first. Only searches with more than `FEW` cells
    // waiting or without prices need it.
    let mut order = Vec::<u64>::new();
    // At price one an estimate stays or rises by two, so one list is enough.
    let (mut short_next, mut long_next);
    short_next = [0u32; 16];
    let mut next = &mut short_next[..];
    let mut waiting = 0;
    let mut later = Later {
        estimates: [0; FEW],
        keys: [0; FEW],
        from: 0,
        to: 0,
        many: false,
        store: S::new((price + 2) * grid.cell_count() as u64),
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
    // An open cell of the current level.
    let open_at = |level: u64| (level << 3 | OPEN) & (N::UNSEEN - 1);
    let mut open = open_at(if N::COUNTS { 0 } else { estimate });
    // Most cells opened at price one soon get a better step. An estimate lists
    // only the first of them, until `unlisted` is zero. The nodes remember the
    // rest, and `search_nodes` has a bit for each estimate that must look there.
    let most_listed = if FLAT {
        (blocks.nodes.len() / 32).max(2 * FEW)
    } else {
        0
    };
    let mut unlisted = most_listed;
    let mut search_nodes = 0u32;
    let mut visited_nodes = 0;
    let watch = BudgetWatch::start(request.budget);
    let check_at = first_budget_check(request.budget);

    loop {
        let at = if ready > 0 {
            ready -= 1;
            level[ready] as usize
        } else {
            // Closes a cell. False if a better step has closed it since.
            let close = |blocks: &mut Blocks<N, UNIT, FLAT>, cell: u32| {
                let node = blocks.seen((cell >> 1) as usize);
                let node = &mut blocks.nodes[node];
                let word = (*node).into();
                *node = N::cut(word & DIRECTION);
                u64::from(cell & 1) <= word / OPEN
            };
            let last = estimate;
            order.clear();
            let ordered = |cell: u32| distance(cell) << 32 | u64::from(cell >> 1);
            if UNIT {
                if waiting == 0 {
                    return crate::search::not_found(visited_nodes);
                }
                estimate += 2;
                for &cell in &next[..std::mem::take(&mut waiting)] {
                    if close(&mut blocks, cell) {
                        order.push(ordered(cell));
                    }
                }
            } else if later.many {
                if !later.store.take(&mut estimate) {
                    return crate::search::not_found(visited_nodes);
                }
                unlisted = most_listed;
                order.reserve(2 * FEW);
                while let Some(cells) = later.store.run() {
                    for &cell in cells {
                        // Most have found a better step since.
                        if close(&mut blocks, cell) {
                            order.push(ordered(cell));
                        }
                    }
                }
                if FLAT && search_nodes >> (estimate % 16) & 1 != 0 {
                    search_nodes &= !(1 << (estimate % 16));
                    let wanted = open_at(estimate - 2) as u8;
                    for first in (0..blocks.nodes.len()).step_by(64) {
                        let mut hits = N::open_since(&blocks.nodes[first..first + 64], wanted);
                        while hits != 0 {
                            let cell = (first as u32 + hits.trailing_zeros()) << 1;
                            hits &= hits - 1;
                            close(&mut blocks, cell);
                            order.push(ordered(cell));
                        }
                    }
                }
            } else {
                if later.from == later.to {
                    return crate::search::not_found(visited_nodes);
                }
                estimate = later.estimates[later.from % FEW];
                let cell = later.keys[later.from % FEW] as u32;
                later.from += 1;
                unlisted = most_listed;
                level[0] = cell >> 1;
                ready = usize::from(close(&mut blocks, cell));
            }
            // The ring may have held more cells of the last estimate.
            if N::COUNTS && estimate != last {
                level_count += 1;
                fresh = DIRECTION | u64::from(estimate - last == 1) << 3;
                if level_count >= sweep_at {
                    sweep_at += N::TURN - 3;
                    later.sweep(&mut blocks, level_count);
                }
            }
            open = open_at(if N::COUNTS { level_count } else { estimate });
            if !order.is_empty() {
                order.sort_unstable_by(last_first);
                ready = order.len();
                if level.len() < ready {
                    long = vec![0; ready.next_power_of_two()];
                    level = &mut long;
                }
                for (at, &key) in level.iter_mut().zip(&order) {
                    *at = key as u32;
                }
            }
            continue;
        };

        visited_nodes += 1;
        if at == goal_at {
            // Makes room for a long route.
            drop((later, order));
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

        let [above, left, right, below] = blocks.around(at);
        let (x, line) = (column(at), at >> stride_bits);
        // An unseen cell at price one.
        let new = N::UNSEEN | 1 << N::SHIFT;
        // Room for two steps toward the goal and four of the next estimate.
        if level.len() < ready + 2 {
            long = doubled(level);
            level = &mut long;
        }
        if UNIT && next.len() < waiting + 4 {
            long_next = doubled(next);
            next = &mut long_next;
        }
        macro_rules! step {
            ($node:expr, $direction:expr, $to:expr, $closer:expr) => {
                'step: {
                    let mut word: u64 = blocks.nodes[$node].into();
                    if FLAT && word == N::UNSEEN {
                        word = blocks.first_look($node);
                    }
                    let closer = $closer;
                    if UNIT {
                        if closer && word >= OPEN {
                            blocks.nodes[$node] = N::cut($direction);
                            level[ready] = $to as u32;
                            ready += 1;
                        } else if word >= N::UNSEEN {
                            blocks.nodes[$node] = N::cut(open | $direction);
                            next[waiting] = ($to as u32) << 1 | 1;
                            waiting += 1;
                        }
                        break 'step;
                    }
                    // Open since this estimate or the one before.
                    let age = (open | DIRECTION).wrapping_sub(word) & (N::UNSEEN - 1);
                    let recent = age & !fresh == 0;
                    let unseen = N::is_unseen(word);
                    // Most steps enter at price one, and either stay in the estimate
                    // or need no list.
                    if FLAT && closer && (word == new || recent && word < N::PAID) {
                        blocks.nodes[$node] = N::cut($direction);
                        level[ready] = $to as u32;
                        ready += 1;
                    } else if FLAT && !closer && word == new && unlisted == 0 {
                        blocks.nodes[$node] = N::cut(open | $direction);
                    } else if unseen || closer && recent {
                        let to = $to;
                        let price = if unseen && word > N::UNSEEN {
                            (word - N::UNSEEN) >> N::SHIFT
                        } else if word < N::PAID {
                            1
                        } else {
                            let row = (to >> stride_bits) - 1;
                            grid.traversal_costs()[row * grid.width() + column(to)] as u64
                        };
                        blocks.nodes[$node] = N::cut(if closer {
                            $direction
                        } else {
                            open | $direction | if price == 1 { 0 } else { N::PAID }
                        });
                        let cell = (to as u32) << 1 | u32::from(!closer);
                        if closer && price == 1 {
                            level[ready] = to as u32;
                            ready += 1;
                        } else if FLAT && !closer && price == 1 {
                            unlisted -= 1;
                            if unlisted == 0 {
                                search_nodes |= 1 << ((estimate + 2) % 16);
                                later.store.stop_at(estimate + 2);
                            }
                            later.push(estimate, estimate + 2, cell, distance);
                        } else {
                            let entered = estimate + price;
                            let reached = if closer { entered - 1 } else { entered + 1 };
                            later.push(estimate, reached, cell, distance);
                        }
                    }
                }
            };
        }
        // Tied successors leave the stack in index order: up, left, right, down.
        step!(below, UP, at + stride, line < goal_row);
        step!(right, LEFT, at + 1, x < goal.x);
        step!(left, RIGHT, at - 1, x > goal.x);
        step!(above, DOWN, at - stride, line > goal_row);
    }
}

fn append_route<N: Node, const UNIT: bool, const FLAT: bool>(
    blocks: &Blocks<N, UNIT, FLAT>,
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
    fn paid_detour_matches_astar_across_the_flat_map_limit() {
        // A row just behind the start is the only way around the barrier.
        // With a stride of 128, two padding rows bring 254 rows to 32K nodes.
        for height in [254, 255] {
            let mut grid = Grid::new(93, height).unwrap();
            for y in 1..height {
                grid.set_cell(Point::new(71, y), Cell::Blocked).unwrap();
            }
            let trip = SearchRequest::new(Point::new(2, 1), Point::new(92, height - 1));
            grid.set_traversal_cost(trip.goal, 14).unwrap();
            assert_eq!(AStarMemory.search(&grid, trip), AStar.search(&grid, trip));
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
