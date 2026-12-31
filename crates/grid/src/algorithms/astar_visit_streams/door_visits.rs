//! Live Manhattan A* expansion ranks for a fixed trip with one to eight doors.
//!
//! Each source (the start or the last door crossed) supplies a sorted stream
//! of offers. A quote adjusts the streams for current tolls and counts each
//! cell once, even when several sources offer it before the goal.

use std::{cmp::Ordering, ops::Range};

use super::{
    BinaryHeap, BudgetExhausted, Cell, Grid, GridSearchError, NonZeroUsize, Path, Point, Reverse,
    SearchRequest, SearchResult, UNSEEN, manhattan_distance, search,
};

const SOURCES: usize = 9;
type Cuts = [usize; SOURCES];
// Nonzero preorder ranks shared by all sources. Each completed token ends at a gate where
// every incoming field stopped. Zero padding sorts a proper prefix first.
type Word = [usize; SOURCES];
type Key = (usize, Word);

/// An owned four-way [`crate::AStar`] trip with one to eight editable doors.
///
/// Reuse the session across door configurations. [`Self::quote`] reports
/// expansion ranks and outcomes under expansion caps. For independent path
/// previews without visit counts or caps, see [`crate::DoorAtlas`].
pub struct DoorVisits {
    grid: Grid,
    trip: SearchRequest,
    doors: Vec<Point>,
    index: Option<Index>,
}

/// Invalid input to [`DoorVisits::new`] or [`DoorVisits::edit`].
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum DoorVisitsError {
    /// An endpoint is blocked or outside the grid.
    #[error(transparent)]
    Endpoint(GridSearchError),
    /// The trip needs one to eight doors.
    #[error("expected one to eight doors")]
    InvalidDoorCount,
    /// A door is repeated, outside the grid or at an endpoint.
    #[error("invalid door at {0:?}")]
    InvalidDoor(Point),
    /// An edit did not supply exactly one state per door.
    #[error("expected one state per door in the original order")]
    WrongDoorCount,
}

struct Index {
    sources: Vec<Source>,
    records: Records,
    source_bits: u32, // zero when links use the exact number of sources as radix
    shared: Shared,
    max_sum: usize,
}

enum Records {
    Small(Table<u16>),
    Mixed(Table<u32, u16>),
    Medium(Table<u32>),
    Wide(Table<usize>),
}

struct Table<W, C = W> {
    entries: Vec<Entry<W, C>>, // one span per source, sorted by (estimate, word)
    heads: Vec<W>,             // cell -> its last entry
}

// Only the nominal flood and its records use compact slots. Heap priorities
// compare (estimate, distance, cell); the small form fits in one integer.
trait Slot: Copy + Ord + TryFrom<usize> + TryInto<usize> {
    const NONE: Self;
    type Priority: Ord;
    fn priority(self, h: Self, v: Self) -> Self::Priority;
    fn unpack(key: Self::Priority) -> (Self, usize);
    fn pack(i: usize) -> Self {
        Self::try_from(i).ok().unwrap()
    }
    fn get(self) -> usize {
        self.try_into().ok().unwrap()
    }
    fn index(self) -> Option<usize> {
        (self != Self::NONE).then(|| self.get())
    }
}

impl Slot for u16 {
    const NONE: Self = u16::MAX;
    type Priority = u64;
    fn priority(self, h: Self, v: Self) -> u64 {
        (self as u64) << 32 | (h as u64) << 16 | v as u64
    }
    fn unpack(key: u64) -> (Self, usize) {
        ((key >> 32) as u16, key as u16 as usize)
    }
}

impl Slot for u32 {
    const NONE: Self = u32::MAX;
    type Priority = (u32, u32, u32);
    fn priority(self, h: Self, v: Self) -> Self::Priority {
        (self, h, v)
    }
    fn unpack((f, _, v): Self::Priority) -> (Self, usize) {
        (f, v as usize)
    }
}

impl Slot for usize {
    const NONE: Self = UNSEEN;
    type Priority = (usize, usize, usize);
    fn priority(self, h: Self, v: Self) -> Self::Priority {
        (self, h, v)
    }
    fn unpack((f, _, v): Self::Priority) -> (Self, usize) {
        (f, v)
    }
}

// Compare offers and combine them with actual gate prices at full width.
#[derive(Clone, Copy)]
struct Offer {
    f: usize,
    word: usize,
    cell: usize,
}

// A cell and its local estimate can fit in C even when the links and ranks
// across all sources need a wider W.
#[derive(Clone, Copy)]
struct Entry<W, C> {
    f: C,
    word: W,
    cell: C,
    link: W, // the same cell's previous entry
}

impl<W: Slot, C: Slot> Entry<W, C> {
    fn offer(self) -> Offer {
        Offer {
            f: self.f.get(),
            word: self.word.get(),
            cell: self.cell.get(),
        }
    }
}

impl<W: Slot, C: Slot> Table<W, C> {
    fn for_spots(&self, index: &Index, cell: usize, mut visit: impl FnMut(usize, usize, Offer)) {
        let mut next = self.heads[cell];
        while let Some(id) = next.index() {
            let (a, pos) = if index.source_bits == 0 {
                (id % index.sources.len(), id / index.sources.len())
            } else {
                (id & ((1 << index.source_bits) - 1), id >> index.source_bits)
            };
            let x = self.entries[index.sources[a].span.start + pos];
            visit(a, pos, x.offer());
            next = x.link;
        }
    }
}

impl Records {
    fn prefix(&self, span: Range<usize>, bound: (usize, usize)) -> usize {
        fn count<W: Slot, C: Slot>(order: &[Entry<W, C>], bound: (usize, usize)) -> usize {
            order.partition_point(|x| (x.f.get(), x.word.get()) <= bound)
        }
        match self {
            Self::Small(t) => count(&t.entries[span], bound),
            Self::Mixed(t) => count(&t.entries[span], bound),
            Self::Medium(t) => count(&t.entries[span], bound),
            Self::Wide(t) => count(&t.entries[span], bound),
        }
    }
}

// Offers from one root. Arrivals at other doors are terminal legs, not
// ordinary entries in the stream used to count visits.
struct Source {
    h: usize,
    seed: usize,
    arrivals: [(usize, usize); SOURCES], // (estimate, rank); rank zero means no leg
    span: Range<usize>,
    shared: Vec<(usize, usize)>, // packed ranks of offers at shared cells
}

impl Source {
    // Entries in a prefix whose cell belongs to no other source.
    fn alone(&self, end: usize) -> usize {
        let bits = usize::BITS as usize;
        let (before, word) = self.shared[end / bits];
        end - before - (word & ((1 << (end % bits)) - 1)).count_ones() as usize
    }

    // A key, seen as a bound on this source's own sorted offers. Only the
    // initial plateau extends the incoming word; words are never zero.
    fn local(&self, (g, prefix): &Key, (f, word): &Key) -> (usize, usize) {
        let Some(f) = f.checked_sub(*g) else {
            return (0, 0);
        };
        if f != self.h {
            return (f, word[0]);
        }
        let next = prefix.partition_point(|&rank| rank != 0);
        match prefix[..next].cmp(&word[..next]) {
            Ordering::Less => (f, UNSEEN),
            Ordering::Equal => (f, word[next]),
            Ordering::Greater => (f, 0),
        }
    }

    // At the root the local empty token also sorts before every continuation.
    fn key(&self, (g, mut word): Key, f: usize, rank: usize) -> Key {
        if f == self.h {
            let next = word.partition_point(|&rank| rank != 0);
            word[next] = rank;
        } else {
            word = [0; SOURCES];
            word[0] = rank;
        }
        (g + f, word)
    }
}

// Group shared cells by their set of sources. Bit-slice positions relative
// to each lane's first position so prefix masks can be unioned across
// sources without counting a cell twice.
#[derive(Default)]
struct Shared {
    blocks: Vec<Block>,
    lanes: Vec<Lane>,
    planes: Vec<usize>,
}

struct Block {
    cells: usize,
    lanes: Range<usize>,
}

struct Lane {
    source: u8,
    first: usize,
    end: usize,  // past the last position
    every: bool, // no cell is missing from this source
    offset: usize,
    bits: u8, // at most one plane per bit in a position
}

impl Shared {
    fn build<W: Slot>(index: &Index, cells: &[W]) -> Self {
        let mut shared = Self::default();
        for block in cells.chunks(usize::BITS as usize) {
            let mut spots = [[UNSEEN; usize::BITS as usize]; SOURCES];
            for (i, x) in block.iter().enumerate() {
                index.for_spots(x.get(), |a, pos, _| spots[a][i] = pos);
            }
            shared.push(&spots, block.len());
        }
        shared.blocks.shrink_to_fit();
        shared.lanes.shrink_to_fit();
        shared.planes.shrink_to_fit();
        shared
    }

    fn push(&mut self, spots: &[[usize; usize::BITS as usize]; SOURCES], cells: usize) {
        let start = self.lanes.len();
        for (source, spots) in spots.iter().enumerate() {
            let spots = &spots[..cells];
            let Some(&last) = spots.iter().filter(|&&pos| pos != UNSEEN).max() else {
                continue;
            };
            let first = *spots.iter().min().unwrap();
            // A missing cell gets a position past the last.
            let end = last + 1;
            // A consecutive run already has the block's order.
            let bits = if spots.iter().copied().eq(first..end) {
                0
            } else {
                (usize::BITS - (end - first).leading_zeros()) as u8
            };
            let offset = self.planes.len();
            self.planes.extend((0..bits).map(|bit| {
                let spots = spots.iter().enumerate();
                spots.fold(0, |plane, (i, &pos)| {
                    plane | ((pos.min(end) - first) >> bit & 1) << i
                })
            }));
            self.lanes.push(Lane {
                source: source as u8,
                first,
                end,
                every: !spots.contains(&UNSEEN),
                offset,
                bits,
            });
        }
        self.blocks.push(Block {
            cells,
            lanes: start..self.lanes.len(),
        });
    }

    // A block outside every remaining source interval has a fixed count.
    fn varies(&self, block: &Block, lo: &Cuts, hi: &Cuts) -> bool {
        self.lanes[block.lanes.clone()]
            .iter()
            .any(|x| lo[x.source as usize] < x.end && hi[x.source as usize] > x.first)
    }

    fn count(&self, block: &Block, cuts: &Cuts) -> usize {
        let mut union = 0;
        for lane in &self.lanes[block.lanes.clone()] {
            let end = cuts[lane.source as usize].min(lane.end);
            if end <= lane.first {
                continue;
            }
            if lane.every && end == lane.end {
                return block.cells;
            }
            let end = end - lane.first;
            if lane.bits == 0 {
                // A full run would have returned above.
                union |= (1 << end) - 1;
                continue;
            }
            // pos < end in parallel, low bits first. A differing higher
            // bit overrides the accumulated comparison.
            let mut lt = 0;
            let planes = &self.planes[lane.offset..lane.offset + lane.bits as usize];
            for (bit, &plane) in planes.iter().enumerate() {
                if end >> bit & 1 == 0 {
                    lt &= !plane;
                } else {
                    lt |= !plane;
                }
            }
            union |= lt;
        }
        let valid = usize::MAX >> (usize::BITS as usize - block.cells);
        (union & valid).count_ones() as usize
    }
}

// Additional predecessor gates to check beyond the immediate predecessors.
// Reaching this limit without proving dominance keeps the offer.
const DEPTH: usize = 1;

struct Floor<'a, W, C> {
    width: usize,
    costs: Vec<W>, // nominal unit gates, zero for walls
    roots: &'a [usize],
    away: Vec<C>, // Manhattan distance to the goal
    best: Vec<W>,
    // Every settled offer, including gates and dropped ones. The first entry
    // with a given word names it, and its parent is the word one step shorter.
    entries: Vec<Entry<W, C>>,
    parents: Vec<W>,
    heads: Vec<W>,                   // cell -> its last entry
    fields: [Range<usize>; SOURCES], // the current entries of each source
    dropped: [Vec<W>; SOURCES],
    legs: [[Option<Offer>; SOURCES]; SOURCES], // useful arrivals, by gate reached
    near: Cuts,                                // least possible price of each gate
}

impl<W: Slot, C: Slot> Floor<'_, W, C> {
    // Entry to the goal costs its real toll and ends the leg. Other doors
    // are unit-cost leaves. Neither the source nor the start is reentered.
    fn flood(&mut self, source: usize, all: bool) {
        let base = self.entries.len();
        let root = self.roots[source];
        self.fields[source] = 0..0;
        self.dropped[source].clear();
        for legs in &mut self.legs {
            legs[source] = None;
        }
        let mut f = self.away[root].get();
        self.best[self.roots[0]] = W::pack(0);
        self.best[root] = W::pack(0);
        // Goalward unit steps settle at once, depth first in cell order.
        // Only increases go through the heap, where they begin a new word.
        let mut run = vec![(C::pack(root), W::NONE)];
        let mut heap = BinaryHeap::<Reverse<C::Priority>>::new();
        loop {
            let (cell, parent) = if let Some((v, parent)) = run.pop() {
                (v.get(), parent)
            } else if let Some(Reverse(key)) = heap.pop() {
                let (next, cell) = C::unpack(key);
                if next.get() != self.best[cell].get() {
                    continue;
                }
                f = next.get();
                (cell, W::NONE)
            } else {
                break;
            };
            let i = self.entries.len();
            let word = self.word(cell, parent).unwrap_or(i);
            let offer = Offer { f, word, cell };
            let link = std::mem::replace(&mut self.heads[cell], W::pack(i));
            if i == self.entries.capacity() {
                // Start small for isolated starts. Grow to quarter-board
                // boundaries once the reachable area is large enough.
                let chunk = self.away.len() / 4 + 1;
                let grow = i.max(64).min(chunk - i % chunk);
                self.entries.reserve_exact(grow);
                self.parents.reserve_exact(grow);
            }
            self.entries.push(Entry {
                f: C::pack(f),
                word: W::pack(word),
                cell: C::pack(cell),
                link,
            });
            self.parents.push(parent);
            if cell != root {
                if !all && link != W::NONE && self.beaten(source, offer) {
                    self.dropped[source].push(W::pack(i));
                    continue;
                }
                if let Some(gate) = self.roots.iter().position(|&v| v == cell) {
                    self.legs[gate][source] = Some(offer);
                    continue;
                }
            }
            let h = self.away[cell].get();
            if h == 0 {
                continue;
            }
            let tail = run.len();
            let mut visit = |v: usize| {
                let cost = self.costs[v].get();
                if cost == 0 || self.best[v].get() == 0 {
                    return;
                }
                let next = f - h + cost + self.away[v].get();
                if next < self.best[v].get() {
                    self.best[v] = W::pack(next);
                    if next == f {
                        run.push((C::pack(v), W::pack(word)));
                    } else {
                        heap.push(Reverse(C::pack(next).priority(self.away[v], C::pack(v))));
                    }
                }
            };
            let x = cell % self.width;
            if x > 0 {
                visit(cell - 1);
            }
            if x + 1 < self.width {
                visit(cell + 1);
            }
            if cell >= self.width {
                visit(cell - self.width);
            }
            if cell + self.width < self.costs.len() {
                visit(cell + self.width);
            }
            if run.len() == tail + 2 && run[tail].0 < run[tail + 1].0 {
                run.swap(tail, tail + 1);
            }
        }
        self.best[self.roots[0]] = W::NONE;
        for x in &self.entries[base..] {
            self.best[x.cell.get()] = W::NONE;
        }
        self.fields[source] = base..self.entries.len();
    }

    fn at(&self, cell: usize) -> impl Iterator<Item = usize> {
        std::iter::successors(self.heads[cell].index(), |&i| self.entries[i].link.index())
    }

    fn find(&self, source: usize, cell: usize) -> Option<Offer> {
        let i = self.at(cell).find(|i| self.fields[source].contains(i))?;
        Some(self.entries[i].offer())
    }

    // The word ending at a cell after this parent, or starting there.
    fn word(&self, cell: usize, parent: W) -> Option<usize> {
        self.at(cell)
            .find(|&i| self.entries[i].word.get() == i && self.parents[i] == parent)
    }

    // Prune only if the start or an earlier source can match or beat the
    // offer for every arrival at this door. Compare at unit toll: raising
    // the toll only increases the cost through the door. On ties the earlier
    // source has the lower arrival cost, so pruning cannot remove every winner.
    fn beaten(&self, source: usize, offer: Offer) -> bool {
        let h = self.away[self.roots[source]].get();
        if let Some(start) = self.find(0, offer.cell)
            && self.near[source].saturating_add(offer.f - h) > start.f
        {
            return true;
        }
        let word = (offer.f > h).then_some(offer.word);
        self.behind(source, offer.f - h, word, offer.cell, 1 << source, DEPTH)
    }

    // extra: estimate at the cell, less this gate's own price and distance.
    // word: the first since the last increase beyond this gate, if any. It
    // decides ties, since earlier words were reset or are common to both.
    fn behind(
        &self,
        gate: usize,
        extra: usize,
        word: Option<usize>,
        cell: usize,
        used: usize,
        depth: usize,
    ) -> bool {
        let legs = self.legs[gate].iter().enumerate();
        legs.filter_map(|(a, leg)| Some((a, (*leg)?)))
            .filter(|(a, _)| used >> a & 1 == 0)
            .all(|(a, leg)| {
                let f = leg.f.saturating_add(extra);
                if let Some(early) = self.find(a, cell)
                    && (f > early.f
                        || (f == early.f && !self.before(word.unwrap_or(leg.word), early.word)))
                {
                    return true;
                }
                let h = self.away[self.roots[a]].get();
                a != 0
                    && depth != 0
                    && self.behind(
                        a,
                        f - h,
                        word.or((leg.f > h).then_some(leg.word)),
                        cell,
                        used | 1 << a,
                        depth - 1,
                    )
            })
    }

    // Preorder of two words: by origin, then the first differing cell.
    fn before(&self, a: usize, b: usize) -> bool {
        let cell = |i: usize| self.entries[i].cell.get();
        let (ha, hb) = (self.away[cell(a)].get(), self.away[cell(b)].get());
        let (mut x, mut y) = (a, b);
        // Each edge within a word reduces h by one. Climb to equal h
        // without chasing the cell and distance arrays at every step.
        for _ in ha..hb {
            let Some(up) = self.parents[x].index() else {
                return true; // its origin is nearer
            };
            x = up;
        }
        for _ in hb..ha {
            let Some(up) = self.parents[y].index() else {
                return false;
            };
            y = up;
        }
        if x == y {
            return ha > hb;
        }
        while self.parents[x] != self.parents[y] {
            match (self.parents[x].index(), self.parents[y].index()) {
                (Some(u), Some(v)) => (x, y) = (u, v),
                (None, _) => return true,
                (_, None) => return false,
            }
        }
        cell(x) < cell(y)
    }

    fn settle(&mut self) -> Option<()> {
        self.near[0] = 0;
        let mut again = 0usize;
        let mut floods = [0; SOURCES];
        loop {
            // Nearest first makes each least price final before its flood.
            let next = (0..self.roots.len())
                .filter(|&i| again >> i & 1 != 0 || (floods[i] == 0 && self.near[i] != UNSEEN))
                .min_by_key(|&i| self.near[i]);
            let Some(a) = next else {
                return Some(());
            };
            // A flood adds at most one entry per cell. If a repeat flood
            // could exhaust the link space, start over with wider slots.
            if self.entries.len() + self.away.len() > W::NONE.get() {
                return None;
            }
            again &= !(1 << a);
            floods[a] += 1;
            let known = self.legs;
            self.flood(a, a == 0 || floods[a] > 2);
            // A new leg can revive offers dropped without it, and a new field
            // can withdraw what others were compared with.
            let mut stale = floods[a] > 1;
            for (b, legs) in self.legs.iter().enumerate() {
                if let Some(leg) = legs[a] {
                    let price = self.near[a].saturating_add(leg.f - self.away[self.roots[b]].get());
                    self.near[b] = self.near[b].min(price);
                    stale |= floods[b] != 0 && known[b][a].is_none();
                }
            }
            if !stale {
                continue;
            }
            for i in 1..self.roots.len() {
                if !self.dropped[i]
                    .iter()
                    .all(|&x| self.beaten(i, self.entries[x.get()].offer()))
                {
                    again |= 1 << i;
                }
            }
        }
    }

    // Parents precede children. Once a word has been attached to its parent,
    // the old cell link and parent slot can hold its two goalward children.
    fn rank(&mut self) {
        for i in 0..self.entries.len() {
            let x = self.entries[i].offer();
            if x.word != i {
                continue;
            }
            self.entries[i].link = W::NONE;
            let Some(up) = std::mem::replace(&mut self.parents[i], W::NONE).index() else {
                self.best[x.cell] = W::pack(i);
                continue;
            };
            let first = self.entries[up].link;
            if first == W::NONE || x.cell < self.entries[first.get()].cell.get() {
                self.entries[up].link = W::pack(i);
                self.parents[up] = first;
            } else {
                self.parents[up] = W::pack(i);
            }
        }
        // Bucket the roots by h in reverse cell order. The dead price and
        // cell-head buffers hold bucket heads and links until traversal.
        let buckets = &mut self.costs;
        buckets.fill(W::NONE);
        for (v, &i) in self.best.iter().enumerate().rev() {
            if i != W::NONE {
                self.heads[v] = std::mem::replace(&mut buckets[self.away[v].get()], i);
            }
        }
        // Visit children in cell order. Once popped, the second child slot
        // is free to hold this word's one-based rank.
        let stack = &mut self.best;
        stack.clear();
        let mut next = 1;
        for mut root in buckets.iter().copied() {
            while let Some(r) = root.index() {
                stack.push(root);
                root = self.heads[self.entries[r].cell.get()];
                while let Some(i) = stack.pop() {
                    let i = i.get();
                    for child in [self.parents[i], self.entries[i].link] {
                        if child != W::NONE {
                            stack.push(child);
                        }
                    }
                    self.parents[i] = W::pack(next);
                    next += 1;
                }
            }
        }
    }
}

impl Index {
    fn build(grid: &Grid, trip: SearchRequest, doors: &[Point]) -> Option<Self> {
        let roots: Vec<_> = std::iter::once(&trip.start)
            .chain(doors)
            .map(|&p| grid.index_of(p).unwrap())
            .collect();
        // A shortest prefix and one local simple leg can overlap. Leave
        // room for both plus Manhattan h, strictly below the sentinel.
        let n = grid.cell_count();
        let mut fixed: u128 = grid
            .cells()
            .iter()
            .zip(grid.traversal_costs())
            .filter(|x| *x.0 == Cell::Open)
            .map(|x| *x.1 as u128)
            .sum();
        for &v in &roots {
            fixed -= grid.traversal_cost_at_index(v).unwrap_or(0) as u128;
        }
        let max_sum = (usize::MAX - n).checked_sub(usize::try_from(2 * fixed).ok()?)?;
        // A simple local leg pays at most one unit gate plus fixed and h < n.
        // Size for one flood per source. Settle checks for extra floods.
        let local = fixed + n as u128;
        let links = n as u128 * roots.len() as u128;
        if local < u16::MAX as u128 {
            if links < u16::MAX as u128
                && let Some(index) = Self::prepare(grid, trip, &roots, max_sum, Records::Small)
            {
                return Some(index);
            }
            return Self::prepare(grid, trip, &roots, max_sum, Records::Mixed);
        }
        if local.max(links) < u32::MAX as u128
            && let Some(index) = Self::prepare(grid, trip, &roots, max_sum, Records::Medium)
        {
            return Some(index);
        }
        Self::prepare(grid, trip, &roots, max_sum, Records::Wide)
    }

    fn prepare<W: Slot, C: Slot>(
        grid: &Grid,
        trip: SearchRequest,
        roots: &[usize],
        max_sum: usize,
        wrap: fn(Table<W, C>) -> Records,
    ) -> Option<Self> {
        let n = grid.cell_count();
        let away: Vec<_> = (0..n)
            .map(|v| C::pack(manhattan_distance(grid.point_from_index(v), trip.goal)))
            .collect();
        // Initial door prices and the free start toll can exceed W. Only
        // read fixed costs, leaving the session's connectivity index alone.
        let mut costs = vec![W::pack(0); n];
        for &v in roots {
            costs[v] = W::pack(1);
        }
        for (v, cost) in costs.iter_mut().enumerate() {
            if cost.get() == 0
                && let Some(price) = grid.traversal_cost_at_index(v)
            {
                *cost = W::pack(price);
            }
        }
        let mut floor = Floor {
            width: grid.width(),
            costs,
            roots,
            away,
            best: vec![W::NONE; n],
            entries: Vec::new(),
            parents: Vec::new(),
            heads: vec![W::NONE; n],
            fields: Default::default(),
            dropped: Default::default(),
            legs: [[None; SOURCES]; SOURCES],
            near: [UNSEEN; SOURCES],
        };
        floor.settle()?;
        floor.rank();
        let Floor {
            away,
            mut entries,
            parents: ranks,
            mut heads,
            fields,
            dropped,
            ..
        } = floor;
        drop((floor.best, floor.costs));
        heads.fill(W::NONE);
        // Compact in place, in flooding order. Later floods replace earlier.
        let mut sources: Vec<_> = roots
            .iter()
            .map(|&root| Source {
                h: away[root].get(),
                seed: 0,
                arrivals: [(0, 0); SOURCES],
                span: 0..0,
                shared: Vec::new(),
            })
            .collect();
        let mut turns: Vec<_> = (0..roots.len()).collect();
        turns.sort_unstable_by_key(|&a| fields[a].start);
        // Pack the source into each link. Prefer shifts to division when
        // padding the source count still leaves room for every position.
        let padded = roots.len().next_power_of_two();
        let (stride, source_bits) = if fields.iter().all(|s| s.len() <= W::NONE.get() / padded) {
            (padded, padded.trailing_zeros())
        } else {
            (roots.len(), 0)
        };
        let mut masks = vec![0u16; n];
        let mut end = 0;
        for a in turns {
            let base = end;
            let mut dropped = dropped[a].iter().peekable();
            for i in fields[a].clone() {
                if dropped.next_if(|&&d| d.get() == i).is_some() {
                    continue;
                }
                let mut x = entries[i];
                x.word = ranks[x.word.get()];
                if x.cell.get() == roots[a] {
                    sources[a].seed = x.word.get();
                } else if let Some(b) = roots.iter().position(|&v| v == x.cell.get()) {
                    sources[a].arrivals[b] = (x.f.get(), x.word.get());
                    continue; // a leaf, never an ordinary offer
                }
                let id = (end - base) * stride + a;
                masks[x.cell.get()] |= 1 << a;
                x.link = std::mem::replace(&mut heads[x.cell.get()], W::pack(id));
                entries[end] = x;
                end += 1;
            }
            sources[a].span = base..end;
        }
        drop((ranks, away, dropped));
        entries.truncate(end);
        entries.shrink_to_fit();
        let bits = usize::BITS as usize;
        let mut cells = Vec::new();
        for (a, source) in sources.iter_mut().enumerate() {
            let order = &entries[source.span.clone()];
            let mut shared = Vec::with_capacity(order.len() / bits + 1);
            let mut before = 0;
            for block in order.chunks(bits) {
                let mut word = 0usize;
                for (j, x) in block.iter().enumerate() {
                    let mask = masks[x.cell.get()];
                    if !mask.is_power_of_two() {
                        word |= 1 << j;
                        // Use the first source's order within each group.
                        if mask.trailing_zeros() as usize == a {
                            cells.push(x.cell);
                        }
                    }
                }
                shared.push((before, word));
                before += word.count_ones() as usize;
            }
            if order.len().is_multiple_of(bits) {
                shared.push((before, 0));
            }
            source.shared = shared;
        }
        cells.sort_by_key(|v| masks[v.get()]);
        drop(masks);
        let mut index = Self {
            sources,
            records: wrap(Table { entries, heads }),
            source_bits,
            shared: Shared::default(),
            max_sum,
        };
        index.shared = Shared::build(&index, &cells);
        Some(index)
    }

    fn offer(&self, source: usize, pos: usize) -> Offer {
        let i = self.sources[source].span.start + pos;
        match &self.records {
            Records::Small(t) => t.entries[i].offer(),
            Records::Mixed(t) => t.entries[i].offer(),
            Records::Medium(t) => t.entries[i].offer(),
            Records::Wide(t) => t.entries[i].offer(),
        }
    }

    // Sources with an offer at a cell, with its position in their order.
    fn for_spots(&self, cell: usize, visit: impl FnMut(usize, usize, Offer)) {
        match &self.records {
            Records::Small(t) => t.for_spots(self, cell, visit),
            Records::Mixed(t) => t.for_spots(self, cell, visit),
            Records::Medium(t) => t.for_spots(self, cell, visit),
            Records::Wide(t) => t.for_spots(self, cell, visit),
        }
    }

    // Dense Dijkstra on terminal legs. Equal prices compare the entire
    // last plateau, including segments through earlier unit gates.
    fn labels(&self, prices: &[usize]) -> Option<[Key; SOURCES]> {
        prices
            .iter()
            .try_fold(self.max_sum, |left, &w| left.checked_sub(w))?;
        let mut labels = [(UNSEEN, [0; SOURCES]); SOURCES];
        let mut settled = [false; SOURCES];
        labels[0].0 = 0;
        while let Some(a) = (0..self.sources.len())
            .filter(|&i| !settled[i] && labels[i].0 != UNSEEN)
            .min_by_key(|&i| labels[i].0)
        {
            settled[a] = true;
            let source = &self.sources[a];
            for (b, &price) in prices.iter().enumerate().skip(1) {
                let (f, rank) = source.arrivals[b];
                if settled[b] || price == 0 || rank == 0 {
                    continue;
                }
                let dest = &self.sources[b];
                let (f, mut word) = source.key(labels[a], f, rank);
                if price != 1 {
                    word = [0; SOURCES];
                    word[0] = dest.seed;
                }
                labels[b] = labels[b].min((f - dest.h - 1 + price, word));
            }
        }
        Some(labels)
    }

    // Distinct cells in a prefix of each source, apart from shared ones.
    fn alone(&self, cuts: &Cuts) -> usize {
        self.sources
            .iter()
            .zip(cuts)
            .map(|(s, &c)| s.alone(c))
            .sum()
    }

    fn count(&self, cuts: &Cuts) -> usize {
        let blocks = self.shared.blocks.iter();
        self.alone(cuts) + blocks.map(|b| self.shared.count(b, cuts)).sum::<usize>()
    }
}

/// An exact forecast of live A* expansions on the current [`DoorVisits`] grid.
/// Borrows the session, so a later edit cannot invalidate the forecast.
pub struct DoorVisitQuote<'a> {
    session: &'a DoorVisits,
    index: &'a Index,
    labels: [Key; SOURCES],
    ends: Cuts,
    visits: usize,
    cost: Option<usize>,
}

impl DoorVisits {
    /// Fixes the trip and takes the initial door states from `grid`.
    /// Changing the door list, endpoints or other cells requires a new session.
    ///
    /// # Errors
    /// Checks that the start and then the goal are open and in bounds, then
    /// checks the door count (one to eight). Rejects the first out-of-bounds,
    /// repeated or endpoint door in list order.
    pub fn new(
        grid: Grid,
        start: Point,
        goal: Point,
        doors: &[Point],
    ) -> Result<Self, DoorVisitsError> {
        let trip = SearchRequest::new(start, goal);
        search::validate_request(&grid, trip).map_err(DoorVisitsError::Endpoint)?;
        if doors.is_empty() || doors.len() >= SOURCES {
            return Err(DoorVisitsError::InvalidDoorCount);
        }
        for (i, &p) in doors.iter().enumerate() {
            if !grid.contains(p) || p == start || p == goal || doors[..i].contains(&p) {
                return Err(DoorVisitsError::InvalidDoor(p));
            }
        }
        let index = Index::build(&grid, trip, doors);
        Ok(Self {
            grid,
            trip,
            doors: doors.to_vec(),
            index,
        })
    }

    /// The current grid, including all successful edits, for a fallback search.
    pub fn grid(&self) -> &Grid {
        &self.grid
    }

    /// Replaces all door states in the original order. `None` closes a door;
    /// a positive price opens or reprices it. Changing walkability drops the
    /// grid's reachability index, even if a later edit restores the layout.
    ///
    /// # Errors
    /// A short or long list returns [`DoorVisitsError::WrongDoorCount`]
    /// without changing the grid.
    pub fn edit(&mut self, prices: &[Option<NonZeroUsize>]) -> Result<(), DoorVisitsError> {
        if prices.len() != self.doors.len() {
            return Err(DoorVisitsError::WrongDoorCount);
        }
        for (&p, &price) in self.doors.iter().zip(prices) {
            if let Some(price) = price {
                self.grid.set_cell(p, Cell::Open).unwrap();
                self.grid.set_traversal_cost(p, price.get()).unwrap();
            } else {
                self.grid.set_cell(p, Cell::Blocked).unwrap();
            }
        }
        Ok(())
    }

    /// Quotes live expansions on the edited grid. A quote with no cost means
    /// the endpoints are disconnected, but a capped search may still exhaust
    /// its budget before reporting that miss.
    ///
    /// `None` means the conservative arithmetic bounds failed. Run
    /// [`crate::AStar`] on [`Self::grid`] with the same trip and cap. Lowering
    /// door tolls can restore a quote, but large fixed tolls can rule out every quote.
    pub fn quote(&self) -> Option<DoorVisitQuote<'_>> {
        let index = self.index.as_ref()?;
        let mut q = DoorVisitQuote {
            session: self,
            index,
            labels: [(0, [0; SOURCES]); SOURCES],
            ends: [0; SOURCES],
            visits: 0,
            cost: None,
        };
        if !self.grid.is_reachable(self.trip.start, self.trip.goal) {
            return Some(q);
        }
        let mut prices = [0; SOURCES];
        for (i, &p) in self.doors.iter().enumerate() {
            prices[i + 1] = self.grid.traversal_cost(p).unwrap_or(0);
        }
        q.labels = index.labels(&prices[..index.sources.len()])?;
        for i in 0..index.sources.len() {
            if q.labels[i].0 != UNSEEN {
                q.ends[i] = index.sources[i].span.len();
            }
        }
        if let Some((a, x)) = q.physical(self.grid.index_of(self.trip.goal).unwrap()) {
            let goal = q.key(a, x);
            q.cost = Some(goal.0);
            q.ends = q.prefixes(&goal, &[0; SOURCES], &q.ends);
        }
        q.visits = index.count(&q.ends);
        Some(q)
    }
}

impl DoorVisitQuote<'_> {
    /// Live expansions through the goal or the end of uncapped search. An
    /// indexed grid can prove disconnection with zero visits.
    pub fn visits(&self) -> usize {
        self.visits
    }

    /// Uncapped price, or `None` if the endpoints are disconnected.
    pub fn cost(&self) -> Option<usize> {
        self.cost
    }

    fn key(&self, a: usize, x: Offer) -> Key {
        self.index.sources[a].key(self.labels[a], x.f, x.word)
    }

    fn earlier(&self, (a, x): (usize, Offer), (b, y): (usize, Offer)) -> bool {
        let (f, g) = (self.labels[a].0 + x.f, self.labels[b].0 + y.f);
        f < g || (f == g && self.key(a, x) < self.key(b, y))
    }

    // The winning source and offer at a cell.
    fn physical(&self, v: usize) -> Option<(usize, Offer)> {
        let mut best = None;
        self.index.for_spots(v, |a, pos, x| {
            if pos < self.ends[a] && best.is_none_or(|old| self.earlier((a, x), old)) {
                best = Some((a, x));
            }
        });
        best
    }

    fn prefixes(&self, key: &Key, lo: &Cuts, hi: &Cuts) -> Cuts {
        let mut cuts = *lo;
        for (i, source) in self.index.sources.iter().enumerate() {
            if lo[i] != hi[i] {
                let bound = source.local(&self.labels[i], key);
                let base = source.span.start;
                cuts[i] += self.index.records.prefix(base + lo[i]..base + hi[i], bound);
            }
        }
        cuts
    }

    /// Cell expanded at a one-based live rank, ignoring stale heap entries.
    /// Returns `None` for zero or a rank past [`Self::visits`]. Expansions
    /// can include cells off the final route.
    pub fn select(&self, rank: usize) -> Option<Point> {
        if rank == 0 || rank > self.visits {
            return None;
        }
        // Find the earliest key whose prefixes cover `rank` distinct cells.
        // Equality alone can select a later offer for a cell already counted.
        let mut lo = [0; SOURCES];
        let mut hi = self.ends;
        let mut answer = None;
        let mut mids = [(0, 0); SOURCES];
        // Blocks of shared cells that the remaining offers can still change.
        let shared = &self.index.shared;
        let mut open: Vec<_> = shared.blocks.iter().collect();
        let mut settled = 0;
        loop {
            // Choose a pivot by median estimate weighted by interval size.
            // The prefix cuts below still compare full tie-breaking keys.
            let mut len = 0;
            let mut weight = 0;
            for i in 0..self.index.sources.len() {
                let size = hi[i] - lo[i];
                if size != 0 {
                    let x = self.index.offer(i, lo[i] + size / 2);
                    mids[len] = (self.labels[i].0 + x.f, i);
                    len += 1;
                    weight += size;
                }
            }
            if len == 0 {
                return answer.map(|cell| self.session.grid.point_from_index(cell));
            }
            mids[..len].sort_unstable();
            let mut left = weight / 2;
            let mut k = 0;
            let (i, size) = loop {
                let i = mids[k].1;
                let size = hi[i] - lo[i];
                if left < size {
                    break (i, size);
                }
                left -= size;
                k += 1;
            };
            let x = self.index.offer(i, lo[i] + size / 2);
            let (key, cell) = (self.key(i, x), x.cell);
            let cuts = self.prefixes(&key, &lo, &hi);
            let count: usize = open.iter().map(|b| shared.count(b, &cuts)).sum();
            if self.index.alone(&cuts) + settled + count < rank {
                lo = cuts;
            } else {
                answer = Some(cell);
                hi = cuts;
                self.index.for_spots(cell, |a, pos, x| {
                    if pos >= lo[a] && pos < hi[a] && self.key(a, x) == key {
                        hi[a] = pos;
                    }
                });
            }
            if open.len() < 12 {
                continue;
            }
            open.retain(|b| {
                let varies = shared.varies(b, &lo, &hi);
                if !varies {
                    settled += shared.count(b, &lo);
                }
                varies
            });
        }
    }

    /// Whether A* would exhaust this expansion cap. A goal at the limit
    /// succeeds. Without a goal, reaching the limit exhausts the budget.
    /// Even a zero cap allows the first live visit, if any.
    pub fn exhausted(&self, cap: usize) -> bool {
        let stop = cap.max(1);
        stop < self.visits || (stop == self.visits && self.cost.is_none())
    }

    /// The exact [`crate::AStar`] outcome with this expansion cap (`None` for
    /// unlimited), including the ordered walk, miss or budget error. This
    /// models expansion counts only, not elapsed time.
    pub fn result(&self, cap: Option<usize>) -> SearchResult {
        if let Some(limit) = cap
            && self.exhausted(limit)
        {
            return Err(search::budget_error(BudgetExhausted::Expansions {
                limit,
                expansions: limit.max(1),
            }));
        }
        let Some(cost) = self.cost else {
            return search::not_found(self.visits);
        };
        let grid = self.session.grid();
        let trip = self.session.trip;
        let mut steps = vec![trip.goal];
        let mut at = trip.goal;
        let mut g = cost;
        while at != trip.start {
            // A reset can erase the winning source. Recover the first live
            // tight physical parent, not an arbitrary cheapest last leg.
            g -= grid.traversal_cost(at).unwrap();
            let mut parent = None;
            grid.for_each_neighbor4(at, |p, v| {
                if let Some((a, x)) = self.physical(v)
                    && self.labels[a].0 + x.f - manhattan_distance(p, trip.goal) == g
                    && parent.is_none_or(|(old, _)| self.earlier((a, x), old))
                {
                    parent = Some(((a, x), p));
                }
            });
            at = parent.expect("a tight live predecessor").1;
            steps.push(at);
        }
        steps.reverse();
        search::found(
            Path::from_steps_with_cost(steps, cost).unwrap(),
            self.visits,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AStar, Pathfinder, SearchBudget};

    #[test]
    fn ferry_dispatch() {
        let grid = Grid::try_from_rows(["111#", "#113"]).unwrap();
        let trip = SearchRequest::new(Point::new(0, 0), Point::new(3, 1));
        let mut gates = DoorVisits::new(
            grid,
            trip.start,
            trip.goal,
            &[Point::new(0, 1), Point::new(1, 1)],
        )
        .unwrap();
        for (prices, live) in [
            ([0, 4], &[0, 1, 2, 6, 7][..]),
            ([3, 1], &[0, 1, 2, 6, 5, 7][..]),
        ] {
            gates.edit(&prices.map(NonZeroUsize::new)).unwrap();
            let q = gates.quote().unwrap();
            let full = q.result(None).unwrap();
            assert_eq!(full.cost(), Some(6));
            let route: Vec<_> = full
                .path()
                .unwrap()
                .steps()
                .iter()
                .map(|&p| gates.grid().index_of(p).unwrap())
                .collect();
            assert_eq!(route, [0, 1, 2, 6, 7]);
            assert_eq!(q.visits, live.len());
            for (i, &v) in live.iter().enumerate() {
                assert_eq!(q.select(i + 1), Some(gates.grid().point_from_index(v)));
            }
            let capped = trip.with_budget(SearchBudget::max_expansions(5));
            assert_eq!(q.result(Some(5)), AStar.search(gates.grid(), capped));
            assert_eq!(q.exhausted(5), live.len() == 6);
            println!(
                "gates={prices:?} route={route:?} price=6 live={live:?} cap5={:?} next={:?}",
                q.result(Some(5)),
                q.select(6)
            );
        }
    }

    #[test]
    fn reopening_does_not_reinstate_a_connectivity_shortcut() {
        let mut grid = Grid::try_from_rows(["111#1", "111#1"]).unwrap();
        grid.index_reachability();
        let trip = SearchRequest::new(Point::new(0, 0), Point::new(4, 1));
        let mut gates = DoorVisits::new(
            grid,
            trip.start,
            trip.goal,
            &[Point::new(1, 0), Point::new(2, 1)],
        )
        .unwrap();
        // Closing both gates isolates cell 2 as well; only 0, 5 and 6 remain.
        for (prices, visits) in [([2, 1], 0), ([0, 0], 3), ([2, 1], 6)] {
            gates.edit(&prices.map(NonZeroUsize::new)).unwrap();
            let q = gates.quote().unwrap();
            assert_eq!((q.cost, q.visits), (None, visits));
            assert_eq!(q.exhausted(visits), visits > 0);
            assert_eq!(q.select(visits + 1), None);
            for cap in [0, visits, visits + 1] {
                let request = trip.with_budget(SearchBudget::max_expansions(cap));
                assert_eq!(q.result(Some(cap)), AStar.search(gates.grid(), request));
            }
        }
    }

    #[test]
    fn only_fixed_tolls_constrain_preparation() {
        let [start, door, goal] = [0, 1, 2].map(|x| Point::new(x, 0));
        let trip = SearchRequest::new(start, goal);
        for fixed in [1, u16::MAX as usize, usize::MAX / 4] {
            let mut grid = Grid::new(3, 1).unwrap();
            grid.set_traversal_cost(start, usize::MAX).unwrap();
            grid.set_traversal_cost(door, usize::MAX).unwrap();
            grid.set_traversal_cost(goal, fixed).unwrap();
            let mut gates = DoorVisits::new(grid, start, goal, &[door]).unwrap();
            assert!(gates.quote().is_none());
            gates.edit(&[NonZeroUsize::new(1)]).unwrap();
            let q = gates.quote().unwrap();
            assert_eq!((q.cost, q.visits), (Some(fixed + 1), 3));
            assert_eq!(q.result(None), AStar.search(gates.grid(), trip));
            for cap in [2, 3] {
                let request = trip.with_budget(SearchBudget::max_expansions(cap));
                assert_eq!(q.result(Some(cap)), AStar.search(gates.grid(), request));
            }
        }
    }

    #[test]
    fn saturation_is_not_a_distinct_visit_quote() {
        let grid = Grid::try_from_rows(["11#", "111"]).unwrap();
        let trip = SearchRequest::new(Point::new(0, 0), Point::new(2, 1));
        let mut gates = DoorVisits::new(
            grid,
            trip.start,
            trip.goal,
            &[Point::new(1, 0), Point::new(0, 1)],
        )
        .unwrap();
        gates
            .edit(&[usize::MAX - 1, usize::MAX - 2].map(NonZeroUsize::new))
            .unwrap();
        assert!(gates.quote().is_none());
        let full = AStar.search(gates.grid(), trip).unwrap();
        assert_eq!((full.cost(), full.visited_nodes()), (Some(usize::MAX), 6));
        gates.edit(&[1, 1].map(NonZeroUsize::new)).unwrap();
        assert_eq!(
            gates.quote().unwrap().result(None),
            AStar.search(gates.grid(), trip)
        );
    }

    // On these unit boards a gate's offers win only by tie order, and only
    // some subsets of gates let them. The second needs a leg between gates
    // that is found after the gate it enters was first flooded.
    #[test]
    fn offers_that_win_for_one_set_of_gates_are_kept() {
        for (rows, ends, doors) in [
            (&["11", "11"][..], [2, 1], &[0][..]),
            (&["11#", "111", "111"], [1, 5], &[7, 3, 4]),
        ] {
            let grid = Grid::try_from_rows(rows).unwrap();
            let [start, goal] = ends.map(|v| grid.point_from_index(v));
            let doors: Vec<_> = doors.iter().map(|&v| grid.point_from_index(v)).collect();
            let mut gates = DoorVisits::new(grid, start, goal, &doors).unwrap();
            for open in 0..1 << doors.len() {
                let prices: Vec<_> = (0..doors.len())
                    .map(|i| NonZeroUsize::new(open >> i & 1))
                    .collect();
                gates.edit(&prices).unwrap();
                let q = gates.quote().unwrap();
                let trip = SearchRequest::new(start, goal);
                assert_eq!(q.result(None), AStar.search(gates.grid(), trip));
                for cap in 0..=q.visits {
                    let request = trip.with_budget(SearchBudget::max_expansions(cap));
                    assert_eq!(q.result(Some(cap)), AStar.search(gates.grid(), request));
                }
            }
        }
    }
}
