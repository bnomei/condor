//! `static-weighted-grid/astar-door-atlas`: one trip with independently priced doors.
//!
//! Rebuild after changing the endpoints, any other cell or the door list. Each
//! preview supplies all door tolls in list order. It returns unlimited Manhattan
//! A*'s owned path and price or absence, never search statistics or a budget
//! decision.

use std::{
    cmp::Reverse, collections::BinaryHeap, hint::select_unpredictable, num::NonZeroUsize,
    ops::Range,
};

use super::{UNSEEN, jps_cardinal::manhattan_distance};
use crate::{Cell, Grid, GridSearchError, Path, Point, SearchRequest, search::validate_request};

/// Independent four-way previews for one trip and an ordered list of doors.
///
/// The atlas owns its snapshot. Rebuild it to change the endpoints, the door
/// list or any other cell. Queries take no budget and return no visit counts.
/// Reuse it across many distinct door configurations. If only a few states
/// recur, caching their [`crate::AStar`] results can cost less than preparation.
pub struct DoorAtlas {
    start: Point,
    goal: Point,
    // Padded cells per row.
    stride: usize,
    goal_toll: usize,
    // Terminal zero is the free start. The last terminal is the fixed goal.
    incoming: Vec<Tree>,
}

/// Invalid input to [`DoorAtlas::new`] or [`DoorAtlas::query`].
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum DoorAtlasError {
    /// A trip endpoint is blocked or outside the grid.
    #[error(transparent)]
    Endpoint(GridSearchError),
    /// A door is outside the grid, repeated or at an endpoint.
    #[error("invalid door at {0:?}")]
    InvalidDoor(Point),
    /// The query did not supply exactly one state per door.
    #[error("expected one state per door in the original order")]
    WrongDoorCount,
}

#[derive(Default)]
struct Tree {
    // Entry at the root costs one in preparation. Zero means no such leg.
    nominal: Vec<usize>,
    arcs: Vec<Arc>,
    // One way per step, arc after arc. The last of an arc has the flags below.
    steps: Vec<u8>,
}

// Up, left, right, down. The way back from i is 3 - i.
const STEPS: [(usize, usize); 4] = [(0, usize::MAX), (usize::MAX, 0), (1, 0), (0, 1)];

fn moved(p: Point, way: u8) -> Point {
    let (x, y) = STEPS[usize::from(way & 3)];
    Point::new(p.x.wrapping_add(x), p.y.wrapping_add(y))
}

// One chain from a terminal leaf or a merge to the next merge or the root.
// Arcs run in topological order. The slot after the last arc is the root.
struct Arc {
    source: usize,
    next: usize,
    // Cells, or UNSEEN without a reset before the end.
    last_reset: usize,
    end: usize,
    // Where its steps end and those of the next arc begin.
    until: usize,
}

// The step leads nearer to the trip goal.
const NEARER: u8 = 4;
// It also keeps f constant.
const CARRIES: u8 = 8;

impl Tree {
    fn way(&self, arc: usize) -> &[u8] {
        let begin = arc.checked_sub(1).map_or(0, |i| self.arcs[i].until);
        &self.steps[begin..self.arcs[arc].until]
    }
}

#[derive(Clone, Copy)]
struct Stop {
    // Zero once a trip can no longer enter.
    toll: usize,
    // Its own toll included.
    cost: Option<usize>,
}

#[derive(Clone, Copy)]
struct Arrival {
    // The cell where the current run of constant f began.
    seed: usize,
    source: usize,
    leaf: usize,
}

impl DoorAtlas {
    /// Snapshots a trip. Doors may initially be open or blocked.
    ///
    /// # Errors
    /// Checks that the start, then goal, are in bounds and open, then rejects
    /// the first out-of-bounds, duplicate or endpoint door in list order.
    pub fn new(
        grid: &Grid,
        start: Point,
        goal: Point,
        doors: &[Point],
    ) -> Result<Self, DoorAtlasError> {
        validate_request(grid, SearchRequest::new(start, goal))
            .map_err(DoorAtlasError::Endpoint)?;
        let incoming = survey(grid, start, goal, doors)?;
        Ok(Self {
            start,
            goal,
            stride: grid.width() + 1,
            goal_toll: grid.traversal_cost(goal).unwrap(),
            incoming,
        })
    }

    /// Supplies every door in construction order. `None` closes it; `Some(toll)`
    /// opens or reprices it. Neither the original door state nor earlier calls apply.
    ///
    /// Returns the exact owned steps (including ties) and `usize` price of
    /// unlimited [`crate::AStar`] on that grid. The start is free. `Ok(None)`
    /// means disconnected or every route costs more than `usize::MAX`.
    ///
    /// # Errors
    /// Returns [`DoorAtlasError::WrongDoorCount`] for a short or long list,
    /// even when start and goal coincide.
    pub fn query(&self, doors: &[Option<NonZeroUsize>]) -> Result<Option<Path>, DoorAtlasError> {
        let n = self.incoming.len();
        if doors.len() != n - 2 {
            return Err(DoorAtlasError::WrongDoorCount);
        }
        if self.start == self.goal {
            return Ok(Some(Path::from_steps(vec![self.start]).unwrap()));
        }
        let goal = n - 1;
        let toll = |b: usize| {
            if b == goal {
                Some(self.goal_toll)
            } else {
                doors[b - 1].map(NonZeroUsize::get)
            }
        };
        let mut stops = Vec::with_capacity(n);
        stops.push(Stop {
            toll: 0,
            cost: Some(0),
        });
        stops.extend(doors.iter().map(|door| Stop {
            toll: door.map_or(0, NonZeroUsize::get),
            cost: None,
        }));
        stops.push(Stop {
            toll: self.goal_toll,
            cost: None,
        });
        let mut next = Some((0usize, 0usize));
        loop {
            let Some((price, b)) = next.take() else {
                return Ok(None);
            };
            stops[b].toll = 0;
            if b == goal {
                break;
            }
            // In list order, so the first of equal prices goes next.
            let mut offer = |c: usize, stop: &mut Stop, nominal: usize| {
                if stop.toll == 0 {
                    return;
                }
                if let Some(interior) = nominal.checked_sub(1)
                    && let Some(entry) = price.checked_add(interior)
                    && let Some(cost) = entry.checked_add(stop.toll)
                    && stop.cost.is_none_or(|old| cost < old)
                {
                    stop.cost = Some(cost);
                }
                if let Some(cost) = stop.cost
                    && next.is_none_or(|(least, _)| cost < least)
                {
                    next = Some((cost, c));
                }
            };
            // A leg between two doors costs the same either way. Read b's row.
            let row = self.incoming[b].nominal.iter().skip(1);
            let (between, end) = stops[1..].split_at_mut(goal - 1);
            let between = between.iter_mut().zip(1..);
            if b == 0 {
                between.for_each(|(stop, c)| offer(c, stop, self.incoming[c].nominal[0]));
            } else {
                between
                    .zip(row)
                    .for_each(|((stop, c), &nominal)| offer(c, stop, nominal));
            }
            offer(goal, &mut end[0], self.incoming[goal].nominal[b]);
        }

        // Walk back over tight legs. Most tolls leave one way to arrive. Only a
        // tie needs the runs that decide it.
        let mut arrivals = Vec::new();
        let mut legs = Vec::with_capacity(8);
        let mut length = 1;
        let mut b = goal;
        while b != 0 {
            let tree = &self.incoming[b];
            let mut tight = self.tight(b, &stops, stops[b].cost.unwrap() - toll(b).unwrap());
            let (mut leaf, arc) = tight.next().expect("settled terminal has a tight leg");
            let mut source = arc.source;
            if tight.next().is_some() {
                if arrivals.is_empty() {
                    arrivals = self.arrivals(b, &stops, toll);
                }
                let arrival = arrivals[b].expect("settled");
                (leaf, source) = (arrival.leaf, arrival.source);
            }
            legs.push((b, leaf));
            while let Some(arc) = tree.arcs.get(leaf) {
                length += tree.way(leaf).len();
                leaf = arc.next;
            }
            b = source;
        }
        let mut steps = Vec::with_capacity(length);
        let mut p = self.start;
        steps.push(p);
        for (b, mut i) in legs.into_iter().rev() {
            let tree = &self.incoming[b];
            while let Some(arc) = tree.arcs.get(i) {
                steps.extend(tree.way(i).iter().map(|&way| {
                    p = moved(p, way);
                    p
                }));
                i = arc.next;
            }
        }
        Ok(Some(
            Path::from_steps_with_cost(steps, stops[goal].cost.unwrap()).unwrap(),
        ))
    }

    // The arcs that begin the cheapest legs to b, for a trip that enters it at this price.
    fn tight(&self, b: usize, stops: &[Stop], entry: usize) -> impl Iterator<Item = (usize, &Arc)> {
        let tree = &self.incoming[b];
        tree.arcs.iter().enumerate().filter(move |(_, arc)| {
            arc.source != UNSEEN
                && stops[arc.source]
                    .cost
                    .is_some_and(|c| c.checked_add(tree.nominal[arc.source] - 1) == Some(entry))
        })
    }

    // How A* arrives at b and every terminal on a cheapest way there, in order of price.
    #[inline(never)]
    fn arrivals(
        &self,
        b: usize,
        stops: &[Stop],
        toll: impl Fn(usize) -> Option<usize>,
    ) -> Vec<Option<Arrival>> {
        // Which run of constant f A* exhausts first.
        let site = |cell: usize| {
            let p = Point::new(cell % self.stride, cell / self.stride);
            (manhattan_distance(p, self.goal), cell)
        };
        let entry = |b: usize| stops[b].cost.unwrap() - toll(b).unwrap();
        let cheapest = |a: usize, tree: &Tree, entry: usize| {
            let interior = tree.nominal[a].wrapping_sub(1);
            stops[a].cost.unwrap().checked_add(interior) == Some(entry)
        };
        // Tight sources cost strictly less.
        let mut order: Vec<_> = (0..stops.len())
            .filter(|&a| a == b || stops[a].cost.is_some_and(|cost| Some(cost) < stops[b].cost))
            .collect();
        order.sort_unstable_by_key(|&a| stops[a].cost);
        let mut wanted = vec![false; stops.len()];
        wanted[b] = true;
        for (i, &b) in order.iter().enumerate().skip(1).rev() {
            if wanted[b] {
                let (tree, entry) = (&self.incoming[b], entry(b));
                for &a in &order[..i] {
                    wanted[a] |= cheapest(a, tree, entry);
                }
            }
        }
        let mut settled = vec![None::<Arrival>; self.incoming.len()];
        settled[0] = Some(Arrival {
            seed: self.start.y * self.stride + self.start.x,
            source: 0,
            leaf: 0,
        });
        let mut winners = Vec::<Option<(u8, usize, Arrival)>>::new();
        for &b in order[1..].iter().filter(|&&b| wanted[b]) {
            let (tree, entry) = (&self.incoming[b], entry(b));
            winners.clear();
            winners.resize(tree.arcs.len() + 1, None);
            for (leaf, arc) in tree.arcs.iter().enumerate() {
                let source = arc.source;
                let mut offer = if source == UNSEEN {
                    let Some((.., prior)) = winners[leaf] else {
                        continue;
                    };
                    prior
                } else {
                    let Some(Arrival { seed, .. }) = settled[source] else {
                        continue;
                    };
                    if !cheapest(source, tree, entry) {
                        continue;
                    }
                    Arrival { seed, source, leaf }
                };
                let seed = if arc.last_reset == UNSEEN {
                    offer.seed
                } else {
                    arc.last_reset
                };
                // Prices at the two physical predecessors are equal. The nearer
                // one goes first. On equal h, A* exhausts earlier constant-f runs
                // first. From a common seed, monotone branches at equal depth
                // cannot reverse index order without meeting again.
                let way = tree.steps[arc.until - 1];
                let best = &mut winners[arc.next];
                if best.is_none_or(|(rival, old, _)| {
                    if (way ^ rival) & NEARER != 0 {
                        way & NEARER == 0
                    } else if seed != old {
                        site(seed) < site(old)
                    } else {
                        way & 3 > rival & 3
                    }
                }) {
                    // Even a costly merge must pick its parent BEFORE reset.
                    let carries = way & CARRIES != 0;
                    offer.seed = if carries && (arc.next < tree.arcs.len() || toll(b) == Some(1)) {
                        seed
                    } else {
                        arc.end
                    };
                    *best = Some((way, seed, offer));
                }
            }
            settled[b] = winners[tree.arcs.len()].map(|(.., arrival)| arrival);
        }
        settled
    }
}

// Prices are packed when no path can outgrow 32 bits, tolls when none outgrows 16.
trait Word: Copy + Ord {
    const ZERO: Self;
    const TOP: Self;
    fn pack(value: usize) -> Self;
    fn get(self) -> usize;
}

impl Word for u16 {
    const ZERO: Self = 0;
    const TOP: Self = u16::MAX;
    fn pack(value: usize) -> Self {
        value as u16
    }
    fn get(self) -> usize {
        self.into()
    }
}

impl Word for u32 {
    const ZERO: Self = 0;
    const TOP: Self = u32::MAX;
    fn pack(value: usize) -> Self {
        value as u32
    }
    fn get(self) -> usize {
        self as usize
    }
}

impl Word for usize {
    const ZERO: Self = 0;
    const TOP: Self = usize::MAX;
    fn pack(value: usize) -> Self {
        value
    }
    fn get(self) -> usize {
        self
    }
}

// A settled cell's mark holds its way to the root in the low two bits and its way
// back for travel from the root in the next but two.
const TAKEN: u8 = 4;
const LINKED: u8 = 8;
// The cell belongs to the root's tree. Another branch joins there.
const GROWN: u8 = 64;
const MERGE: u8 = 128;

// A cell on a cheapest way between the root and a target. All links lead
// toward the root and are indices into `Survey::nodes`.
struct Node<W> {
    cell: W,
    price: W,
    // To the trip goal.
    hops: W,
    // For travel from the root, the first cell of the run of constant f.
    origin: W,
    // For travel to the root, the next cell where f rises. Then the number of such
    // links down to the root and a link that skips many.
    anchor: W,
    depth: W,
    jump: W,
}

// The physical steps from a flood's root to a terminal still to flood, as ways.
struct Leg {
    from: usize,
    to: usize,
    ways: Range<usize>,
}

// Where a flood still has to go, and the least a trip pays outside that leg.
struct Target {
    terminal: usize,
    cell: usize,
    rest: usize,
}

// Scratch tables shared by all floods. A blocked gap ends each row, so probes
// need no column checks. Padded indices still order cells by row.
struct Survey<'a, W: Word, T: Word> {
    terminals: &'a [Point],
    cells: Vec<usize>,
    // Rooms beside each terminal, numbered from one. Terminals separate rooms.
    rooms: Vec<[usize; 4]>,
    // At least this much from the start and to the goal, by terminal.
    ends: Vec<[usize; 2]>,
    // Nominal price of the trip without doors. It is always open.
    bound: Option<usize>,
    goal: Point,
    stride: usize,
    offsets: [usize; 4],
    // Zero for walls and terminals.
    tolls: Vec<T>,
    // Cheapest way from the root through this cell, its own toll included. A
    // terminal's toll is left out. Zero until the first offer, TOP for walls.
    // Also lends its slots to room names, queue links, nodes and arc numbers.
    prices: Vec<W>,
    marks: Vec<u8>,
    legs: Vec<Leg>,
    ways: Vec<u8>,
    // Whether trips go to the current root, and whether they leave it.
    inward: bool,
    outward: bool,
    nodes: Vec<Node<W>>,
    // Cells of tied ways by falling price, until they are nodes.
    region: Vec<W>,
    path: Vec<W>,
    // The leaves and merges of the tree in the making, by their place along its
    // branches. Then their cells, and the terminals that leaves stand for.
    joints: Vec<(usize, usize, usize)>,
    // Cells more than 63 ahead of a flood, by price. Its links count from one.
    later: BinaryHeap<Reverse<(W, W)>>,
}

fn survey(
    grid: &Grid,
    start: Point,
    goal: Point,
    doors: &[Point],
) -> Result<Vec<Tree>, DoorAtlasError> {
    let stride = grid.width() + 1;
    let pad = |p: Point| p.y * stride + p.x;
    let mut marks = vec![0u8; stride * grid.height()];
    marks[pad(start)] = 1;
    let mut terminals = Vec::with_capacity(doors.len() + 2);
    terminals.push(start);
    for &door in doors {
        if !grid.contains(door) || door == goal || marks[pad(door)] != 0 {
            return Err(DoorAtlasError::InvalidDoor(door));
        }
        marks[pad(door)] = 1;
        terminals.push(door);
    }
    if start == goal {
        let mut incoming = Vec::new();
        incoming.resize_with(doors.len() + 2, Tree::default);
        return Ok(incoming);
    }
    marks[pad(goal)] = 1;
    terminals.push(goal);
    // A cheapest path enters each cell at most once.
    let fits = |top: usize| {
        (marks.len() + 1)
            .checked_mul(top)
            .is_some_and(|bound| bound < u32::MAX as usize)
    };
    let mut top = grid.max_assigned_cost();
    if top > u16::MAX.into() || !fits(top) {
        // Terminals never charge a toll inside a leg.
        // Their joint bits bound all other tolls within a factor of two.
        top = 1;
        for ((marks, cells), tolls) in marks
            .chunks_exact(stride)
            .zip(grid.cells().chunks_exact(grid.width()))
            .zip(grid.traversal_costs().chunks_exact(grid.width()))
        {
            for ((&mark, &cell), &toll) in marks.iter().zip(cells).zip(tolls) {
                top |= select_unpredictable(mark == 0 && cell == Cell::Open, toll, 0);
            }
        }
    }
    let narrow = fits(top);
    Ok(if narrow && top <= u16::MAX.into() {
        Survey::<u32, u16>::trees(grid, &terminals, marks)
    } else if narrow {
        Survey::<u32, u32>::trees(grid, &terminals, marks)
    } else {
        Survey::<usize, usize>::trees(grid, &terminals, marks)
    })
}

// How far each terminal is from all of these together.
fn reaches(terminals: &[Point], open: &[usize]) -> Vec<u128> {
    // At most usize::MAX distances of at most usize::MAX each fit in u128.
    // Saturating at the word limit would invent ties between distant doors.
    let reach = |&a: &Point| -> u128 {
        open.iter()
            .map(|&b| manhattan_distance(a, terminals[b]) as u128)
            .sum()
    };
    terminals.iter().map(reach).collect()
}

fn farthest_door(reaches: &[u128], open: &[usize]) -> usize {
    (0..open.len())
        .max_by_key(|&i| (reaches[open[i]], Reverse(i)))
        .unwrap()
}

impl<'a, W: Word, T: Word> Survey<'a, W, T> {
    #[inline(never)]
    fn trees(grid: &Grid, terminals: &'a [Point], mut marks: Vec<u8>) -> Vec<Tree> {
        let stride = grid.width() + 1;
        let size = marks.len();
        let mut tolls = vec![T::ZERO; size];
        for (((out, marks), cells), costs) in tolls
            .chunks_exact_mut(stride)
            .zip(marks.chunks_exact(stride))
            .zip(grid.cells().chunks_exact(grid.width()))
            .zip(grid.traversal_costs().chunks_exact(grid.width()))
        {
            for (((out, &mark), &cell), &cost) in out.iter_mut().zip(marks).zip(cells).zip(costs) {
                let inside = mark == 0 && cell == Cell::Open;
                *out = T::pack(if inside { cost } else { 0 });
            }
        }
        marks.fill(0);
        let count = terminals.len();
        let last = count - 1;
        let hops = |a: usize, b: usize| manhattan_distance(terminals[a], terminals[b]);
        let mut survey = Self {
            terminals,
            cells: terminals.iter().map(|p| p.y * stride + p.x).collect(),
            rooms: Vec::new(),
            ends: (0..count).map(|b| [hops(0, b), hops(b, last)]).collect(),
            bound: None,
            goal: terminals[last],
            stride,
            offsets: [stride.wrapping_neg(), usize::MAX, 1, stride],
            tolls,
            prices: vec![W::ZERO; size],
            marks,
            legs: Vec::new(),
            ways: Vec::new(),
            inward: false,
            outward: false,
            nodes: Vec::new(),
            later: BinaryHeap::new(),
            region: Vec::new(),
            path: Vec::new(),
            joints: Vec::new(),
        };
        survey.find_rooms();
        let mut trees: Vec<_> = (0..count)
            .map(|b| Tree {
                nominal: vec![0; if b == 0 { 0 } else { count - 1 }],
                ..Tree::default()
            })
            .collect();
        // One flood settles both directions between its root and every target.
        // The goal's also prices the trip without doors, which bounds every other
        // useful leg. After the start, the terminal farthest from the rest goes
        // first and leaves short floods.
        let mut open: Vec<_> = (0..count).collect();
        let mut reaches = reaches(terminals, &open[1..last]);
        while open.len() > 1 {
            let i = if open.len() == count {
                last
            } else if open[0] == 0 {
                0
            } else {
                farthest_door(&reaches, &open)
            };
            let a = open.remove(i);
            // Only doors count.
            if a != 0 && a != last {
                for &b in &open {
                    reaches[b] -= hops(a, b) as u128;
                }
            }
            survey.explore(a, &open, &mut trees);
            // Every useful trip through another door leaves the start and reaches
            // the goal by legs that these two floods priced.
            if survey.bound.is_some() && (a == 0 || a == last) {
                let side = usize::from(a == last);
                for (b, ends) in survey.ends.iter_mut().enumerate().take(last).skip(1) {
                    ends[side] = (1..last)
                        .map(|door| (door, trees[door.max(a)].nominal[door.min(a)]))
                        .filter(|&(_, nominal)| nominal != 0)
                        .map(|(door, nominal)| nominal.saturating_add(hops(door, b)))
                        .min()
                        .unwrap_or(usize::MAX);
                }
            }
        }
        survey.harvest(&mut trees[open[0]], open[0], &[]);
        trees
    }

    fn explore(&mut self, a: usize, targets: &[usize], trees: &mut [Tree]) {
        let last = self.terminals.len() - 1;
        let root = self.cells[a];
        let sides = self.offsets.map(|offset| root.wrapping_add(offset));
        let mut used = [false; 4];
        let mut wanted = Vec::with_capacity(targets.len());
        for &b in targets {
            // Every cell costs at least one, so hops bound a price from below.
            let [out, back] =
                [(a, b), (b, a)].map(|(a, b)| self.ends[a][0].saturating_add(self.ends[b][1]));
            let rest = out.min(back);
            let hops = manhattan_distance(self.terminals[a], self.terminals[b]);
            if self
                .bound
                .is_some_and(|bound| bound < rest.saturating_add(hops))
            {
                continue;
            }
            let mut met = false;
            for (way, used) in used.iter_mut().enumerate() {
                let room = self.rooms[a][way];
                if sides[way] == self.cells[b] || room != 0 && self.rooms[b].contains(&room) {
                    *used = true;
                    met = true;
                }
            }
            if met {
                wanted.push(Target {
                    terminal: b,
                    cell: self.cells[b],
                    rest,
                });
            }
        }
        if wanted.is_empty() {
            self.harvest(&mut trees[a], a, &[]);
            return;
        }
        for (price, &toll) in self.prices.iter_mut().zip(&self.tolls) {
            *price = if toll == T::ZERO { W::TOP } else { W::ZERO };
        }
        for target in &wanted {
            self.prices[target.cell] = W::ZERO;
        }
        for (side, used) in sides.into_iter().zip(used) {
            if !used && let Some(price) = self.prices.get_mut(side) {
                *price = W::TOP;
            }
        }
        // Nominal toll of the root while it can end a leg.
        self.prices[root] = W::pack(1);
        let pivot = wanted
            .iter()
            .any(|target| a == last && target.terminal == 0)
            .then_some(self.cells[0]);
        self.flood(root, pivot, &wanted);
        self.tolls[root] = T::pack(1);
        // Nothing travels to the start or from the goal.
        (self.inward, self.outward) = (a > 0, a < last);
        self.nodes.push(Node {
            cell: W::pack(root),
            price: self.prices[root],
            hops: W::pack(manhattan_distance(self.terminals[a], self.goal)),
            origin: W::ZERO,
            anchor: W::ZERO,
            depth: W::ZERO,
            jump: W::ZERO,
        });
        self.prices[root] = W::ZERO;
        self.marks[root] = TAKEN | LINKED;
        wanted.retain(|&Target { cell, rest, .. }| {
            let nominal = self.prices[cell].get();
            let dear = self
                .bound
                .is_some_and(|bound| bound < rest.saturating_add(nominal));
            nominal != 0 && !dear
        });
        for &Target {
            terminal: b, cell, ..
        } in &wanted
        {
            let nominal = self.prices[cell].get();
            if self.inward {
                trees[a].nominal[b] = nominal;
            }
            self.settle(cell);
            if self.outward {
                trees[b].nominal[a] = nominal;
                let begin = self.ways.len();
                let mut v = cell;
                while v != root {
                    let way = self.marks[v] >> 4;
                    self.ways.push(3 - way);
                    v = self.step(v, way);
                }
                self.ways[begin..].reverse();
                self.legs.push(Leg {
                    from: a,
                    to: b,
                    ways: begin..self.ways.len(),
                });
            }
        }
        self.tolls[root] = T::ZERO;
        self.nodes.clear();
        self.harvest(&mut trees[a], a, if self.inward { &wanted } else { &[] });
    }

    #[inline(never)]
    fn find_rooms(&mut self) {
        // Provisional names in the price table. A name's parent is never larger.
        let mut parents = vec![0usize];
        fn find(parents: &mut [usize], mut a: usize) -> usize {
            while parents[a] != a {
                parents[a] = parents[parents[a]];
                a = parents[a];
            }
            a
        }
        for y in 0..self.tolls.len() / self.stride {
            let begin = y * self.stride;
            let (above, row) = self.prices.split_at_mut(begin);
            let above = above.get(begin.wrapping_sub(self.stride)..).unwrap_or(&[]);
            let tolls = &self.tolls[begin..][..self.stride];
            let (mut left, mut joined) = (0, 0);
            for (x, (name, &toll)) in row.iter_mut().zip(tolls).enumerate() {
                if toll == T::ZERO {
                    left = 0;
                } else {
                    let up = above.get(x).map_or(0, |name| name.get());
                    if left == 0 {
                        (left, joined) = (up, 0);
                        if up == 0 {
                            left = parents.len();
                            parents.push(left);
                        }
                    } else if up != 0 && up != left && up != joined {
                        let (a, b) = (find(&mut parents, left), find(&mut parents, up));
                        left = a.min(b);
                        parents[a.max(b)] = left;
                        joined = up;
                    }
                }
                *name = W::pack(left);
            }
        }
        self.rooms = (self.cells.iter())
            .map(|&v| {
                self.offsets.map(|offset| {
                    let name = self
                        .prices
                        .get(v.wrapping_add(offset))
                        .map_or(0, |a| a.get());
                    find(&mut parents, name)
                })
            })
            .collect();
    }

    // Queue the price INCLUDING the cell about to offer it. Thus every
    // neighbor's first offer is cheapest, and the last target's ends the flood.
    // No cell of a cheapest leg is still missing then.
    #[inline(never)]
    fn flood(&mut self, root: usize, pivot: Option<usize>, targets: &[Target]) {
        let size = self.prices.len();
        let (prices, tolls) = (&mut self.prices[..size], &self.tolls[..size]);
        // The price past which no target still to find can help. Zero after the last.
        let reach = |bound: Option<usize>, prices: &[W]| {
            let missing = targets
                .iter()
                .filter(|target| prices[target.cell] == W::ZERO);
            missing
                .map(|target| bound.map_or(usize::MAX, |b| b.saturating_sub(target.rest)))
                .max()
                .unwrap_or(0)
        };
        let mut limit = reach(self.bound, prices);
        // One stack per price up to 63 ahead, by the low bits of the price. A
        // set bit in `due` marks one in use. A waiting cell's slot names the one
        // below, counted from one, or itself at the end.
        let mut soon = [W::ZERO; 64];
        let mut due = 0u64;
        let later = &mut self.later;
        later.clear();
        let mut price = 1usize;
        let mut link = W::pack(root + 1);
        prices[root] = link;
        let [up, .., down] = self.offsets;
        loop {
            let mut found = false;
            loop {
                let v = link.get() - 1;
                let below = std::mem::replace(&mut prices[v], W::pack(price));
                // About one probe in four finds a new cell, in no pattern a
                // branch could learn. Gather them first.
                let around = [v.wrapping_add(up), v.wrapping_sub(1), v + 1, v + down];
                let new = |u: usize| u32::from(u < size && prices[u] == W::ZERO);
                let mut fresh = new(around[0])
                    | new(around[1]) << 1
                    | new(around[2]) << 2
                    | new(around[3]) << 3;
                while fresh != 0 {
                    let u = around[fresh.trailing_zeros() as usize & 3];
                    fresh &= fresh - 1;
                    let toll = tolls[u].get();
                    let Some(total) = price.checked_add(toll) else {
                        continue;
                    };
                    if toll.wrapping_sub(1) < 63 {
                        let bucket = total % 64;
                        let used = due >> bucket & 1 != 0;
                        let own = W::pack(u + 1);
                        prices[u] = select_unpredictable(used, soon[bucket], own);
                        soon[bucket] = own;
                        due |= 1 << bucket;
                    } else {
                        prices[u] = W::pack(total);
                        if toll == 0 {
                            found = true;
                        } else {
                            later.push(Reverse((W::pack(total), W::pack(u + 1))));
                        }
                    }
                }
                if below == link {
                    break;
                }
                link = below;
            }
            if found {
                if self.bound.is_none() && pivot.is_some_and(|cell| prices[cell] != W::ZERO) {
                    self.bound = Some(price);
                }
                limit = reach(self.bound, prices);
            }
            let ahead = due.rotate_right((price % 64) as u32).trailing_zeros() as usize;
            let far = later.peek().map(|Reverse((total, _))| W::get(*total));
            let near = (due != 0).then(|| price + ahead);
            let Some(next) = near
                .into_iter()
                .chain(far)
                .min()
                .filter(|&next| next <= limit)
            else {
                break;
            };
            price = next;
            let bucket = price % 64;
            if far == Some(price) {
                let Reverse((_, own)) = later.pop().unwrap();
                let used = due >> bucket & 1 != 0;
                prices[own.get() - 1] = if used { soon[bucket] } else { own };
                soon[bucket] = own;
            }
            due &= !(1 << bucket);
            link = soon[bucket];
        }
        // Cells still waiting get their price back.
        while due != 0 {
            let ahead = due.rotate_right((price % 64) as u32).trailing_zeros() as usize;
            let bucket = (price + ahead) % 64;
            due &= !(1 << bucket);
            let mut link = soon[bucket];
            loop {
                let slot = &mut prices[link.get() - 1];
                let below = std::mem::replace(slot, W::pack(price + ahead));
                if below == link {
                    break;
                }
                link = below;
            }
        }
    }

    #[inline(always)]
    fn step(&self, v: usize, way: u8) -> usize {
        v.wrapping_add(self.offsets[usize::from(way & 3)])
    }

    // The ways a cheapest leg can go on from v to the root, one bit each.
    #[inline(always)]
    fn ways_on(&self, v: usize) -> u8 {
        let size = self.prices.len();
        let (prices, tolls, marks) = (&self.prices, &self.tolls[..size], &self.marks[..size]);
        let cost = W::pack(prices[v].get() - tolls[v].get());
        let mut ways = 0;
        for way in 0..4 {
            let u = self.step(v, way);
            if u < size {
                let linked = marks[u] & LINKED != 0;
                let node = select_unpredictable(linked, prices[u], W::ZERO);
                let price = self.nodes[node.get()].price;
                let price = select_unpredictable(linked, price, prices[u]);
                ways |= u8::from(price == cost && tolls[u] != T::ZERO) << way;
            }
        }
        ways
    }

    fn point(&self, u: usize) -> Point {
        Point::new(u % self.stride, u / self.stride)
    }

    // Settles A*'s ties at every cell on a cheapest way from a target to the root,
    // for travel either way. The rest of a trip through a cell does not depend on
    // where it began, so later targets share the cells of earlier ones.
    #[inline(never)]
    fn settle(&mut self, mut v: usize) {
        let mut ways = self.ways_on(v);
        'on: loop {
            while ways & (ways - 1) == 0 {
                let way = ways.trailing_zeros() as u8;
                // Branch on a straight run. Then no load decides the next.
                loop {
                    self.marks[v] = TAKEN | way | way << 4;
                    v = self.step(v, way);
                    // Falling prices rule out a cycle, so an unmarked cell is new.
                    if self.marks[v] != 0 {
                        break 'on;
                    }
                    let next = self.ways_on(v);
                    if next != 1 << way {
                        ways = next;
                        break;
                    }
                }
            }
            // Falling prices take every parent before its children. Taken cells stay
            // in front of the ones still waiting. One that waits alone ends the tie.
            let mut taken = self.region.len();
            self.region.push(W::pack(v));
            loop {
                self.marks[v] = TAKEN | ways << 4;
                taken += 1;
                for way in 0..4 {
                    let w = self.step(v, way);
                    if ways >> way & 1 != 0 && self.marks[w] == 0 {
                        self.marks[w] = TAKEN;
                        let price = self.prices[w];
                        let mut i = self.region.len();
                        self.region.push(W::pack(w));
                        while i > taken && self.prices[self.region[i - 1].get()] < price {
                            self.region.swap(i - 1, i);
                            i -= 1;
                        }
                    }
                }
                let Some(next) = self.region.get(taken) else {
                    break 'on;
                };
                v = next.get();
                ways = self.ways_on(v);
                if taken + 1 == self.region.len() {
                    self.region.pop();
                    break;
                }
            }
        }
        self.make_room(self.region.len());
        while let Some(v) = self.region.pop() {
            let v = v.get();
            self.untie(v, self.marks[v] >> 4);
        }
    }

    // Picks the ways that A* takes through v once all its ways on are settled.
    fn untie(&mut self, v: usize, mut ways: u8) {
        let homeward = self.homeward(self.point(v));
        let mut to = ways.trailing_zeros() as u8;
        let mut from = to;
        let mut next = self.node(self.step(v, to));
        let mut last = next;
        loop {
            ways &= ways - 1;
            if ways == 0 {
                break;
            }
            let way = ways.trailing_zeros() as u8;
            let rival = self.node(self.step(v, way));
            if self.inward && self.sooner(rival, next) {
                (to, next) = (way, rival);
            }
            // From the root the nearer neighbor has the lower f. Next the earlier
            // run of constant f goes first. Within a run monotone branches keep
            // their index order.
            let run = |way: u8, node: usize| {
                let origin = &self.nodes[self.nodes[node].origin.get()];
                (!homeward >> way & 1, origin.hops, origin.cell)
            };
            if self.outward && run(way, rival) < run(from, last) {
                (from, last) = (way, rival);
            }
        }
        self.marks[v] = TAKEN | to | from << 4;
        self.link(v, homeward, next, last);
    }

    // The node of a settled cell. Cells with one way on get theirs on demand.
    #[inline(always)]
    fn node(&mut self, v: usize) -> usize {
        if self.marks[v] & LINKED == 0 {
            self.link_run(v);
        }
        self.prices[v].get()
    }

    #[inline(never)]
    fn link_run(&mut self, mut v: usize) {
        while self.marks[v] & LINKED == 0 {
            self.path.push(W::pack(v));
            v = self.step(v, self.marks[v] & 3);
        }
        self.make_room(self.path.len());
        let mut p = self.point(v);
        while let Some(v) = self.path.pop() {
            let v = v.get();
            p = moved(p, 3 - (self.marks[v] & 3));
            let next = self.prices[self.step(v, self.marks[v] & 3)].get();
            self.link(v, self.homeward(p), next, next);
        }
    }

    // Grow the largest scratch table by little more than it needs.
    fn make_room(&mut self, more: usize) {
        if self.nodes.capacity() - self.nodes.len() < more {
            self.nodes.reserve_exact(more.max(self.nodes.len() / 4));
        }
    }

    #[inline(always)]
    fn link(&mut self, v: usize, homeward: u8, next: usize, last: usize) {
        let (to, from) = (self.marks[v] & 3, self.marks[v] >> 4);
        let nearer = |way: u8| homeward >> way & 1 != 0;
        let (nodes, one) = (&self.nodes, T::pack(1));
        let hops = nodes[next].hops.get();
        let mut node = Node {
            cell: W::pack(v),
            price: self.prices[v],
            hops: W::pack(if nearer(to) { hops + 1 } else { hops - 1 }),
            origin: W::pack(nodes.len()),
            anchor: W::ZERO,
            depth: W::ZERO,
            jump: W::ZERO,
        };
        if self.outward && self.tolls[v] == one && !nearer(from) {
            node.origin = nodes[last].origin;
        }
        if self.inward {
            let below = &nodes[next];
            // The root alone is its own anchor.
            if next != 0 && nearer(to) && self.tolls[self.step(v, to)] == one {
                (node.anchor, node.depth, node.jump) = (below.anchor, below.depth, below.jump);
            } else {
                // A jump's length depends only on its depth.
                let far = &nodes[below.jump.get()];
                let depth = below.depth.get();
                let even = depth + nodes[far.jump.get()].depth.get() == 2 * far.depth.get();
                node.anchor = W::pack(next);
                node.depth = W::pack(depth + 1);
                node.jump = select_unpredictable(even, far.jump, node.anchor);
            }
        }
        self.prices[v] = W::pack(self.nodes.len());
        self.marks[v] |= LINKED;
        self.nodes.push(node);
    }

    // The ways that lead from p nearer to the trip goal, one bit each.
    fn homeward(&self, p: Point) -> u8 {
        let goal = self.goal;
        u8::from(p.y > goal.y)
            | u8::from(p.x > goal.x) << 1
            | u8::from(p.x < goal.x) << 2
            | u8::from(p.y < goal.y) << 3
    }

    // Whether A* reaches the root through one node rather than another at the same
    // price. It orders cells by f, then hops, then index. Between two common cells
    // the branch with the worst cell loses. As f never falls, each branch is worst
    // at the start of its last run before they meet.
    #[inline(always)]
    fn sooner(&self, mut a: usize, mut b: usize) -> bool {
        let nodes = &self.nodes;
        if nodes[a].anchor != nodes[b].anchor {
            let lift = |mut a: usize, depth: W| {
                while nodes[a].depth > depth {
                    let far = nodes[a].jump;
                    a = if nodes[far.get()].depth >= depth {
                        far
                    } else {
                        nodes[a].anchor
                    }
                    .get();
                }
                a
            };
            (a, b) = (lift(a, nodes[b].depth), lift(b, nodes[a].depth));
            while nodes[a].anchor != nodes[b].anchor {
                let far = [a, b].map(|a| nodes[a].jump);
                let [x, y] = if far[0] != far[1] {
                    far
                } else {
                    [a, b].map(|a| nodes[a].anchor)
                };
                (a, b) = (x.get(), y.get());
            }
        }
        // Price less hops, then hops, then index. Both runs began at one price, so
        // only the differences are sure to be small.
        let (a, b) = (&nodes[a], &nodes[b]);
        let cost = |node: &Node<W>| node.price.get() - self.tolls[node.cell.get()].get();
        let climb = cost(a).wrapping_sub(cost(b));
        let away = a.hops.get().wrapping_sub(b.hops.get());
        if climb == away {
            (a.hops, a.cell) < (b.hops, b.cell)
        } else {
            climb.wrapping_sub(away) as isize > 0
        }
    }

    // Joins all legs to b, once every other terminal's flood or b's own has settled them.
    #[inline(never)]
    fn harvest(&mut self, tree: &mut Tree, b: usize, settled: &[Target]) {
        let root = self.cells[b];
        // Each leaf marks only its new branch. Retain every confluence once. A
        // branch only ever joins an earlier one, so later branches go first.
        let mut nodes = std::mem::take(&mut self.joints);
        nodes.clear();
        let mut length = 0;
        let own = settled.iter().map(|target| (target.terminal, None));
        let legs = self.legs.iter().filter(|leg| leg.to == b);
        let legs = legs.map(|leg| (leg.from, Some(self.ways[leg.ways.clone()].iter())));
        for (source, mut ways) in own.chain(legs) {
            let mut v = self.cells[source];
            nodes.push((length, v, source));
            while v != root {
                let mark = self.marks[v];
                if mark & GROWN != 0 {
                    if mark & MERGE == 0 {
                        self.marks[v] |= MERGE;
                        nodes.push((self.prices[v].get(), v, UNSEEN));
                    }
                    break;
                }
                let way = ways.as_mut().map_or(mark & 3, |ways| *ways.next().unwrap());
                self.marks[v] = GROWN | way;
                self.prices[v] = W::pack(length);
                length += 1;
                v = v.wrapping_add(self.offsets[usize::from(way & 3)]);
            }
        }
        self.legs.retain(|leg| leg.to != b);
        // Move the other legs up once they fill less than half of a table that
        // outgrew those of the cells.
        let live = |legs: &[Leg]| legs.iter().map(|leg| leg.ways.len()).sum::<usize>();
        if self.ways.len() > self.marks.len() && live(&self.legs) < self.ways.len() / 2 {
            let mut end = 0;
            for leg in &mut self.legs {
                let begin = end;
                end += leg.ways.len();
                self.ways.copy_within(leg.ways.clone(), begin);
                leg.ways = begin..end;
            }
            self.ways.truncate(end);
            self.ways.shrink_to(2 * end);
            self.legs.shrink_to(2 * self.legs.len());
        }
        nodes.sort_unstable_by_key(|&(at, _, _)| at);
        self.prices[root] = W::pack(nodes.len());
        let branches = || nodes.chunk_by(|_, next| next.2 == UNSEEN).rev().flatten();
        for (i, &(_, v, _)) in branches().enumerate() {
            self.prices[v] = W::pack(i);
        }
        tree.steps.reserve_exact(length);
        tree.arcs.reserve_exact(nodes.len());
        for &(_, mut v, source) in branches() {
            let mut last_reset = UNSEEN;
            let mut p = self.point(v);
            let mut hops = manhattan_distance(p, self.goal);
            loop {
                let way = self.marks[v] & 3;
                let u = self.step(v, way);
                p = moved(p, way);
                let before = std::mem::replace(&mut hops, manhattan_distance(p, self.goal));
                let nearer = before > hops;
                let carries = nearer && (u == root || self.tolls[u] == T::pack(1));
                if u == root || self.marks[u] & MERGE != 0 {
                    let flags = if nearer { NEARER } else { 0 } | if carries { CARRIES } else { 0 };
                    tree.steps.push(way | flags);
                    tree.arcs.push(Arc {
                        source,
                        next: self.prices[u].get(),
                        last_reset,
                        end: u,
                        until: tree.steps.len(),
                    });
                    break;
                }
                tree.steps.push(way);
                last_reset = select_unpredictable(carries, last_reset, u);
                v = u;
            }
        }
        self.marks.fill(0);
        self.joints = nodes;
    }
}

#[cfg(test)]
mod tests;
