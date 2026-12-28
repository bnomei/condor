//! Fixed-trip Manhattan A* with up to eight mutable gates. Merge one sorted
//! stream of offers per possible last gate (including the start). Leave out
//! offers that another gate matches or beats whatever the tolls are.
//! An arithmetic decline needs a real search on the session's edited grid.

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

pub(super) struct DoorVisits {
    grid: Grid,
    trip: SearchRequest,
    doors: Vec<Point>,
    index: Option<Index>,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Invalid {
    Endpoint(GridSearchError),
    Count,
    Door(Point),
}

struct Index {
    sources: Vec<Source>,
    entries: Vec<Entry>, // one span per source, sorted by (estimate, word)
    heads: Vec<usize>,   // cell -> its last entry
    shared: Shared,
    max_sum: usize,
}

// Gate arrivals also live outside the sorted streams, so each offer carries
// its own estimate rather than looking it up by stream position.
#[derive(Clone, Copy)]
struct Offer {
    f: usize,
    word: usize,
    cell: usize,
}

struct Entry {
    offer: Offer,
    link: usize, // the same cell's previous entry
}

fn linked(entries: &[Entry], head: usize) -> impl Iterator<Item = usize> {
    let seen = |i: usize| (i != UNSEEN).then_some(i);
    std::iter::successors(seen(head), move |&i| seen(entries[i].link))
}

// A cell is missing when another source always makes an equal or better
// offer there, whatever the gates cost.
struct Source {
    h: usize,
    seed: usize,
    arrivals: [Option<Offer>; SOURCES],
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
    fn key(&self, (g, mut word): Key, offer: Offer) -> Key {
        if offer.f == self.h {
            let next = word.partition_point(|&rank| rank != 0);
            word[next] = offer.word;
        } else {
            word = [0; SOURCES];
            word[0] = offer.word;
        }
        (g + offer.f, word)
    }
}

// Cells with several offers, similar sets together. Bit-slice positions per
// block, relative to its first, so one pass tests a word of cells.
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
    source: usize,
    first: usize,
    end: usize,  // past the last position
    every: bool, // no cell is missing from this source
    planes: Range<usize>,
}

impl Shared {
    fn build(index: &Index) -> Self {
        // Visit each cell from its first source, so neighbors in a block come
        // in about the same order everywhere.
        let mut cells = Vec::new();
        for a in 0..index.sources.len() {
            for x in index.order(a) {
                let v = x.offer.cell;
                if index.entries[index.heads[v]].link != UNSEEN {
                    let mask = index.spots(v).fold(0usize, |mask, (b, _)| mask | 1 << b);
                    if mask.trailing_zeros() as usize == a {
                        cells.push((mask, v));
                    }
                }
            }
        }
        cells.sort_by_key(|x| x.0);
        let mut shared = Self::default();
        for block in cells.chunks(usize::BITS as usize) {
            let mut spots = [[UNSEEN; usize::BITS as usize]; SOURCES];
            for (i, x) in block.iter().enumerate() {
                for (a, pos) in index.spots(x.1) {
                    spots[a][i] = pos;
                }
            }
            shared.push(&spots, block.len());
        }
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
            let bits = (usize::BITS - (end - first).leading_zeros()) as usize;
            let planes = self.planes.len();
            self.planes.extend((0..bits).map(|bit| {
                let spots = spots.iter().enumerate();
                spots.fold(0, |plane, (i, &pos)| {
                    plane | ((pos.min(end) - first) >> bit & 1) << i
                })
            }));
            self.lanes.push(Lane {
                source,
                first,
                end,
                every: !spots.contains(&UNSEEN),
                planes: planes..planes + bits,
            });
        }
        self.blocks.push(Block {
            cells,
            lanes: start..self.lanes.len(),
        });
    }

    // Can a cut between these bounds still change this block's count?
    fn varies(&self, block: &Block, lo: &Cuts, hi: &Cuts) -> bool {
        self.lanes[block.lanes.clone()]
            .iter()
            .any(|x| lo[x.source] < x.end && hi[x.source] > x.first)
    }

    fn count(&self, block: &Block, cuts: &Cuts) -> usize {
        let mut union = 0;
        for lane in &self.lanes[block.lanes.clone()] {
            let end = cuts[lane.source].min(lane.end);
            if end <= lane.first {
                continue;
            }
            if lane.every && end == lane.end {
                return block.cells;
            }
            let end = end - lane.first;
            // pos < end in parallel, low bits first. A differing higher
            // bit overrides the accumulated comparison.
            let mut lt = 0;
            for (bit, &plane) in self.planes[lane.planes.clone()].iter().enumerate() {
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

// Gates to look back through before keeping an offer. One more dropped only
// 1.5% of the rest on random boards and saved no time.
const DEPTH: usize = 1;

struct Floor<'a> {
    grid: &'a Grid,
    roots: &'a [usize],
    away: Vec<usize>,    // Manhattan distance to the goal
    origins: Vec<usize>, // cells by (distance, index), the order of ties
    places: Vec<usize>,  // and back
    best: Vec<usize>,
    // Every settled offer, including gates and dropped ones. The first entry
    // with a given word names it, and its parent is the word one step shorter.
    entries: Vec<Entry>,
    parents: Vec<usize>,
    heads: Vec<usize>,               // cell -> its last entry
    fields: [Range<usize>; SOURCES], // the current entries of each source
    dropped: [Vec<usize>; SOURCES],
    legs: [[Option<Offer>; SOURCES]; SOURCES], // useful arrivals, by gate reached
    near: Cuts,                                // least possible price of each gate
}

impl Floor<'_> {
    // The goal keeps its real price and never expands. Other gates are
    // nominal unit leaves. Neither the source nor the start is reentered.
    fn flood(&mut self, source: usize, all: bool) {
        let base = self.entries.len();
        let root = self.roots[source];
        self.fields[source] = 0..0;
        self.dropped[source].clear();
        for legs in &mut self.legs {
            legs[source] = None;
        }
        let mut f = self.away[root];
        // Nothing improves on zero, so neither is entered again.
        self.best[self.roots[0]] = 0;
        self.best[root] = 0;
        // Goalward unit steps settle at once, depth first in cell order.
        // Only increases go through the heap, where they begin a new word.
        let mut run = vec![(root, UNSEEN)];
        let mut heap = BinaryHeap::new();
        loop {
            let (cell, parent) = if let Some(next) = run.pop() {
                next
            } else if let Some(Reverse((next, place))) = heap.pop() {
                let cell = self.origins[place];
                if next != self.best[cell] {
                    continue;
                }
                f = next;
                (cell, UNSEEN)
            } else {
                break;
            };
            let i = self.entries.len();
            let word = self.word(cell, parent).unwrap_or(i);
            let offer = Offer { f, word, cell };
            let link = std::mem::replace(&mut self.heads[cell], i);
            if i == self.entries.capacity() {
                // Doubling would waste a board or more on many gates.
                self.entries.reserve_exact(self.away.len() / 2 + 1);
                self.parents.reserve_exact(self.away.len() / 2 + 1);
            }
            self.entries.push(Entry { offer, link });
            self.parents.push(parent);
            if cell != root {
                if !all && link != UNSEEN && self.beaten(source, offer) {
                    self.dropped[source].push(i);
                    continue;
                }
                if let Some(gate) = self.roots.iter().position(|&v| v == cell) {
                    self.legs[gate][source] = Some(offer);
                    continue;
                }
            }
            let h = self.away[cell];
            if h == 0 {
                continue;
            }
            let tail = run.len();
            let costs = self.grid.traversal_costs();
            self.grid
                .for_each_neighbor4(self.grid.point_from_index(cell), |_, v| {
                    // The start and source are excluded from the cost bound.
                    if self.best[v] == 0 {
                        return;
                    }
                    let next = f - h + costs[v] + self.away[v];
                    if next < self.best[v] {
                        self.best[v] = next;
                        if next == f {
                            run.push((v, word));
                        } else {
                            heap.push(Reverse((next, self.places[v])));
                        }
                    }
                });
            if run.len() == tail + 2 && run[tail].0 < run[tail + 1].0 {
                run.swap(tail, tail + 1);
            }
        }
        self.best[self.roots[0]] = UNSEEN;
        for x in &self.entries[base..] {
            self.best[x.offer.cell] = UNSEEN;
        }
        self.fields[source] = base..self.entries.len();
    }

    fn at(&self, cell: usize) -> impl Iterator<Item = usize> {
        linked(&self.entries, self.heads[cell])
    }

    fn find(&self, source: usize, cell: usize) -> Option<Offer> {
        let i = self.at(cell).find(|i| self.fields[source].contains(i))?;
        Some(self.entries[i].offer)
    }

    // The word ending at a cell after this parent, or starting there.
    fn word(&self, cell: usize, parent: usize) -> Option<usize> {
        self.at(cell)
            .find(|&i| self.entries[i].offer.word == i && self.parents[i] == parent)
    }

    // Can this offer never be the only winner? However the search reached the
    // gate, compare going on from the gate before it, both at unit tolls. A
    // dearer gate only adds to its own offers. The earlier gate has a lower
    // price, so of equal winners the one with the least gate price survives.
    fn beaten(&self, source: usize, offer: Offer) -> bool {
        let h = self.away[self.roots[source]];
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
                let h = self.away[self.roots[a]];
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
        let cell = |i: usize| self.entries[i].offer.cell;
        let h = |i: usize| self.away[cell(i)];
        let up = |i: usize| self.parents[i];
        let (mut x, mut y) = (a, b);
        while h(x) < h(y) {
            x = up(x);
            if x == UNSEEN {
                return true; // its origin is nearer
            }
        }
        while h(y) < h(x) {
            y = up(y);
            if y == UNSEEN {
                return false;
            }
        }
        if x == y {
            return h(a) > h(b);
        }
        while up(x) != up(y) {
            (x, y) = (up(x), up(y));
            if x == UNSEEN || y == UNSEEN {
                return x == UNSEEN;
            }
        }
        cell(x) < cell(y)
    }

    fn settle(&mut self) {
        self.near[0] = 0;
        let mut again = 0usize;
        let mut floods = [0; SOURCES];
        loop {
            // Nearest first makes each least price final before its flood.
            let next = (0..self.roots.len())
                .filter(|&i| again >> i & 1 != 0 || (floods[i] == 0 && self.near[i] != UNSEEN))
                .min_by_key(|&i| self.near[i]);
            let Some(a) = next else {
                break;
            };
            again &= !(1 << a);
            floods[a] += 1;
            let known = self.legs;
            self.flood(a, a == 0 || floods[a] > 2);
            // A new leg can revive offers dropped without it, and a new field
            // can withdraw what others were compared with.
            let mut stale = floods[a] > 1;
            for (b, legs) in self.legs.iter().enumerate() {
                if let Some(leg) = legs[a] {
                    let price = self.near[a].saturating_add(leg.f - self.away[self.roots[b]]);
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
                    .all(|&x| self.beaten(i, self.entries[x].offer))
                {
                    again |= 1 << i;
                }
            }
        }
    }

    // Preorder ranks from one, by the entry naming each word. Parents come
    // before children, and a word has at most two one step closer to the goal.
    fn ranks(&mut self) -> Vec<usize> {
        let m = self.entries.len();
        let cell = |i: usize| self.entries[i].offer.cell;
        let mut ranks = vec![1; m]; // subtree sizes at first
        let mut child = vec![UNSEEN; m];
        let mut after = vec![1; m]; // distance from the parent's rank
        for i in (0..m).rev().filter(|&i| self.entries[i].offer.word == i) {
            let up = self.parents[i];
            if up == UNSEEN {
                self.best[self.places[cell(i)]] = i;
                continue;
            }
            ranks[up] += ranks[i];
            let twin = std::mem::replace(&mut child[up], i);
            if twin != UNSEEN {
                let (a, b) = if cell(i) < cell(twin) {
                    (i, twin)
                } else {
                    (twin, i)
                };
                after[b] += ranks[a];
            }
        }
        let mut next = 1;
        for &i in self.best.iter().filter(|&&i| i != UNSEEN) {
            next += std::mem::replace(&mut ranks[i], next);
        }
        for i in 0..m {
            let up = self.parents[i];
            if up != UNSEEN && self.entries[i].offer.word == i {
                ranks[i] = ranks[up] + after[i];
            }
        }
        ranks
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
        let mut open = grid.clone();
        for &p in doors {
            open.set_cell(p, Cell::Open).unwrap();
            open.set_traversal_cost(p, 1).unwrap();
        }
        let away: Vec<_> = (0..n)
            .map(|v| manhattan_distance(grid.point_from_index(v), trip.goal))
            .collect();
        let mut slots = vec![0; grid.width() + grid.height()];
        for &h in &away {
            slots[h + 1] += 1;
        }
        for h in 1..slots.len() {
            slots[h] += slots[h - 1];
        }
        let mut origins = vec![0; n];
        let places: Vec<_> = away
            .iter()
            .enumerate()
            .map(|(v, &h)| {
                let place = slots[h];
                slots[h] += 1;
                origins[place] = v;
                place
            })
            .collect();
        let mut floor = Floor {
            grid: &open,
            roots: &roots,
            away,
            origins,
            places,
            best: vec![UNSEEN; n],
            entries: Vec::with_capacity(n),
            parents: Vec::with_capacity(n),
            heads: vec![UNSEEN; n],
            fields: Default::default(),
            dropped: Default::default(),
            legs: [[None; SOURCES]; SOURCES],
            near: [UNSEEN; SOURCES],
        };
        floor.settle();
        let ranks = floor.ranks();
        let Floor {
            away,
            mut entries,
            mut heads,
            fields,
            dropped,
            ..
        } = floor;
        heads.fill(UNSEEN);
        // Compact in place, in flooding order. Later floods replace earlier.
        let mut sources: Vec<_> = roots
            .iter()
            .map(|&root| Source {
                h: away[root],
                seed: 0,
                arrivals: [None; SOURCES],
                span: 0..0,
                shared: Vec::new(),
            })
            .collect();
        let mut turns: Vec<_> = (0..roots.len()).collect();
        turns.sort_unstable_by_key(|&a| fields[a].start);
        let mut end = 0;
        for a in turns {
            let base = end;
            let mut dropped = dropped[a].iter().peekable();
            for i in fields[a].clone() {
                let mut x = entries[i].offer;
                x.word = ranks[x.word];
                if dropped.next_if(|&&d| d == i).is_some() {
                    continue;
                }
                if x.cell == roots[a] {
                    sources[a].seed = x.word;
                } else if let Some(b) = roots.iter().position(|&v| v == x.cell) {
                    sources[a].arrivals[b] = Some(x);
                    continue; // a leaf, never an ordinary offer
                }
                let link = std::mem::replace(&mut heads[x.cell], end);
                entries[end] = Entry { offer: x, link };
                end += 1;
            }
            sources[a].span = base..end;
        }
        entries.truncate(end);
        entries.shrink_to_fit();
        let mut index = Self {
            sources,
            entries,
            heads,
            shared: Shared::default(),
            max_sum,
        };
        let bits = usize::BITS as usize;
        for a in 0..roots.len() {
            let base = index.sources[a].span.start;
            let order = index.order(a);
            let mut shared = Vec::with_capacity(order.len() / bits + 1);
            let mut before = 0;
            for (i, block) in order.chunks(bits).enumerate() {
                let mut word = 0usize;
                for (j, x) in block.iter().enumerate() {
                    let alone =
                        x.link == UNSEEN && index.heads[x.offer.cell] == base + i * bits + j;
                    word |= usize::from(!alone) << j;
                }
                shared.push((before, word));
                before += word.count_ones() as usize;
            }
            if order.len().is_multiple_of(bits) {
                shared.push((before, 0));
            }
            index.sources[a].shared = shared;
        }
        index.shared = Shared::build(&index);
        Some(index)
    }

    fn order(&self, source: usize) -> &[Entry] {
        &self.entries[self.sources[source].span.clone()]
    }

    // Sources with an offer at a cell, with its position in their order.
    fn spots(&self, cell: usize) -> impl Iterator<Item = (usize, usize)> {
        linked(&self.entries, self.heads[cell]).map(|i| {
            let mut spans = self.sources.iter().map(|s| &s.span);
            let a = spans.position(|s| s.contains(&i)).unwrap();
            (a, i - self.sources[a].span.start)
        })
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
                if settled[b] || price == 0 {
                    continue;
                }
                let Some(leg) = source.arrivals[b] else {
                    continue;
                };
                let dest = &self.sources[b];
                let (f, mut word) = source.key(labels[a], leg);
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

pub(super) struct Preview<'a> {
    session: &'a DoorVisits,
    index: &'a Index,
    labels: [Key; SOURCES],
    ends: Cuts,
    pub(super) visits: usize,
    pub(super) cost: Option<usize>,
}

impl DoorVisits {
    pub(super) fn new(
        grid: Grid,
        start: Point,
        goal: Point,
        doors: &[Point],
    ) -> Result<Self, Invalid> {
        let trip = SearchRequest::new(start, goal);
        search::validate_request(&grid, trip).map_err(Invalid::Endpoint)?;
        if doors.is_empty() || doors.len() >= SOURCES {
            return Err(Invalid::Count);
        }
        for (i, &p) in doors.iter().enumerate() {
            if !grid.contains(p) || p == start || p == goal || doors[..i].contains(&p) {
                return Err(Invalid::Door(p));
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

    pub(super) fn grid(&self) -> &Grid {
        &self.grid
    }

    /// A complete vector, in designation order. Reject a bad arity before
    /// mutating the grid (including its optional connectivity shortcut).
    pub(super) fn edit(&mut self, prices: &[Option<NonZeroUsize>]) -> Result<(), Invalid> {
        if prices.len() != self.doors.len() {
            return Err(Invalid::Count);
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

    /// None is a refusal. A quoted cost of None is a proven disconnection.
    pub(super) fn quote(&self) -> Option<Preview<'_>> {
        let index = self.index.as_ref()?;
        let mut q = Preview {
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
                q.ends[i] = index.order(i).len();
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

impl Preview<'_> {
    fn key(&self, a: usize, x: Offer) -> Key {
        self.index.sources[a].key(self.labels[a], x)
    }

    // Most prices differ, so build words only for ties.
    fn earlier(&self, (a, x): (usize, Offer), (b, y): (usize, Offer)) -> bool {
        let (f, g) = (self.labels[a].0 + x.f, self.labels[b].0 + y.f);
        f < g || (f == g && self.key(a, x) < self.key(b, y))
    }

    // The winning source and offer at a cell.
    fn physical(&self, v: usize) -> Option<(usize, Offer)> {
        self.index
            .spots(v)
            .filter(|&(a, pos)| pos < self.ends[a])
            .map(|(a, pos)| (a, self.index.order(a)[pos].offer))
            .reduce(|x, y| if self.earlier(y, x) { y } else { x })
    }

    fn prefixes(&self, key: &Key, lo: &Cuts, hi: &Cuts) -> Cuts {
        let mut cuts = *lo;
        for (i, source) in self.index.sources.iter().enumerate() {
            if lo[i] != hi[i] {
                let bound = source.local(&self.labels[i], key);
                let order = &self.index.order(i)[lo[i]..hi[i]];
                cuts[i] += order.partition_point(|x| (x.offer.f, x.offer.word) <= bound);
            }
        }
        cuts
    }

    /// One-based live rank. Weight middles by interval size; each round
    /// discards the pivot and, up to price ties, a quarter of the offers.
    /// Coverage equal to rank can still describe a late duplicate.
    pub(super) fn select(&self, rank: usize) -> Option<usize> {
        if rank == 0 || rank > self.visits {
            return None;
        }
        let mut lo = [0; SOURCES];
        let mut hi = self.ends;
        let mut answer = None;
        let mut mids = [(0, 0); SOURCES];
        // Blocks of shared cells that the remaining offers can still change.
        let shared = &self.index.shared;
        let mut open: Vec<_> = shared.blocks.iter().collect();
        let mut settled = 0;
        loop {
            // Any remaining offer is a valid pivot. Prices alone balance it.
            let mut len = 0;
            let mut weight = 0;
            for i in 0..self.index.sources.len() {
                let size = hi[i] - lo[i];
                if size != 0 {
                    let x = self.index.order(i)[lo[i] + size / 2].offer;
                    mids[len] = (self.labels[i].0 + x.f, i);
                    len += 1;
                    weight += size;
                }
            }
            if len == 0 {
                return answer;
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
            let x = self.index.order(i)[lo[i] + size / 2].offer;
            let (key, cell) = (self.key(i, x), x.cell);
            let cuts = self.prefixes(&key, &lo, &hi);
            let count: usize = open.iter().map(|b| shared.count(b, &cuts)).sum();
            if self.index.alone(&cuts) + settled + count < rank {
                lo = cuts;
            } else {
                answer = Some(cell);
                hi = cuts;
                for (a, pos) in self.index.spots(cell) {
                    let x = self.index.order(a)[pos].offer;
                    if pos >= lo[a] && pos < hi[a] && self.key(a, x) == key {
                        hi[a] = pos;
                    }
                }
            }
            if open.len() < 12 {
                continue; // cheaper to recount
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

    pub(super) fn exhausted(&self, cap: usize) -> bool {
        let stop = cap.max(1);
        stop < self.visits || (stop == self.visits && self.cost.is_none())
    }

    pub(super) fn result(&self, cap: Option<usize>) -> SearchResult {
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
                assert_eq!(q.select(i + 1), Some(v));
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
    fn start_toll_does_not_count_against_the_trip() {
        let [start, door, goal] = [0, 1, 2].map(|x| Point::new(x, 0));
        let mut grid = Grid::new(3, 1).unwrap();
        grid.set_traversal_cost(start, usize::MAX).unwrap();
        let trip = SearchRequest::new(start, goal);
        let expected = AStar.search(&grid, trip);
        let gates = DoorVisits::new(grid, start, goal, &[door]).unwrap();
        let q = gates.quote().unwrap();
        assert_eq!((q.cost, q.visits), (Some(2), 3));
        assert_eq!(q.result(None), expected);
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
