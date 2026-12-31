//! Private single-landmark index for repeated weighted four-way searches.
//!
//! The merge tree supplies a cost bound, not a route. A query returns the
//! landmark tree path only if both branches meet at the required floor;
//! otherwise the bound guides A*. If both endpoints lie outside the landmark
//! component, `AStarMemory` searches without that bound.
//! Unit tests for this `grid_preprocessing` candidate: `just test-grid-lib floor_landmark`.

use std::{
    cmp::Reverse,
    collections::BinaryHeap,
    hint::select_unpredictable,
    ops::{Add, Not, Sub},
};

use super::{astar_memory::AStarMemory, jps_cardinal::manhattan_distance};
use crate::{Cell, Grid, GridSearchError, Path, Pathfinder, Point, SearchOutcome, SearchRequest};

/// Borrows one unchanged grid. Rebuild after editing walkability or entry costs.
pub(super) struct FloorLandmark<'a> {
    grid: &'a Grid,
    index: Index,
}

enum Index {
    /// Twice the sum of all open tolls stays below `FAR`, and with it every
    /// floor and every f of a guided search. There are fewer than 2^31 cells.
    Narrow(Tables<u32, u32>),
    /// The same bound with 64-bit sums.
    Long(Tables<u64, usize>),
    /// Grid owns a `Vec<usize>` of tolls. Even on 64-bit, n < 2^60, so a simple
    /// path, two potentials plus an entry, and g + h all fit below `FAR`.
    Wide(Tables<u128, usize>),
}

trait Word: Copy + Ord + Add<Output = Self> + Sub<Output = Self> + Not<Output = Self> {
    /// Above every sum, cell and basin.
    const FAR: Self;
    fn cut(value: usize) -> Self;
    fn wide(self) -> u128;
    fn at(self) -> usize {
        self.wide() as usize
    }
}

macro_rules! word {
    ($($word:ty)*) => {$(
        impl Word for $word {
            const FAR: Self = Self::MAX;
            fn cut(value: usize) -> Self {
                value as Self
            }
            fn wide(self) -> u128 {
                self as u128
            }
        }
    )*};
}
word!(u32 u64 usize u128);

/// Cost and priority encodings for landmark construction and guided search.
trait Sum: Word {
    /// Least A first, then least cell.
    type Entry: Ord;
    fn entry(self, u: usize) -> Self::Entry;
    fn settle(entry: Self::Entry) -> (Self, usize);
    /// Least f first, then greatest g, then least cell.
    type Label: Ord + Copy;
    fn label(self, g: usize, u: usize) -> Self::Label;
    fn expand(label: Self::Label) -> (usize, usize);
}

impl Sum for u32 {
    type Entry = u64;
    fn entry(self, u: usize) -> u64 {
        u64::from(self) << 32 | u as u64
    }
    fn settle(entry: u64) -> (Self, usize) {
        ((entry >> 32) as u32, entry as u32 as usize)
    }
    type Label = u128;
    fn label(self, g: usize, u: usize) -> u128 {
        u128::from(self) << 64 | u128::from(!(g as u32)) << 32 | u as u128
    }
    fn expand(label: u128) -> (usize, usize) {
        (!((label >> 32) as u32) as usize, label as u32 as usize)
    }
}

macro_rules! sum {
    ($($word:ty)*) => {$(
        impl Sum for $word {
            type Entry = (Self, usize);
            fn entry(self, u: usize) -> Self::Entry {
                (self, u)
            }
            fn settle(entry: Self::Entry) -> (Self, usize) {
                entry
            }
            type Label = (Self, Reverse<usize>, usize);
            fn label(self, g: usize, u: usize) -> Self::Label {
                (self, Reverse(g), u)
            }
            fn expand((_, Reverse(g), u): Self::Label) -> (usize, usize) {
                (g, u)
            }
        }
    )*};
}
sum!(u64 u128);

/// `T` holds sums of tolls, `I` cells, basins and single walks.
struct Tables<T, I> {
    /// F: cost to the landmark, excluding the departing cell.
    cost: Vec<T>,
    /// The open neighbors in row-major order, one bit each, and above them the
    /// way of the next physical step to the landmark.
    ways: Vec<u8>,
    /// Highest floor among the edges of each cell. Following these edges ends
    /// in the basin's best edge and never crosses a lower floor on the way.
    exit: Vec<T>,
    basin: Vec<I>,
    /// Kruskal merge tree of the basins, distinct from the physical steps in
    /// `ways`. Each losing representative records the merge floor and its parent.
    up: Vec<(T, I)>,
}

/// Where the tree step starts in `ways`.
const TOWARD: u32 = 4;

/// Neighbors in row-major order, so the opposite of `way` is `3 - way`.
#[inline(always)]
fn gaps(width: usize) -> [usize; 4] {
    [width.wrapping_neg(), usize::MAX, 1, width]
}

#[inline(always)]
fn step(u: usize, way: u8, width: usize) -> usize {
    u.wrapping_add(gaps(width)[usize::from(way & 3)])
}

#[inline(always)]
fn shift(p: Point, way: u8) -> Point {
    const TURNS: &[(usize, usize); 4] = &[(0, usize::MAX), (usize::MAX, 0), (1, 0), (0, 1)];
    let (x, y) = TURNS[usize::from(way & 3)];
    Point::new(p.x.wrapping_add(x), p.y.wrapping_add(y))
}

#[inline(always)]
fn each_way(u: usize, ways: u8, width: usize, mut visit: impl FnMut(u8, usize)) {
    for way in 0..4 {
        if ways >> way & 1 != 0 {
            visit(way, step(u, way, width));
        }
    }
}

/// Buffers directions until the path length is known. Only steps beyond the
/// first 256 need a separate allocation.
struct Trail {
    near: [u8; 256],
    far: Vec<u8>,
}

impl Trail {
    fn new() -> Self {
        Self {
            near: [0; 256],
            far: Vec::new(),
        }
    }

    #[inline(always)]
    fn put(&mut self, at: usize, way: u8) {
        match self.near.get_mut(at) {
            Some(slot) => *slot = way,
            None => self.far.push(way),
        }
    }

    /// Go the first `left` ways from `p`, then the others up to `len` against
    /// their direction, last one first.
    fn path(&mut self, mut p: Point, left: usize, len: usize, price: usize) -> Option<Path> {
        if len > self.near.len() {
            self.far.splice(..0, self.near);
        }
        let ways = self.near.get(..len).unwrap_or(&self.far);
        let (along, against) = ways.split_at(left);
        let mut steps = Vec::with_capacity(len + 1);
        steps.push(p);
        steps.extend(along.iter().map(|&way| {
            p = shift(p, way);
            p
        }));
        steps.extend(against.iter().rev().map(|&way| {
            p = shift(p, 3 - way);
            p
        }));
        Path::from_steps_with_cost(steps, price).ok()
    }
}

fn open_ways(grid: &Grid) -> Vec<u8> {
    fn mark(ways: &mut [u8], cells: &[Cell], way: u8) {
        for (ways, &cell) in ways.iter_mut().zip(cells) {
            *ways |= u8::from(cell == Cell::Open) << way;
        }
    }
    let (width, cells) = (grid.width(), grid.cells());
    let mut ways = vec![0; cells.len()];
    mark(&mut ways[width..], cells, 0);
    mark(&mut ways, &cells[width..], 3);
    for (ways, cells) in ways.chunks_mut(width).zip(cells.chunks(width)) {
        mark(&mut ways[1..], cells, 1);
        mark(ways, &cells[1..], 2);
    }
    for (ways, &cell) in ways.iter_mut().zip(cells) {
        *ways *= u8::from(cell == Cell::Open);
    }
    ways
}

/// Bounds on each open toll and on the sum of them all, which no simple path
/// exceeds. Grid's own bound survives edits and walls, so look at the tolls
/// themselves unless it already allows the short ring and narrow sums. Walls
/// count as one: then the sum bounds the number of cells too.
fn tolls(grid: &Grid) -> (usize, u128) {
    let most = grid.max_assigned_cost();
    let sum = most as u128 * grid.cell_count() as u128;
    if most < 64 && 2 * sum < u32::FAR as u128 {
        return (most, sum);
    }
    let cells = grid.cells().iter().zip(grid.traversal_costs());
    let (most, sum) = cells.fold((0, 0u64), |(most, sum), (&cell, &toll)| {
        let toll = if cell == Cell::Open { toll } else { 1 };
        (most | toll, sum.wrapping_add(toll as u64))
    });
    // Fewer than 2^31 tolls below 2^31 cannot wrap the sum.
    if (most | grid.cell_count()) >> 31 == 0 {
        (most, u128::from(sum))
    } else {
        (most, most as u128 * grid.cell_count() as u128)
    }
}

/// Waiting cells, cheapest A first. Cells of equal A come in any order.
trait Queue<T, I> {
    /// Enqueues `v` only on first discovery. Later offers must preserve its link.
    fn push(&mut self, links: &mut [I], new: bool, a: T, v: usize);
    fn pop(&mut self, links: &[I]) -> Option<(T, usize)>;
}

/// For tolls below `64 * WORDS`, a power of two: the A of waiting cells differ
/// by less, so there is one list per remainder, linked through storage that a
/// waiting cell does not use. A bit marks each list in use.
struct Ring<T, I, const WORDS: usize> {
    now: T,
    next: I,
    waiting: usize,
    due: [u64; WORDS],
    heads: [[I; 64]; WORDS],
}

impl<T: Word, I: Word, const WORDS: usize> Ring<T, I, WORDS> {
    fn new() -> Self {
        Self {
            now: T::cut(0),
            next: I::FAR,
            waiting: 0,
            due: [0; WORDS],
            heads: [[I::FAR; 64]; WORDS],
        }
    }
}

impl<T: Word, I: Word, const WORDS: usize> Queue<T, I> for Ring<T, I, WORDS> {
    #[inline(always)]
    fn push(&mut self, links: &mut [I], new: bool, a: T, v: usize) {
        let (word, bit) = (a.at() / 64 % WORDS, a.at() % 64);
        let (head, link) = (&mut self.heads[word][bit], &mut links[v]);
        let first = *head;
        *head = select_unpredictable(new, I::cut(v), first);
        *link = select_unpredictable(new, first, *link);
        self.due[word] |= u64::from(new) << bit;
        self.waiting += usize::from(new);
    }

    #[inline(always)]
    fn pop(&mut self, links: &[I]) -> Option<(T, usize)> {
        if self.next == I::FAR {
            if self.waiting == 0 {
                return None;
            }
            let from = self.now.at();
            let mut word = from / 64 % WORDS;
            let mut bits = self.due[word] & (u64::MAX << (from % 64));
            while bits == 0 {
                word = (word + 1) % WORDS;
                bits = self.due[word];
            }
            let bit = bits.trailing_zeros() as usize;
            self.due[word] ^= 1 << bit;
            let skip = (word * 64 + bit).wrapping_sub(from) % (64 * WORDS);
            self.now = self.now + T::cut(skip);
            self.next = std::mem::replace(&mut self.heads[word][bit], I::FAR);
        }
        self.waiting -= 1;
        let u = self.next.at();
        self.next = links[u];
        Some((self.now, u))
    }
}

impl<T: Sum, I: Word> Queue<T, I> for BinaryHeap<Reverse<T::Entry>> {
    fn push(&mut self, _: &mut [I], new: bool, a: T, v: usize) {
        if new {
            self.push(Reverse(a.entry(v)));
        }
    }

    fn pop(&mut self, _: &[I]) -> Option<(T, usize)> {
        self.pop().map(|Reverse(first)| T::settle(first))
    }
}

impl<T: Sum, I: Word> Tables<T, I> {
    /// `most` bounds every open toll, so a ring larger than `most` cannot alias
    /// two distinct pending costs. Larger bounds select a heap.
    fn new(grid: &Grid, root: usize, most: usize) -> Self {
        match most {
            0..64 => Self::build(grid, root, Ring::<T, I, 1>::new()),
            64..1024 => Self::build(grid, root, Ring::<T, I, 16>::new()),
            _ => Self::build(grid, root, BinaryHeap::new()),
        }
    }

    fn build(grid: &Grid, root: usize, mut queue: impl Queue<T, I>) -> Self {
        let (n, width) = (grid.cell_count(), grid.width());
        let toll = |u: usize| T::cut(grid.traversal_costs()[u]);
        let mut ways = open_ways(grid);
        let mut cost = vec![T::FAR; n];
        let mut exit = vec![T::cut(0); n];
        // Settled cells in order.
        let mut order = vec![I::cut(0); n];
        let mut settled = 0;
        // Links of the waiting cells, then the best neighbor of each cell.
        let mut basin = vec![I::FAR; n];
        cost[root] = T::cut(0);
        queue.push(&mut basin, true, toll(root), root);
        // Pop by A = F + own toll. Every offer to v adds the same w(v), so the
        // first popped neighbor fixes A(v). An equal offer can still change the
        // step toward the landmark to the earlier neighbor in row-major order.
        while let Some((a, u)) = queue.pop(&basin) {
            let mut best = (T::cut(0), u);
            each_way(u, ways[u], width, |way, v| {
                let (known, old) = (cost[v], ways[v]);
                let new = known == T::FAR;
                let back = (3 - way) << TOWARD;
                let nearer = new | (known == a) & (back < old & 3 << TOWARD);
                ways[v] = select_unpredictable(nearer, old & !(3 << TOWARD) | back, old);
                let f = known.min(a);
                cost[v] = f;
                queue.push(&mut basin, new, a + toll(v), v);
                if f >= best.0 {
                    best = (f, v);
                }
            });
            basin[u] = I::cut(best.1);
            exit[u] = cost[u] + best.0;
            order[settled] = I::cut(u);
            settled += 1;
        }
        drop(queue);

        // Floors never fall along the best edges, and ties go by cell, so each
        // chain ends in one edge that is best for both ends: a basin. Finished
        // cells hold the complement of its number, above any cell index.
        let mut basins = 0;
        for v in order[..settled].iter().rev().map(|v| v.at()) {
            let next = basin[v];
            if next < !next && basin[next.at()] > !basin[next.at()] {
                basin[v] = basin[next.at()];
                continue;
            }
            let mut u = v;
            let done = loop {
                let next = basin[u];
                if next > !next {
                    break next;
                }
                if basin[next.at()].at() == u {
                    basins += 1;
                    break !I::cut(basins - 1);
                }
                u = next.at();
            };
            let mut u = v;
            while basin[u] < !basin[u] {
                u = std::mem::replace(&mut basin[u], done).at();
            }
        }
        drop(order);
        // For consecutive edges between the same basins only the highest
        // floor can affect the merge threshold.
        let mut edges = Vec::new();
        for (way, gap) in [(2, 1), (3, width)] {
            let pairs = ways.iter().zip(&basin).zip(&basin[gap..]);
            for (v, ((ways, a), b)) in pairs.enumerate() {
                if ways >> way & u8::from(a != b) == 0 {
                    continue;
                }
                let (floor, sides) = (cost[v] + cost[v + gap], (!*a, !*b));
                match edges.last_mut() {
                    Some((most, last)) if *last == sides => *most = floor.max(*most),
                    _ => edges.push((floor, sides)),
                }
            }
        }
        for basin in &mut basin {
            *basin = !*basin;
        }
        edges.sort_unstable_by_key(|edge| Reverse(edge.0));
        let mut up: Vec<_> = (0..basins).map(|b| (T::cut(0), I::cut(b))).collect();
        let mut size = vec![I::cut(1); basins];
        let find = |up: &[(T, I)], mut u: usize| {
            while up[u].1.at() != u {
                u = up[u].1.at();
            }
            u
        };
        for (floor, (u, v)) in edges {
            let (mut u, mut v) = (find(&up, u.at()), find(&up, v.at()));
            if u != v {
                if size[u] > size[v] {
                    std::mem::swap(&mut u, &mut v);
                }
                // Never compress away an earlier threshold. Doubling bounds
                // both construction and ancestor walks by log2(n) per find.
                up[u] = (floor, I::cut(v));
                size[v] = size[v] + size[u];
            }
        }
        Self {
            cost,
            ways,
            exit,
            basin,
            up,
        }
    }

    fn height(&self, grid: &Grid, u: usize) -> T {
        self.cost[u] + self.cost[u] + T::cut(grid.traversal_costs()[u])
    }

    /// Level of the first common component. Each side leaves its cell by its
    /// best edge at most. Links between basins are nonincreasing toward the
    /// root, which alone has level zero. Equal levels may merge in any order:
    /// the first threshold connecting the two leaves is unchanged.
    #[inline(always)]
    fn floor(&self, grid: &Grid, a: usize, b: usize) -> T {
        if a == b {
            return self.height(grid, a);
        }
        let exit = self.exit[a].min(self.exit[b]);
        let (mut a, mut b) = (self.basin[a].at(), self.basin[b].at());
        let mut floor = exit;
        while a != b {
            if self.up[a].0 < self.up[b].0 {
                std::mem::swap(&mut a, &mut b);
            }
            let (level, next) = self.up[a];
            floor = level;
            a = next.at();
        }
        floor.min(exit)
    }

    /// Follow the tree from `u` down to the floor and extend the trail. Return
    /// the cell there and the new length, or nothing if a step overshoots.
    #[inline(always)]
    fn climb(
        &self,
        grid: &Grid,
        mut u: usize,
        floor: T,
        trail: &mut Trail,
        mut len: usize,
    ) -> Option<(usize, usize)> {
        let cells = self.cost.len();
        let (cost, ways) = (&self.cost[..cells], &self.ways[..cells]);
        let tolls = &grid.traversal_costs()[..cells];
        let gaps = gaps(grid.width());
        let (mut last, mut gap) = (0, gaps[0]);
        loop {
            let height = cost[u] + cost[u] + T::cut(tolls[u]);
            if height <= floor {
                return (height == floor).then_some((u, len));
            }
            let way = ways[u] >> TOWARD;
            if way != last {
                (last, gap) = (way, gaps[usize::from(way & 3)]);
            }
            trail.put(len, way);
            len += 1;
            u = u.wrapping_add(gap);
        }
    }

    /// Tight steps strictly decrease H = F + A. The physical tree path costs
    /// F(a) + A(b) - H(common ancestor). Stop at the quoted floor on both
    /// sides; a different vertex or an overshoot requires actual search.
    fn certified(&self, grid: &Grid, a: usize, b: usize, floor: T, price: usize) -> Option<Path> {
        let mut trail = Trail::new();
        let (join, left) = self.climb(grid, a, floor, &mut trail, 0)?;
        let (other, len) = self.climb(grid, b, floor, &mut trail, left)?;
        if other != join {
            return None;
        }
        trail.path(grid.point_from_index(a), left, len, price)
    }

    fn query(&self, grid: &Grid, request: SearchRequest) -> Result<Option<Path>, GridSearchError> {
        let a = grid.index_of(request.start).unwrap();
        let b = grid.index_of(request.goal).unwrap();
        if (self.cost[a] == T::FAR) != (self.cost[b] == T::FAR) {
            return Ok(None);
        }
        if self.cost[a] == T::FAR {
            // Both endpoints outside the landmark component: no bound.
            return Ok(match AStarMemory.search(grid, request)? {
                SearchOutcome::Found { path, .. } => Some(path),
                _ => None,
            });
        }
        let floor = self.floor(grid, a, b);
        let Ok(price) = usize::try_from(self.quote(grid, a, b, floor).wide()) else {
            return Ok(None);
        };
        if let Some(path) = self.certified(grid, a, b, floor, price) {
            return Ok(Some(path));
        }
        Ok(self.guide(grid, a, b))
    }

    /// Reduced step u -> v costs H(v) - (F(u) + F(v)). The lowest edge floor
    /// on any walk therefore bounds its total reduced climb from below. Undo
    /// the potential; do not add overlapping bounds.
    fn quote(&self, grid: &Grid, u: usize, b: usize, floor: T) -> T {
        let sum = self.cost[u] + self.cost[b] + T::cut(grid.traversal_costs()[b]);
        sum.max(floor) - floor
    }

    fn guide(&self, grid: &Grid, a: usize, b: usize) -> Option<Path> {
        // The floor between b and each basin, for every estimate. Start with
        // the merges above b's own basin, up to the root. Every other basin
        // merges into one of those.
        let mut floors = vec![T::cut(0); self.up.len()];
        let mut basin = self.basin[b].at();
        let mut floor = self.exit[b];
        while floors[basin] == T::cut(0) {
            floors[basin] = floor;
            let (level, next) = self.up[basin];
            floor = floor.min(level);
            basin = next.at();
        }
        for basin in 0..floors.len() {
            self.reach(&mut floors, basin);
        }
        guided::<T, I>(grid, &self.ways, a, b, |u| {
            if u == b {
                return T::cut(0);
            }
            let floor = self.exit[u].min(floors[self.basin[u].at()]);
            self.quote(grid, u, b, floor)
        })
    }

    fn reach(&self, floors: &mut [T], basin: usize) -> T {
        if floors[basin] == T::cut(0) {
            let (level, next) = self.up[basin];
            floors[basin] = level.min(self.reach(floors, next.at()));
        }
        floors[basin]
    }
}

impl<'a> FloorLandmark<'a> {
    pub const CANDIDATE_ID: &'static str = "grid-preprocessing/floor-landmark";

    /// Returns `None` for a blocked or out-of-bounds landmark.
    pub(super) fn new(grid: &'a Grid, root: Point) -> Option<Self> {
        grid.traversal_cost(root)?;
        let root = grid.index_of(root)?;
        let (most, sum) = tolls(grid);
        let index = if 2 * sum < u32::FAR as u128 {
            Index::Narrow(Tables::new(grid, root, most))
        } else if 2 * sum < u64::FAR as u128 {
            Index::Long(Tables::new(grid, root, most))
        } else {
            Index::Wide(Tables::new(grid, root, most))
        };
        Some(Self { grid, index })
    }

    /// Returns a cheapest representable path, not necessarily A*'s choice on
    /// ties. Queries have no budget or visit count. Invalid endpoints are errors.
    pub(super) fn query(&self, start: Point, goal: Point) -> Result<Option<Path>, GridSearchError> {
        let request = SearchRequest::new(start, goal);
        crate::search::validate_request(self.grid, request)?;
        match &self.index {
            Index::Narrow(tables) => tables.query(self.grid, request),
            Index::Long(tables) => tables.query(self.grid, request),
            Index::Wide(tables) => tables.query(self.grid, request),
        }
    }
}

/// Keeps one label outside the heap. Each pop compares it with the heap minimum.
struct Pile<K> {
    heap: BinaryHeap<Reverse<K>>,
    hand: Option<K>,
}

impl<K: Ord + Copy> Pile<K> {
    #[inline(always)]
    fn push(&mut self, label: K) {
        if let Some(hand) = self.hand.replace(label) {
            self.hand = Some(hand.min(label));
            self.heap.push(Reverse(hand.max(label)));
        }
    }

    #[inline(always)]
    fn pop(&mut self) -> Option<K> {
        let Some(hand) = self.hand.take() else {
            return self.heap.pop().map(|Reverse(first)| first);
        };
        match self.heap.peek_mut() {
            Some(mut first) if first.0 < hand => Some(std::mem::replace(&mut first.0, hand)),
            _ => Some(hand),
        }
    }
}

/// Unlimited A*, ordering by f, then smaller h, then row-major index. A
/// first label of exactly MAX is valid, unlike an overflowing prefix.
fn guided<T: Sum, I: Word>(
    grid: &Grid,
    ways: &[u8],
    a: usize,
    b: usize,
    estimate: impl Fn(usize) -> T,
) -> Option<Path> {
    let goal = grid.point_from_index(b);
    let label = |u, p, g: usize| {
        let h = estimate(u).max(T::cut(manhattan_distance(p, goal)));
        (T::cut(g) + h).label(g, u)
    };
    let mut best = vec![I::cut(0); grid.cell_count()];
    // The way back to the parent, or 4 without any label.
    let mut parent = vec![4u8; grid.cell_count()];
    parent[a] = 0;
    let mut pile = Pile {
        heap: BinaryHeap::new(),
        hand: Some(label(a, grid.point_from_index(a), 0)),
    };
    while let Some(first) = pile.pop() {
        let (g, u) = T::expand(first);
        if g != best[u].at() {
            continue;
        }
        if u == b {
            let (mut trail, mut len) = (Trail::new(), 0);
            let mut cursor = b;
            while cursor != a {
                trail.put(len, parent[cursor]);
                len += 1;
                cursor = step(cursor, parent[cursor], grid.width());
            }
            return trail.path(grid.point_from_index(a), 0, len, g);
        }
        let p = grid.point_from_index(u);
        each_way(u, ways[u], grid.width(), |way, v| {
            if let Some(next) = g.checked_add(grid.traversal_costs()[v])
                && (parent[v] == 4) | (next < best[v].at())
            {
                best[v] = I::cut(next);
                parent[v] = 3 - way;
                pile.push(label(v, shift(p, way), next));
            }
        });
    }
    None
}

#[cfg(test)]
mod tests;
