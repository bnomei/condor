//! Private grid_preprocessing study: one mutable toll, fixed four-way trip.
//! Count live Manhattan A* visits, not heap traffic or time. Rebuild for any
//! other edit. A declined quote requires a real search, never a negative answer.

use std::{cmp::Reverse, collections::BinaryHeap, num::NonZeroUsize};

use super::{UNSEEN, jps_cardinal::manhattan_distance};
use crate::{
    BudgetExhausted, Cell, Grid, GridSearchError, Path, Point, SearchRequest, SearchResult, search,
};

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

struct Index {
    sources: [Stream; 2],
    overlap: Wavelet,
    arrival: Option<Offer>, // nominal unit door, as a leaf of the first field
    door_h: usize,
    max_toll: usize,
}

#[derive(Clone, Copy)]
struct Offer {
    f: usize,
    word: usize,
    cell: usize,
}

struct Stream {
    order: Vec<Offer>,
    position: Vec<usize>,
}

// Preorder ranks are shared across both searches. Only the goalward unit
// moves extend a word, so a physical prefix has at most two children.
struct Node {
    cell: usize,
    children: [usize; 2],
}

impl Node {
    fn new(cell: usize) -> Self {
        Self {
            cell,
            children: [UNSEEN; 2],
        }
    }

    fn extend(nodes: &mut Vec<Self>, parent: usize, cell: usize) -> usize {
        let [a, b] = nodes[parent].children;
        for child in [a, b] {
            if child != UNSEEN && nodes[child].cell == cell {
                return child;
            }
        }
        let new = nodes.len();
        debug_assert_eq!(b, UNSEEN);
        nodes[parent].children = if a == UNSEEN || cell < nodes[a].cell {
            [new, a]
        } else {
            [a, new]
        };
        nodes.push(Self::new(cell));
        new
    }

    fn ranks(nodes: &[Self], grid: &Grid, goal: Point) -> Vec<usize> {
        let mut stack: Vec<_> = (0..grid.cell_count()).collect();
        stack.sort_unstable_by_key(|&v| {
            Reverse((manhattan_distance(grid.point_from_index(v), goal), v))
        });
        let mut ranks = vec![0; nodes.len()];
        let mut next = 0;
        while let Some(node) = stack.pop() {
            ranks[node] = next;
            next += 1;
            stack.extend(
                nodes[node]
                    .children
                    .into_iter()
                    .rev()
                    .filter(|&v| v != UNSEEN),
            );
        }
        ranks
    }
}

impl Stream {
    // Rooted at start or door, always aiming at the actual goal. Don't
    // expand the goal or pass another terminal. Never pay to re-enter start.
    fn build(
        grid: &Grid,
        trip: SearchRequest,
        door: usize,
        root: usize,
        nodes: &mut Vec<Node>,
    ) -> (Self, Option<Offer>) {
        let h = manhattan_distance(grid.point_from_index(root), trip.goal);
        let mut heap = BinaryHeap::from([Reverse((h, h, root, UNSEEN))]);
        let mut best = vec![UNSEEN; grid.cell_count()];
        best[root] = h;
        let mut stream = Self {
            order: Vec::new(),
            position: vec![UNSEEN; grid.cell_count()],
        };
        let mut arrival = None;
        while let Some(Reverse((f, h, cell, parent))) = heap.pop() {
            if f != best[cell] {
                continue;
            }
            let word = if parent == UNSEEN {
                cell
            } else {
                Node::extend(nodes, parent, cell)
            };
            let offer = Offer { f, word, cell };
            if cell == door && cell != root {
                arrival = Some(offer);
                continue;
            }
            stream.position[cell] = stream.order.len();
            stream.order.push(offer);
            if h == 0 {
                continue;
            }
            grid.for_each_neighbor4(grid.point_from_index(cell), |p, v| {
                if p == trip.start || v == root {
                    return;
                }
                let distance = manhattan_distance(p, trip.goal);
                let next = f - h + grid.traversal_costs()[v] + distance;
                if next < best[v] {
                    best[v] = next;
                    heap.push(Reverse((
                        next,
                        distance,
                        v,
                        if f == next { word } else { UNSEEN },
                    )));
                }
            });
        }
        (stream, arrival)
    }
}

// At each bit, stable-partition by that bit and keep packed prefix ranks.
// Values are second-stream positions in first-stream order, missing = len(B).
struct Wavelet(Vec<Level>);

struct Level {
    zeros: usize,
    words: Vec<(usize, usize)>, // ones before this word, then the bits
}

impl Level {
    fn ones(&self, end: usize) -> usize {
        let bits = usize::BITS as usize;
        let (before, word) = self.words[end / bits];
        before + (word & ((1 << (end % bits)) - 1)).count_ones() as usize
    }
}

impl Wavelet {
    fn new(a: &Stream, b: &Stream) -> Self {
        let bits = usize::BITS as usize;
        let m = b.order.len();
        let mut values: Vec<_> = a.order.iter().map(|x| b.position[x.cell].min(m)).collect();
        let mut levels = Vec::new();
        for bit in (0..usize::BITS - m.leading_zeros()).rev() {
            let mut words = vec![(0, 0usize); values.len() / bits + 1];
            let mut low = Vec::new();
            let mut high = Vec::new();
            for (i, &value) in values.iter().enumerate() {
                if i % bits == 0 {
                    words[i / bits].0 = high.len();
                }
                if value >> bit & 1 == 0 {
                    low.push(value);
                } else {
                    words[i / bits].1 |= 1 << (i % bits);
                    high.push(value);
                }
            }
            if values.len().is_multiple_of(bits) {
                words.last_mut().unwrap().0 = high.len();
            }
            levels.push(Level {
                zeros: low.len(),
                words,
            });
            low.extend(high);
            values = low;
        }
        Self(levels)
    }

    fn distinct(&self, [a, b]: [usize; 2]) -> usize {
        let (mut left, mut right, mut common) = (0, a, 0);
        for (bit, level) in self.0.iter().rev().enumerate().rev() {
            let (l, r) = (level.ones(left), level.ones(right));
            if b >> bit & 1 == 0 {
                left -= l;
                right -= r;
            } else {
                common += (right - left) - (r - l);
                left = level.zeros + l;
                right = level.zeros + r;
            }
        }
        a + (b - common)
    }
}

impl Index {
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
        let mut open = grid.clone();
        open.set_cell(door, Cell::Open).unwrap();
        open.set_traversal_cost(door, 1).unwrap();
        let mut nodes: Vec<_> = (0..grid.cell_count()).map(Node::new).collect();
        let (a, mut arrival) = Stream::build(&open, trip, d, s, &mut nodes);
        let (b, _) = Stream::build(&open, trip, d, d, &mut nodes);
        let ranks = Node::ranks(&nodes, grid, trip.goal);
        let mut sources = [a, b];
        for entry in sources
            .iter_mut()
            .flat_map(|s| &mut s.order)
            .chain(&mut arrival)
        {
            entry.word = ranks[entry.word];
        }
        let overlap = Wavelet::new(&sources[0], &sources[1]);
        Some(Self {
            sources,
            overlap,
            arrival,
            door_h: manhattan_distance(door, trip.goal),
            max_toll,
        })
    }
}

// (estimate, shared word rank, optional continuation rank). A nominal
// arrival is a leaf: no first-stream word can continue through that door.
type Key = (usize, usize, usize);

pub(super) struct Quote<'a> {
    session: &'a VisitStreams,
    index: &'a Index,
    shift: Option<usize>,
    splice: Option<usize>,
    ends: [usize; 2],
    pub(super) visits: usize,
    pub(super) cost: Option<usize>,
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

    /// None declines arithmetic outside the certificate. A quoted miss is
    /// Some with cost None, and might itself exhaust an expansion budget.
    pub(super) fn quote(&self) -> Option<Quote<'_>> {
        let index = self.index.as_ref()?;
        let mut q = Quote {
            session: self,
            index,
            shift: None,
            splice: None,
            ends: [0, 0],
            visits: 0,
            cost: None,
        };
        if !self.grid.is_reachable(self.trip.start, self.trip.goal) {
            return Some(q);
        }
        q.ends[0] = index.sources[0].order.len();
        if let (Some(arrival), Some(price)) = (index.arrival, self.grid.traversal_cost(self.door)) {
            if price > index.max_toll {
                return None;
            }
            q.ends[1] = index.sources[1].order.len();
            q.shift = Some(arrival.f - index.door_h - 1 + price);
            q.splice = (price == 1).then_some(arrival.word);
        }
        if let Some(key) = q.physical(self.grid.index_of(self.trip.goal).unwrap()) {
            q.cost = Some(key.0);
            q.ends = q.prefixes(key);
        }
        q.visits = index.overlap.distinct(q.ends);
        Some(q)
    }
}

impl Quote<'_> {
    fn key(&self, source: usize, x: Offer) -> Key {
        if source == 0 {
            return (x.f, x.word, 0);
        }
        let f = x.f + self.shift.unwrap();
        if x.f == self.index.door_h
            && let Some(word) = self.splice
        {
            (f, word, x.word)
        } else {
            (f, x.word, 0)
        }
    }

    fn physical(&self, v: usize) -> Option<Key> {
        self.index
            .sources
            .iter()
            .enumerate()
            .filter_map(|(i, s)| {
                let pos = s.position[v];
                (pos < self.ends[i]).then(|| self.key(i, s.order[pos]))
            })
            .min()
    }

    fn prefixes(&self, bound: Key) -> [usize; 2] {
        std::array::from_fn(|i| {
            self.index.sources[i].order[..self.ends[i]]
                .partition_point(|&x| self.key(i, x) <= bound)
        })
    }

    /// One-based live rank. Even equality can mean a late duplicate; find
    /// the *least* successful key. Halve the longer remaining interval.
    pub(super) fn select(&self, rank: usize) -> Option<usize> {
        if rank == 0 || rank > self.visits {
            return None;
        }
        let mut lo = [0, 0];
        let mut hi = self.ends;
        let mut answer = None;
        while lo != hi {
            let i = usize::from(hi[1] - lo[1] > hi[0] - lo[0]);
            let mid = lo[i] + (hi[i] - lo[i]) / 2;
            let pivot = self.index.sources[i].order[mid];
            let key = self.key(i, pivot);
            if self.index.overlap.distinct(self.prefixes(key)) >= rank {
                if answer.is_none_or(|(old, _)| key < old) {
                    answer = Some((key, pivot.cell));
                }
                hi[i] = mid;
            } else {
                lo[i] = mid + 1;
            }
        }
        answer.map(|(_, v)| v)
    }

    pub(super) fn exhausted(&self, cap: usize) -> bool {
        let stop = cap.max(1);
        stop < self.visits || (stop == self.visits && self.cost.is_none())
    }

    /// Optional owned output. A strict step forgets the prefix, so select
    /// the first tight physical parent, not an arbitrary winning source.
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
        let grid = &self.session.grid;
        let trip = self.session.trip;
        let mut steps = vec![trip.goal];
        let mut at = trip.goal;
        let mut g = cost;
        while at != trip.start {
            g -= grid.traversal_cost(at).unwrap();
            let mut parent = None;
            grid.for_each_neighbor4(at, |p, v| {
                if let Some(key) = self.physical(v)
                    && key.0 - manhattan_distance(p, trip.goal) == g
                    && parent.is_none_or(|(old, _)| key < old)
                {
                    parent = Some((key, p));
                }
            });
            at = parent.expect("a live tight predecessor").1;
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
