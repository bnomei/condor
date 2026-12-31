//! Private `grid_preprocessing` candidate for live A* visits with one editable door.
//!
//! Merge offers from the start and the door for a fixed four-way trip. Each
//! physical cell counts once, regardless of heap traffic. Other edits require
//! rebuilding the streams. The `door_visits` module handles multiple doors.

use std::{
    cmp::Reverse,
    collections::{BinaryHeap, VecDeque},
    num::NonZeroUsize,
};

use super::{UNSEEN, jps_cardinal::manhattan_distance};
use crate::{
    BudgetExhausted, Cell, Grid, GridSearchError, Path, Point, SearchRequest, SearchResult, search,
};

pub(crate) mod door_visits;

pub(super) struct VisitStreams {
    grid: Grid,
    trip: SearchRequest,
    door: Point,
    index: Option<Index>,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Invalid {
    Endpoint(GridSearchError),
    Door(Point),
}

enum Index {
    Narrow(Table<u32>),
    Wide(Table<usize>),
}

struct Table<W> {
    sources: [Stream<W>; 2],
    overlap: Wavelet,
    arrival: Option<(usize, W)>, // estimate and word of a nominal unit door
    door_h: usize,
    max_toll: usize,
}

// A settled cell and its word: the seed that opened its run at one estimate,
// then the tied moves since. While searching, `word` holds the distance to the
// goal, afterwards the word's preorder rank. The low bit marks a seed.
#[derive(Clone, Copy)]
struct Offer<W> {
    word: W,
    cell: W,
}

// Settlement order through the goal, or the end of the bounded search.
struct Stream<W> {
    order: Vec<Offer<W>>,
    levels: Vec<(usize, usize)>, // rising estimates, each with its first offer
    position: Vec<W>,            // by cell, no entries at all for an unused stream
}

// Two streams settle each cell at most twice, so doubled ranks and seed flags
// stay below four per cell. So do the queued seeds, one per cell and side.
fn fits_narrow(cells: usize) -> bool {
    cells <= u32::MAX as usize / 4
}

// Table entries for cells, positions and words. A pair compares both at once.
trait Word: Copy + Ord {
    const NONE: Self;
    type Pair: Copy + Ord;
    fn pack(value: usize) -> Self;
    fn get(self) -> usize;
    fn pair(self, cell: Self) -> Self::Pair;
    fn split(pair: Self::Pair) -> (usize, usize);
}

impl Word for u32 {
    const NONE: Self = u32::MAX;
    type Pair = u64;
    fn pack(value: usize) -> Self {
        value as u32
    }
    fn get(self) -> usize {
        self as usize
    }
    fn pair(self, cell: Self) -> u64 {
        u64::from(self) << 32 | u64::from(cell)
    }
    fn split(pair: u64) -> (usize, usize) {
        ((pair >> 32) as usize, pair as u32 as usize)
    }
}

impl Word for usize {
    const NONE: Self = usize::MAX;
    type Pair = (usize, usize);
    fn pack(value: usize) -> Self {
        value
    }
    fn get(self) -> usize {
        self
    }
    fn pair(self, cell: Self) -> (usize, usize) {
        (self, cell)
    }
    fn split(pair: (usize, usize)) -> (usize, usize) {
        pair
    }
}

// Seeds less than 64 above the current estimate share a ring of chains.
// Larger gaps go to the heap to avoid aliasing a live ring slot.
struct Seeds<W: Word> {
    heads: [W; 64],
    filed: u64, // a bit per nonempty chain
    links: Vec<Link<W>>,
    spare: W,
    far: BinaryHeap<Reverse<(usize, W::Pair)>>,
}

struct Link<W> {
    h: W,
    cell: W,
    next: W,
}

impl<W: Word> Seeds<W> {
    fn new() -> Self {
        Self {
            heads: [W::NONE; 64],
            filed: 0,
            links: Vec::new(),
            spare: W::NONE,
            far: BinaryHeap::new(),
        }
    }

    // `next` lies above the open level `f`.
    fn push(&mut self, f: usize, next: usize, h: usize, cell: usize) {
        let (h, cell) = (W::pack(h), W::pack(cell));
        if next - f >= 64 {
            self.far.push(Reverse((next, h.pair(cell))));
            return;
        }
        let slot = next % 64;
        let link = Link {
            h,
            cell,
            next: self.heads[slot],
        };
        if self.spare == W::NONE {
            self.heads[slot] = W::pack(self.links.len());
            self.links.push(link);
        } else {
            let at = self.spare.get();
            self.heads[slot] = self.spare;
            self.spare = self.links[at].next;
            self.links[at] = link;
        }
        self.filed |= 1 << slot;
    }

    // Move the seeds that still hold the next level's estimate into `level`,
    // the closest last.
    fn open(&mut self, f: usize, best: &[usize], level: &mut Vec<W::Pair>) -> Option<usize> {
        let near = (self.filed != 0).then(|| {
            let ahead = self.filed.rotate_right((f % 64) as u32);
            f + ahead.trailing_zeros() as usize
        });
        let far = self.far.peek().map(|&Reverse((next, _))| next);
        let next = near.into_iter().chain(far).min()?;
        let mut add = |seed: W::Pair| {
            if best[W::split(seed).1] == next {
                level.push(seed);
            }
        };
        if near == Some(next) {
            let slot = next % 64;
            let mut at = std::mem::replace(&mut self.heads[slot], W::NONE);
            self.filed ^= 1 << slot;
            while at != W::NONE {
                let link = &mut self.links[at.get()];
                add(link.h.pair(link.cell));
                let after = std::mem::replace(&mut link.next, self.spare);
                self.spare = std::mem::replace(&mut at, after);
            }
        }
        while let Some(&Reverse((estimate, seed))) = self.far.peek()
            && estimate == next
        {
            self.far.pop();
            add(seed);
        }
        level.sort_unstable_by(|a, b| b.cmp(a));
        Some(next)
    }
}

impl<W: Word> Stream<W> {
    const UNUSED: Self = Self {
        order: Vec::new(),
        levels: Vec::new(),
        position: Vec::new(),
    };

    fn at(&self, cell: usize) -> Option<usize> {
        let &position = self.position.get(cell)?;
        (position != W::NONE).then_some(position.get())
    }

    fn start(&self, level: usize) -> usize {
        self.levels
            .get(level)
            .map_or(self.order.len(), |&(_, start)| start)
    }

    fn estimate(&self, position: usize) -> usize {
        let after = |&(_, start): &(usize, usize)| start <= position;
        self.levels[self.levels.partition_point(after) - 1].0
    }

    // Both streams use distance to the trip goal. The start stream treats
    // the door as a unit-cost leaf; the door stream cannot reenter the start.
    // Each improved goal offer tightens `limit` for subsequent offers.
    fn build(
        grid: &Grid,
        trip: SearchRequest,
        door: usize,
        root: usize,
        mut limit: usize,
        best: &mut [usize],
    ) -> Self {
        let start = grid.index_of(trip.start).unwrap();
        let (cells, costs) = (grid.cells(), grid.traversal_costs());
        let (w, goal) = (grid.width(), trip.goal);
        let mut f = manhattan_distance(grid.point_from_index(root), goal);
        best.fill(UNSEEN);
        best[root] = f;
        let mut stream = Self {
            order: Vec::new(),
            levels: vec![(f, 0)],
            position: vec![W::NONE; grid.cell_count()],
        };
        // A tied child is closer than all waiting peers, so a level is a
        // preorder walk. Only the seeds of later levels need sorting.
        let mut run = vec![(root, f, true)];
        let mut level = Vec::new();
        let mut seeds = Seeds::<W>::new();
        loop {
            let (cell, h, seed) = if let Some(child) = run.pop() {
                child
            } else if let Some(seed) = level.pop() {
                let (h, cell) = W::split(seed);
                (cell, h, true)
            } else if let Some(next) = seeds.open(f, best, &mut level) {
                f = next;
                if !level.is_empty() {
                    stream.levels.push((f, stream.order.len()));
                }
                continue;
            } else {
                break;
            };
            let offer = Offer {
                word: W::pack(h << 1 | usize::from(seed)),
                cell: W::pack(cell),
            };
            stream.position[cell] = W::pack(stream.order.len());
            stream.order.push(offer);
            if h == 0 {
                break;
            }
            if cell == door && cell != root {
                continue;
            }
            let (x, y) = (cell % w, cell / w);
            // Descending, to walk tied children in index order.
            for (inside, v, closer) in [
                (cell + w < cells.len(), cell + w, y < goal.y),
                (x + 1 < w, cell + 1, x < goal.x),
                (x > 0, cell.wrapping_sub(1), x > goal.x),
                (y > 0, cell.wrapping_sub(w), y > goal.y),
            ] {
                if !inside || v == start || v == root {
                    continue;
                }
                let toll = if v == door {
                    1
                } else if cells[v] == Cell::Open {
                    costs[v]
                } else {
                    continue;
                };
                let distance = if closer { h - 1 } else { h + 1 };
                let next = f - h + toll + distance;
                if next < best[v] && next <= limit {
                    best[v] = next;
                    if distance == 0 {
                        // At equal estimates the goal wins with distance zero.
                        limit = next - 1;
                    }
                    if next == f {
                        run.push((v, distance, false));
                    } else {
                        seeds.push(f, next, distance, v);
                    }
                }
            }
        }
        stream.order.shrink_to_fit();
        stream.levels.shrink_to_fit();
        stream
    }
}

// Rank the words of both streams together. Seeds go by distance, then index.
// Each stream lists the words of one seed in preorder, so merge the two lists:
// the closer head is still inside a branch that the other has left or skipped,
// and equally close heads are siblings, in index order, or the same word.
fn rank<W: Word>(sources: &mut [Stream<W>; 2], grid: &Grid, goal: Point, chain: &mut [usize]) {
    chain.fill(UNSEEN);
    for x in sources.iter().flat_map(|s| &s.order) {
        if x.word.get() & 1 == 1 {
            chain[x.cell.get()] = 0;
        }
    }
    let mut heads = vec![UNSEEN; grid.width() + grid.height()];
    for (y, row) in chain.chunks_exact_mut(grid.width()).enumerate().rev() {
        for (x, link) in row.iter_mut().enumerate().rev() {
            if *link == 0 {
                let head = &mut heads[manhattan_distance(Point::new(x, y), goal)];
                *link = std::mem::replace(head, y * grid.width() + x);
            }
        }
    }
    let end = W::NONE.pair(W::NONE);
    let mut next = 0;
    for mut seed in heads {
        while seed != UNSEEN {
            let mut at = [0, 1].map(|i| {
                let s = &sources[i];
                s.at(seed).filter(|&p| s.order[p].word.get() & 1 == 1)
            });
            let mut low = 1;
            loop {
                let keys = [0, 1].map(|i| {
                    at[i]
                        .and_then(|p| sources[i].order.get(p))
                        .filter(|x| x.word.get() & 1 == low)
                        .map_or(end, |x| x.word.pair(x.cell))
                });
                let least = keys[0].min(keys[1]);
                if least == end {
                    break;
                }
                for i in 0..2 {
                    if keys[i] == least
                        && let Some(p) = &mut at[i]
                    {
                        sources[i].order[*p].word = W::pack(next << 1 | low);
                        *p += 1;
                    }
                }
                next += 1;
                low = 0;
            }
            seed = chain[seed];
        }
    }
}

// The start stream stopped at the goal without settling the door. Apply the
// toll bound if the door connects to a previously offered cell without going
// through the goal: A* never makes offers from the goal.
fn connects(grid: &Grid, trip: SearchRequest, door: Point, best: &mut [usize]) -> bool {
    let mut open = VecDeque::from([door]);
    let mut met = best[grid.index_of(door).unwrap()] != UNSEEN;
    while !met && let Some(at) = open.pop_front() {
        let distance = manhattan_distance(at, trip.start);
        grid.for_each_neighbor4(at, |p, v| {
            if p == trip.goal || best[v] == 0 {
                return;
            }
            met |= best[v] != UNSEEN;
            best[v] = 0;
            if manhattan_distance(p, trip.start) < distance {
                open.push_front(p);
            } else {
                open.push_back(p);
            }
        });
    }
    met
}

// Wavelet matrix for counting cells common to two stream prefixes. In A's
// order, store each cell's position in B or len(B) if absent. Stable bit
// partitions and packed prefix ranks count positions below B's cutoff.
struct Wavelet {
    swapped: bool, // the second stream is shorter and comes first here
    stride: usize,
    zeros: Vec<usize>,          // one count per level, from the highest bit
    words: Vec<(usize, usize)>, // per level, ones before this word, then the bits
}

impl Wavelet {
    fn new<W: Word>([mut a, mut b]: [&Stream<W>; 2]) -> Self {
        let bits = usize::BITS as usize;
        let swapped = a.order.len() > b.order.len() && !b.order.is_empty();
        if swapped {
            std::mem::swap(&mut a, &mut b);
        }
        let (len, m) = (a.order.len(), b.order.len());
        let mut values = Vec::with_capacity(len);
        values.extend(
            a.order
                .iter()
                .map(|x| W::pack(b.at(x.cell.get()).unwrap_or(m))),
        );
        let mut high = vec![W::NONE; len];
        let depth = (usize::BITS - m.leading_zeros()) as usize;
        let mut zeros = Vec::with_capacity(depth);
        let stride = len / bits + 1;
        let mut words = vec![(0, 0); depth * stride];
        for (level, words) in words.chunks_exact_mut(stride).enumerate() {
            let bit = depth - 1 - level;
            let (mut low, mut ones) = (0, 0);
            for (w, word) in words.iter_mut().enumerate() {
                word.0 = ones;
                for i in w * bits..len.min((w + 1) * bits) {
                    // Keep the lows in place, they never overtake `i`.
                    let value: W = values[i];
                    let one = value.get() >> bit & 1;
                    word.1 |= one << (i % bits);
                    values[low] = value;
                    high[ones] = value;
                    low += 1 - one;
                    ones += one;
                }
            }
            values[low..].copy_from_slice(&high[..ones]);
            zeros.push(low);
        }
        Self {
            swapped,
            stride,
            zeros,
            words,
        }
    }

    fn distinct(&self, [mut a, mut b]: [usize; 2]) -> usize {
        if a == 0 || b == 0 {
            return a + b;
        }
        if self.swapped {
            std::mem::swap(&mut a, &mut b);
        }
        let bits = usize::BITS as usize;
        let (mut left, mut right, mut common) = (0, a, 0);
        let depth = self.zeros.len();
        for (level, &zeros) in self.zeros.iter().enumerate() {
            let words = &self.words[level * self.stride..];
            let ones = |end: usize| {
                let (before, word) = words[end / bits];
                before + (word & ((1 << (end % bits)) - 1)).count_ones() as usize
            };
            let (l, r) = (ones(left), ones(right));
            if b >> (depth - 1 - level) & 1 == 0 {
                left -= l;
                right -= r;
            } else {
                common += (right - left) - (r - l);
                left = zeros + l;
                right = zeros + r;
            }
        }
        a + (b - common)
    }
}

impl Index {
    fn build(grid: &Grid, trip: SearchRequest, door: Point) -> Option<Self> {
        if fits_narrow(grid.cell_count()) {
            Table::build(grid, trip, door).map(Self::Narrow)
        } else {
            Table::build(grid, trip, door).map(Self::Wide)
        }
    }
}

impl<W: Word> Table<W> {
    fn build(grid: &Grid, trip: SearchRequest, door: Point) -> Option<Self> {
        let s = grid.index_of(trip.start)?;
        let d = grid.index_of(door)?;
        // A transformed offer may concatenate two simple legs, even when
        // their concatenation isn't simple. Bound both, plus h, below MAX.
        let mut max_toll = usize::MAX - grid.cell_count();
        for i in 0..grid.cell_count() {
            if i != s
                && i != d
                && let Some(w) = grid.traversal_cost_at_index(i)
            {
                max_toll = max_toll.checked_sub(w.checked_mul(2)?)?;
            }
        }
        if max_toll == 0 {
            return None;
        }
        let door_h = manhattan_distance(door, trip.goal);
        let g = grid.index_of(trip.goal)?;
        let mut best = vec![UNSEEN; grid.cell_count()];
        let a = Stream::<W>::build(grid, trip, d, s, UNSEEN, &mut best);
        let (door_at, goal_at) = (a.at(d), a.at(g));
        let mut connected = door_at.is_some();
        let b = if let Some(at) = door_at {
            // The least offer through the door already costs its arrival.
            let limit = goal_at.map_or(UNSEEN, |end| a.estimate(end) - a.estimate(at) + door_h);
            Stream::build(grid, trip, d, d, limit, &mut best)
        } else {
            // Every offer through the door would follow the goal, or there is
            // none. The arithmetic guard still needs to know which.
            connected = s != g && goal_at.is_some() && connects(grid, trip, door, &mut best);
            Stream::UNUSED
        };
        let mut sources = [a, b];
        if sources[1].order.is_empty() {
            for (x, word) in sources[0].order.iter_mut().zip(0..) {
                x.word = W::pack(word << 1 | x.word.get() & 1);
            }
        } else {
            rank(&mut sources, grid, trip.goal, &mut best);
        }
        drop(best);
        // Take the nominal arrival out of the first stream, where it is a leaf.
        let mut arrival = connected.then_some((door_h + 1, W::NONE));
        if let Some(at) = door_at {
            let a = &mut sources[0];
            arrival = Some((a.estimate(at), a.order.remove(at).word));
            a.position[d] = W::NONE;
            for (i, x) in a.order.iter().enumerate().skip(at) {
                a.position[x.cell.get()] = W::pack(i);
            }
            for (_, start) in &mut a.levels {
                *start -= usize::from(*start > at);
            }
        }
        let overlap = Wavelet::new(sources.each_ref());
        Some(Self {
            sources,
            overlap,
            arrival,
            door_h,
            max_toll,
        })
    }
}

// The point of the other offer if it is next to `at`, the point of `offer`.
fn beside<W: Word>(at: Point, offer: Offer<W>, other: Offer<W>, width: usize) -> Option<Point> {
    let (x, y) = (at.x, at.y);
    let (cell, other) = (offer.cell.get(), other.cell.get());
    if other + 1 == cell && x > 0 {
        Some(Point::new(x - 1, y))
    } else if cell + 1 == other && x + 1 < width {
        Some(Point::new(x + 1, y))
    } else if other + width == cell {
        Some(Point::new(x, y - 1))
    } else if cell + width == other {
        Some(Point::new(x, y + 1))
    } else {
        None
    }
}

// (estimate, shared word, optional continuation word). A nominal
// arrival is a leaf: no first-stream word can continue through that door.
type Key<W> = (usize, W, W);

// A level on the way back through one stream, cut to the live offers.
struct Cursor {
    level: usize,
    f: usize,
    start: usize,
    end: usize,
}

impl Cursor {
    // Go down to the last level at `f` or below. Zero stands for none.
    fn lower(&mut self, levels: &[(usize, usize)], shift: usize, f: usize) {
        while self.f > f {
            self.end = self.start;
            (self.f, self.start) = (0, 0);
            if self.level > 0 {
                self.level -= 1;
                let (estimate, start) = levels[self.level];
                (self.f, self.start) = (estimate + shift, start);
            } else {
                self.end = 0;
            }
        }
    }
}

pub(super) struct Quote<'a> {
    session: &'a VisitStreams,
    view: View<'a>,
    pub(super) visits: usize,
    pub(super) cost: Option<usize>,
}

enum View<'a> {
    Narrow(Live<'a, u32>),
    Wide(Live<'a, usize>),
}

// The live part of both streams at one price.
struct Live<'a, W> {
    index: &'a Table<W>,
    shift: Option<usize>,
    splice: Option<W>,
    ends: [usize; 2],
}

impl VisitStreams {
    pub(super) fn new(grid: Grid, start: Point, goal: Point, door: Point) -> Result<Self, Invalid> {
        let trip = SearchRequest::new(start, goal);
        search::validate_request(&grid, trip).map_err(Invalid::Endpoint)?;
        if !grid.contains(door) || door == start || door == goal {
            return Err(Invalid::Door(door));
        }
        let index = Index::build(&grid, trip, door);
        Ok(Self {
            grid,
            trip,
            door,
            index,
        })
    }

    pub(super) fn edit(&mut self, price: Option<NonZeroUsize>) {
        if let Some(price) = price {
            self.grid.set_cell(self.door, Cell::Open).unwrap();
            self.grid
                .set_traversal_cost(self.door, price.get())
                .unwrap();
        } else {
            self.grid.set_cell(self.door, Cell::Blocked).unwrap();
        }
    }

    pub(super) fn grid(&self) -> &Grid {
        &self.grid
    }

    /// `None` means arithmetic bounds failed: run A* on the edited grid with
    /// the same cap. A quote with `cost: None` means disconnection, but the
    /// search can still exhaust an expansion budget before reporting it.
    pub(super) fn quote(&self) -> Option<Quote<'_>> {
        match self.index.as_ref()? {
            Index::Narrow(index) => self.view(index, View::Narrow),
            Index::Wide(index) => self.view(index, View::Wide),
        }
    }

    fn view<'a, W: Word>(
        &'a self,
        index: &'a Table<W>,
        wrap: fn(Live<'a, W>) -> View<'a>,
    ) -> Option<Quote<'a>> {
        let mut live = Live {
            index,
            shift: None,
            splice: None,
            ends: [0, 0],
        };
        let mut cost = None;
        if self.grid.is_reachable(self.trip.start, self.trip.goal) {
            live.ends[0] = index.sources[0].order.len();
            if let (Some((f, word)), Some(price)) =
                (index.arrival, self.grid.traversal_cost(self.door))
            {
                if price > index.max_toll {
                    return None;
                }
                live.ends[1] = index.sources[1].order.len();
                live.shift = Some(f - index.door_h - 1 + price);
                live.splice = (price == 1).then_some(word);
            }
            if let Some(key) = live.physical(self.grid.index_of(self.trip.goal).unwrap()) {
                cost = Some(key.0);
                live.ends = live.prefixes(key);
            }
        }
        Some(Quote {
            session: self,
            visits: index.overlap.distinct(live.ends),
            cost,
            view: wrap(live),
        })
    }
}

impl Quote<'_> {
    /// Grid index of the live expansion at a one-based rank, or `None` out of range.
    pub(super) fn select(&self, rank: usize) -> Option<usize> {
        if rank == 0 || rank > self.visits {
            return None;
        }
        match &self.view {
            View::Narrow(live) => live.select(rank),
            View::Wide(live) => live.select(rank),
        }
    }

    /// A* checks the goal before the cap, even on the first visit with a zero cap.
    pub(super) fn exhausted(&self, cap: usize) -> bool {
        let stop = cap.max(1);
        stop < self.visits || (stop == self.visits && self.cost.is_none())
    }

    /// Applies the expansion cap before reconstructing an owned path.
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
        let VisitStreams { grid, trip, .. } = self.session;
        let path = match &self.view {
            View::Narrow(live) => live.path(grid, *trip, cost),
            View::Wide(live) => live.path(grid, *trip, cost),
        };
        search::found(path, self.visits)
    }
}

impl<W: Word> Live<'_, W> {
    // The words that break a tie at local estimate `f`.
    fn words(&self, source: usize, f: usize, x: Offer<W>) -> (W, W) {
        match self.splice {
            Some(word) if source == 1 && f == self.index.door_h => (word, x.word),
            _ => (x.word, W::pack(0)),
        }
    }

    fn shift(&self, source: usize) -> usize {
        if source == 0 { 0 } else { self.shift.unwrap() }
    }

    fn key(&self, source: usize, position: usize) -> Key<W> {
        let stream = &self.index.sources[source];
        let f = stream.estimate(position);
        let (word, next) = self.words(source, f, stream.order[position]);
        (f + self.shift(source), word, next)
    }

    fn physical(&self, v: usize) -> Option<Key<W>> {
        self.index
            .sources
            .iter()
            .enumerate()
            .filter_map(|(i, s)| {
                let pos = s.at(v)?;
                (pos < self.ends[i]).then(|| self.key(i, pos))
            })
            .min()
    }

    fn prefix(&self, source: usize, (f, word, next): Key<W>) -> usize {
        let s = &self.index.sources[source];
        let end = self.ends[source];
        if end == 0 || f < self.shift(source) {
            return 0;
        }
        let f = f - self.shift(source);
        let level = s.levels.partition_point(|&(estimate, _)| estimate < f);
        let start = s.start(level).min(end);
        if s.levels
            .get(level)
            .is_none_or(|&(estimate, _)| estimate > f)
        {
            return start;
        }
        let tied = &s.order[start..s.start(level + 1).min(end)];
        start + tied.partition_point(|&x| self.words(source, f, x) <= (word, next))
    }

    fn prefixes(&self, bound: Key<W>) -> [usize; 2] {
        [0, 1].map(|i| self.prefix(i, bound))
    }

    // Even equality can mean a late duplicate; find the *least* successful
    // key. Halve the longer remaining interval.
    fn select(&self, rank: usize) -> Option<usize> {
        if self.ends[1] == 0 {
            return Some(self.index.sources[0].order[rank - 1].cell.get());
        }
        let mut lo = [0, 0];
        let mut hi = self.ends;
        let mut answer = None;
        while lo != hi {
            let i = usize::from(hi[1] - lo[1] > hi[0] - lo[0]);
            let mid = lo[i] + (hi[i] - lo[i]) / 2;
            let key = self.key(i, mid);
            let mut ends = [mid + 1; 2];
            ends[1 - i] = self.prefix(1 - i, key);
            if self.index.overlap.distinct(ends) >= rank {
                if answer.is_none_or(|(old, _)| key < old) {
                    answer = Some((key, self.index.sources[i].order[mid].cell));
                }
                hi[i] = mid;
            } else {
                lo[i] = mid + 1;
            }
        }
        answer.map(|(_, v)| v.get())
    }

    // A strict step forgets the prefix, so select the first tight physical
    // parent, not an arbitrary winning source.
    fn path(&self, grid: &Grid, trip: SearchRequest, cost: usize) -> Path {
        let mut steps = Vec::with_capacity(manhattan_distance(trip.start, trip.goal) + 1);
        steps.push(trip.goal);
        let mut at = trip.goal;
        let mut g = cost;
        let shifts = [0, self.shift.unwrap_or(0)];
        // Estimates never rise on the way back, so neither do the levels.
        let mut cursors = [0, 1].map(|i| {
            let live = self.ends[i];
            let before = |&(_, start): &(usize, usize)| start < live;
            Cursor {
                level: self.index.sources[i].levels.partition_point(before),
                f: UNSEEN,
                start: live,
                end: live,
            }
        });
        let mut h = 0;
        let mut offer: Option<(usize, usize)> = None;
        while at != trip.start {
            g -= grid.traversal_cost(at).unwrap();
            // In preorder, the offer before a tied child is either its parent
            // at h + 1 or in an earlier sibling's subtree at h or less.
            if let Some((i, position)) = offer
                && let order = &self.index.sources[i].order
                && let Some(&[before, x]) = order.get(position.wrapping_sub(1)..=position)
                && x.word.get() & 1 == 0
                && let Some(p) = beside(at, x, before, grid.width())
                && manhattan_distance(p, trip.goal) == h + 1
            {
                h += 1;
                at = p;
                offer = Some((i, position - 1));
                steps.push(at);
                continue;
            }
            let mut parent = None;
            for (i, s) in self.index.sources.iter().enumerate() {
                // A tight parent is one step farther or closer.
                let cursor = &mut cursors[i];
                cursor.lower(&s.levels, shifts[i], g + h + 1);
                if cursor.end == 0 || cursor.f + 1 < g + h {
                    continue;
                }
                let &mut Cursor { f, start, end, .. } = cursor;
                grid.for_each_neighbor4(at, |p, v| {
                    let position = s.position[v].get();
                    if position >= end {
                        return;
                    }
                    let f = if position >= start {
                        f
                    } else {
                        s.estimate(position) + shifts[i]
                    };
                    if g + manhattan_distance(p, trip.goal) == f {
                        let key = (f, self.words(i, f - shifts[i], s.order[position]));
                        if parent.is_none_or(|(old, _)| key < old) {
                            parent = Some((key, p));
                            offer = Some((i, position));
                        }
                    }
                });
            }
            let ((f, _), p) = parent.expect("a live tight predecessor");
            h = f - g;
            at = p;
            steps.push(at);
        }
        steps.reverse();
        Path::from_steps_with_cost(steps, cost).unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AStar, Pathfinder, SearchBudget};

    #[test]
    fn opening_a_tied_branch_changes_live_order_and_the_cap_but_not_the_path() {
        let grid = Grid::try_from_rows(["11#", "#13"]).unwrap();
        let trip = SearchRequest::new(Point::new(0, 0), Point::new(2, 1));
        let mut preview = VisitStreams::new(grid, trip.start, trip.goal, Point::new(0, 1)).unwrap();
        let original = AStar.search(preview.grid(), trip).unwrap();
        for (price, live) in [(0, &[0, 1, 4, 5][..]), (1, &[0, 1, 4, 3, 5][..])] {
            preview.edit(NonZeroUsize::new(price));
            let q = preview.quote().unwrap();
            let actual = AStar.search(preview.grid(), trip).unwrap();
            assert_eq!(actual.path(), original.path());
            assert_eq!(q.result(None), Ok(actual));
            assert_eq!(q.visits, live.len());
            for (i, &cell) in live.iter().enumerate() {
                assert_eq!(q.select(i + 1), Some(cell));
            }
            assert_eq!(q.select(q.visits + 1), None);
            assert_eq!(q.exhausted(4), price == 1);
            for cap in [0, 4, 5] {
                let request = trip.with_budget(SearchBudget::max_expansions(cap));
                assert_eq!(q.result(Some(cap)), AStar.search(preview.grid(), request));
            }
        }
    }

    #[test]
    fn reopening_does_not_restore_an_indexed_zero_visit_miss() {
        let mut grid = Grid::try_from_rows(["111#1", "111#1"]).unwrap();
        grid.index_reachability();
        let trip = SearchRequest::new(Point::new(0, 0), Point::new(4, 1));
        let mut preview = VisitStreams::new(grid, trip.start, trip.goal, Point::new(1, 0)).unwrap();
        for (price, visits) in [(1, 0), (2, 0), (0, 5), (1, 6)] {
            preview.edit(NonZeroUsize::new(price));
            let q = preview
                .quote()
                .expect("a disconnected trip is a quoted miss");
            assert_eq!((q.cost, q.visits), (None, visits));
            assert_eq!(q.exhausted(visits), visits != 0);
            assert_eq!(q.select(visits + 1), None);
            for cap in [0, visits, visits + 1] {
                let request = trip.with_budget(SearchBudget::max_expansions(cap));
                assert_eq!(q.result(Some(cap)), AStar.search(preview.grid(), request));
            }
        }
    }

    #[test]
    fn wide_tables_take_over_past_the_narrow_limit_with_the_same_replies() {
        let limit = (1 << 30) - 1;
        assert!(fits_narrow(limit) && !fits_narrow(limit + 1));
        // Every entry stays clear of the sentinel up to there.
        let entry = u32::pack(4 * limit - 1);
        assert_eq!(entry.get(), 4 * limit - 1);
        assert!(entry < u32::NONE);
        assert_eq!(
            u32::split(entry.pair(entry)),
            (4 * limit - 1, 4 * limit - 1)
        );

        let grid = Grid::try_from_rows(["112#", "1131", "2111"]).unwrap();
        let (start, goal, door) = (Point::new(0, 0), Point::new(3, 2), Point::new(1, 1));
        let mut narrow = VisitStreams::new(grid.clone(), start, goal, door).unwrap();
        assert!(matches!(narrow.index, Some(Index::Narrow(_))));
        let mut wide = VisitStreams::new(grid, start, goal, door).unwrap();
        wide.index = Table::build(&wide.grid, wide.trip, door).map(Index::Wide);
        for price in [1, 2, 0, 5, usize::MAX, 1] {
            narrow.edit(NonZeroUsize::new(price));
            wide.edit(NonZeroUsize::new(price));
            let (a, b) = (narrow.quote(), wide.quote());
            assert_eq!(a.is_some(), price != usize::MAX);
            assert_eq!(a.is_some(), b.is_some());
            if let (Some(a), Some(b)) = (a, b) {
                assert_eq!(a.result(None), AStar.search(narrow.grid(), narrow.trip));
                assert_eq!(a.result(None), b.result(None));
                for rank in 0..=a.visits + 1 {
                    assert_eq!(a.select(rank), b.select(rank));
                }
            }
        }
    }

    #[test]
    fn a_door_beyond_the_goal_keeps_its_arithmetic_guard() {
        // Only the second grid has a route to the door avoiding the goal.
        // It needs the toll guard even though A* stops before visiting the door.
        for (rows, guarded) in [(["1111", "###1"], false), (["1111", "1111"], true)] {
            let grid = Grid::try_from_rows(rows).unwrap();
            let trip = SearchRequest::new(Point::new(0, 0), Point::new(2, 0));
            let bound = usize::MAX - grid.cell_count() - 2 * if guarded { 6 } else { 3 };
            let mut preview =
                VisitStreams::new(grid, trip.start, trip.goal, Point::new(3, 1)).unwrap();
            for price in [1, bound, bound + 1, usize::MAX] {
                preview.edit(NonZeroUsize::new(price));
                let quote = preview.quote();
                assert_eq!(quote.is_none(), guarded && price > bound);
                if let Some(q) = quote {
                    assert_eq!(q.result(None), AStar.search(preview.grid(), trip));
                }
            }
        }
    }

    #[test]
    fn a_declined_toll_still_has_a_route_on_the_edited_grid() {
        let trip = SearchRequest::new(Point::new(0, 0), Point::new(2, 0));
        let mut preview = VisitStreams::new(
            Grid::new(3, 1).unwrap(),
            trip.start,
            trip.goal,
            Point::new(1, 0),
        )
        .unwrap();
        let bound = usize::MAX - 5;
        for price in [bound, bound + 1, 1] {
            preview.edit(NonZeroUsize::new(price));
            let quote = preview.quote();
            assert_eq!(quote.is_none(), price > bound);
            let result =
                quote.map_or_else(|| AStar.search(preview.grid(), trip), |q| q.result(None));
            assert_eq!(result.unwrap().cost(), Some(price + 1));
        }
    }
}
