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
    trees: Vec<Tree>,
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
    // Nominal prices out to each door and the goal. Zero means no leg.
    outgoing: Box<[usize]>,
    // Branches into this terminal.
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
    // Allocate one row only when it has a leg. Even on a small grid the square
    // of the terminal count can exceed a single allocation's limit on 32 bits.
    fn record(&mut self, target: usize, nominal: usize, last: usize) {
        if self.outgoing.is_empty() {
            self.outgoing = vec![0; last].into_boxed_slice();
        }
        self.outgoing[target - 1] = nominal;
    }

    // Remove the nominal unit toll. A missing leg becomes usize::MAX.
    fn interior(&self, target: usize) -> usize {
        self.outgoing
            .get(target - 1)
            .copied()
            .unwrap_or(0)
            .wrapping_sub(1)
    }

    // The steps from an arc on to the end of its branch, and the arc they join.
    fn branch(&self, arc: usize) -> Option<(&[u8], usize)> {
        let begin = arc.checked_sub(1).map_or(0, |i| self.arcs[i].until);
        // A branch is a leaf and the merges after it. No arc leads to a leaf.
        let rest = self.arcs.get(arc..)?;
        let last = (rest.iter().zip(arc + 1..))
            .find(|&(arc, i)| arc.next != i)
            .map_or(rest.last(), |(arc, _)| Some(arc))?;
        Some((&self.steps[begin..last.until], last.next))
    }
}

// The start, an open door or the goal.
struct Stop {
    terminal: usize,
    toll: usize,
    // Its own toll included. One less until the trip is settled up to here, so that
    // usize::MAX is always out of reach.
    price: usize,
    // The settled stop before it, and whether another is as good.
    source: usize,
    tied: bool,
}

#[derive(Clone, Copy)]
struct Arrival {
    // The cell where the current run of constant f began.
    seed: usize,
    // The settled stop before this one.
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
        let trees = survey(grid, start, goal, doors)?;
        Ok(Self {
            start,
            goal,
            stride: grid.width() + 1,
            goal_toll: grid.traversal_cost(goal).unwrap(),
            trees,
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
        let n = self.trees.len();
        if doors.len() != n - 2 {
            return Err(DoorAtlasError::WrongDoorCount);
        }
        if self.start == self.goal {
            return Ok(Some(Path::from_steps(vec![self.start]).unwrap()));
        }
        let wait = |terminal, toll| Stop {
            terminal,
            toll,
            price: usize::MAX,
            source: 0,
            tied: false,
        };
        // Settled stops by price, then the waiting ones.
        let mut stops = Vec::with_capacity(n);
        stops.push(Stop {
            price: 0,
            ..wait(0, 0)
        });
        for (door, b) in doors.iter().zip(1..) {
            if let Some(toll) = door {
                stops.push(wait(b, toll.get()));
            }
        }
        stops.push(wait(n - 1, self.goal_toll));
        let mut last = 0;
        while stops[last].terminal != n - 1 {
            let (settled, waiting) = stops.split_at_mut(last + 1);
            let Stop {
                terminal, price, ..
            } = settled[last];
            let tree = &self.trees[terminal];
            // Prices follow no pattern that a branch could learn.
            let (mut least, mut next) = (usize::MAX, 0);
            for (i, stop) in waiting.iter_mut().enumerate() {
                let entry = price.saturating_add(tree.interior(stop.terminal));
                let offer = entry.saturating_add(stop.toll - 1);
                let better = offer < stop.price;
                stop.tied = !better & (stop.tied | (offer == stop.price));
                stop.source = select_unpredictable(better, last, stop.source);
                stop.price = select_unpredictable(better, offer, stop.price);
                next = select_unpredictable(stop.price < least, i, next);
                least = least.min(stop.price);
            }
            if least == usize::MAX {
                return Ok(None);
            }
            // Tolls are positive, so stops at one price never lead to each other.
            waiting.swap(0, next);
            waiting[0].price += 1;
            last += 1;
        }
        let cost = stops[last].price;

        // Walk back. Most tolls leave one way to arrive. Only a tie needs the runs
        // that decide it.
        let mut arrivals = Vec::new();
        let mut branches = Vec::with_capacity(16);
        let mut length = 1;
        while last != 0 {
            let Stop {
                terminal,
                mut source,
                tied,
                ..
            } = stops[last];
            let tree = &self.trees[terminal];
            let mut arc = if tied {
                if arrivals.is_empty() {
                    arrivals = self.arrivals(&stops[..=last]);
                }
                let arrival = arrivals[terminal].expect("settled");
                source = arrival.source;
                arrival.leaf
            } else {
                let from = stops[source].terminal;
                let leaf = tree.arcs.iter().position(|arc| arc.source == from);
                leaf.expect("each leg has a leaf")
            };
            let end = branches.len();
            while let Some((ways, next)) = tree.branch(arc) {
                length += ways.len();
                branches.push(ways);
                arc = next;
            }
            branches[end..].reverse();
            last = source;
        }
        let mut steps = Vec::with_capacity(length);
        let mut p = self.start;
        steps.push(p);
        for ways in branches.into_iter().rev() {
            steps.extend(ways.iter().map(|&way| {
                p = moved(p, way);
                p
            }));
        }
        Ok(Some(Path::from_steps_with_cost(steps, cost).unwrap()))
    }

    // How A* arrives at the last of these settled stops and every other on a cheapest
    // way there, by terminal.
    #[inline(never)]
    fn arrivals(&self, stops: &[Stop]) -> Vec<Option<Arrival>> {
        // Which run of constant f A* exhausts first.
        let site = |cell: usize| {
            let p = Point::new(cell % self.stride, cell / self.stride);
            (manhattan_distance(p, self.goal), cell)
        };
        let n = self.trees.len();
        let cheapest = |a: &Stop, b: &Stop| {
            let interior = self.trees[a.terminal].interior(b.terminal);
            a.price.checked_add(interior) == Some(b.price - b.toll)
        };
        let mut wanted = vec![false; stops.len()];
        wanted[stops.len() - 1] = true;
        for (i, b) in stops.iter().enumerate().skip(1).rev() {
            if wanted[i] {
                for (a, wanted) in stops[..i].iter().zip(&mut wanted) {
                    *wanted |= cheapest(a, b);
                }
            }
        }
        let mut places = vec![UNSEEN; n];
        let mut settled = vec![None::<Arrival>; n];
        settled[0] = Some(Arrival {
            seed: self.start.y * self.stride + self.start.x,
            source: 0,
            leaf: 0,
        });
        places[0] = 0;
        let mut winners = Vec::<Option<(u8, usize, Arrival)>>::new();
        for (i, stop) in stops.iter().enumerate().skip(1) {
            if !wanted[i] {
                continue;
            }
            places[stop.terminal] = i;
            let tree = &self.trees[stop.terminal];
            winners.clear();
            winners.resize(tree.arcs.len() + 1, None);
            for (leaf, arc) in tree.arcs.iter().enumerate() {
                let mut offer = if arc.source == UNSEEN {
                    let Some((.., prior)) = winners[leaf] else {
                        continue;
                    };
                    prior
                } else {
                    let Some(Arrival { seed, .. }) = settled[arc.source] else {
                        continue;
                    };
                    let source = places[arc.source];
                    if !cheapest(&stops[source], stop) {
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
                    offer.seed = if carries && (arc.next < tree.arcs.len() || stop.toll == 1) {
                        seed
                    } else {
                        arc.end
                    };
                    *best = Some((way, seed, offer));
                }
            }
            settled[stop.terminal] = winners[tree.arcs.len()].map(|(.., arrival)| arrival);
        }
        settled
    }
}

// Prices are packed when no path can outgrow 32 bits, tolls when none outgrows 16.
trait Word: Copy + Default + Ord {
    // Two words in one integer, so that a single comparison orders them.
    type Pair: Copy + Ord;
    const ZERO: Self;
    fn pack(value: usize) -> Self;
    fn get(self) -> usize;
    fn pair(high: Self, low: Self) -> Self::Pair;
    fn split(pair: Self::Pair) -> (Self, Self);
}

impl Word for u16 {
    type Pair = u32;
    const ZERO: Self = 0;
    fn pack(value: usize) -> Self {
        value as u16
    }
    fn get(self) -> usize {
        self.into()
    }
    fn pair(high: Self, low: Self) -> u32 {
        u32::from(high) << 16 | u32::from(low)
    }
    fn split(pair: u32) -> (Self, Self) {
        ((pair >> 16) as u16, pair as u16)
    }
}

impl Word for u32 {
    type Pair = u64;
    const ZERO: Self = 0;
    fn pack(value: usize) -> Self {
        value as u32
    }
    fn get(self) -> usize {
        self as usize
    }
    fn pair(high: Self, low: Self) -> u64 {
        u64::from(high) << 32 | u64::from(low)
    }
    fn split(pair: u64) -> (Self, Self) {
        ((pair >> 32) as u32, pair as u32)
    }
}

impl Word for usize {
    type Pair = u128;
    const ZERO: Self = 0;
    fn pack(value: usize) -> Self {
        value
    }
    fn get(self) -> usize {
        self
    }
    fn pair(high: Self, low: Self) -> u128 {
        (high as u128) << 64 | low as u128
    }
    fn split(pair: u128) -> (Self, Self) {
        ((pair >> 64) as usize, pair as usize)
    }
}

// No flood may enter the cell: a wall, a gap, a terminal or a cell already offered.
const SHUT: u8 = 1;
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
    // Its price without its own toll.
    entry: W,
    // To the trip goal.
    hops: W,
    // For travel from the root, where the run of constant f began: hops, then cell.
    run: [W; 2],
    // For travel to the root, the next cell where f rises. Then the number of such
    // links down to the root and a link that skips many.
    anchor: W,
    depth: W,
    jump: W,
}

// Where cells lie in the padded tables.
#[derive(Clone, Copy)]
struct Layout {
    stride: usize,
    offsets: [usize; 4],
}

impl Layout {
    #[inline(always)]
    fn step(self, v: usize, way: u8) -> usize {
        v.wrapping_add(self.offsets[usize::from(way & 3)])
    }

    #[inline(always)]
    fn point(self, u: usize) -> Point {
        Point::new(u % self.stride, u / self.stride)
    }
}

// The latest step of a walk. A branch that expects another like it lets the walk go
// on while the mark that decides is still loading.
#[derive(Default)]
struct Course {
    way: u8,
    offset: usize,
}

impl Course {
    #[inline(always)]
    fn step(&mut self, layout: Layout, v: usize, way: u8) -> usize {
        if way != self.way || self.offset == 0 {
            self.way = way;
            self.offset = layout.offsets[usize::from(way & 3)];
        }
        v.wrapping_add(self.offset)
    }
}

// The physical steps from a flood's root to a terminal still to flood, as ways.
struct Leg {
    from: usize,
    to: usize,
    ways: Range<usize>,
}

// Where a flood still has to go, and the least a trip pays outside that leg.
struct Target<W> {
    terminal: usize,
    cell: usize,
    rest: usize,
    // Once the flood is over, the cheapest price up to there.
    nominal: W,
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
    layout: Layout,
    // Zero for walls and terminals.
    tolls: Vec<T>,
    // Cheapest way from the root through this cell, its own toll included. A
    // terminal's toll is left out. Zero until the first offer, and for walls.
    // Also lends its slots to queue links, nodes and arc numbers.
    prices: Vec<W>,
    // Between floods SHUT where there is no toll.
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
    later: BinaryHeap<Reverse<W::Pair>>,
}

// The tables of a settled flood, all of one length so that one check covers a cell.
struct Field<'a, W: Word, T: Word> {
    prices: &'a mut [W],
    tolls: &'a [T],
    marks: &'a mut [u8],
    nodes: &'a mut Vec<Node<W>>,
    region: &'a mut Vec<W>,
    path: &'a mut Vec<W>,
    goal: Point,
    layout: Layout,
    inward: bool,
    outward: bool,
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
        // One table at a time, which the compiler can copy in blocks.
        let mut tolls = vec![T::ZERO; size];
        let costs = grid.traversal_costs().chunks_exact(grid.width());
        for (tolls, costs) in tolls.chunks_exact_mut(stride).zip(costs) {
            for (toll, &cost) in tolls.iter_mut().zip(costs) {
                *toll = T::pack(cost);
            }
        }
        let cells = grid.cells().chunks_exact(grid.width());
        for (marks, cells) in marks.chunks_exact_mut(stride).zip(cells) {
            for (mark, &cell) in marks.iter_mut().zip(cells) {
                *mark |= u8::from(cell != Cell::Open);
            }
            marks[grid.width()] = SHUT;
        }
        for (toll, &mark) in tolls.iter_mut().zip(&marks) {
            *toll = select_unpredictable(mark == SHUT, T::ZERO, *toll);
        }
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
            layout: Layout {
                stride,
                offsets: [stride.wrapping_neg(), usize::MAX, 1, stride],
            },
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
        let mut trees = Vec::new();
        trees.resize_with(count, Tree::default);
        // One flood settles both directions between its root and every target.
        // The goal's also prices the trip without doors, which bounds every other
        // useful leg. After the start, the terminal farthest from the rest goes
        // first and leaves short floods.
        let mut open: Vec<_> = (0..count).collect();
        let mut distances = Vec::new();
        while open.len() > 1 {
            let i = if open.len() == count {
                last
            } else if open[0] == 0 {
                0
            } else {
                farthest_door(&distances, &open)
            };
            let a = open.remove(i);
            survey.explore(a, &open, &mut trees);
            if a == last {
                // Every trip using doors needs a final leg from one to the goal.
                // Without one, the goal flood alone has answered every preview.
                if trees[1..last].iter().all(|tree| tree.outgoing.is_empty()) {
                    return trees;
                }
                distances = reaches(terminals, &open[1..]);
            } else if a != 0 {
                for &b in &open {
                    distances[b] -= hops(a, b) as u128;
                }
            }
            // Every useful trip through another door leaves the start and reaches
            // the goal by legs that these two floods priced.
            if survey.bound.is_some() && (a == 0 || a == last) {
                let side = usize::from(a == last);
                for (b, ends) in survey.ends.iter_mut().enumerate().take(last).skip(1) {
                    ends[side] = (1..last)
                        .map(|door| (door, trees[door.min(a)].interior(door.max(a))))
                        .filter(|&(_, interior)| interior != usize::MAX)
                        .map(|(door, interior)| (interior + 1).saturating_add(hops(door, b)))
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
        let sides = self.layout.offsets.map(|offset| root.wrapping_add(offset));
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
                    nominal: W::ZERO,
                });
            }
        }
        if wanted.is_empty() {
            let reach = self.harvest(&mut trees[a], a, &[]);
            self.reset(a, reach);
            return;
        }
        for target in &wanted {
            self.marks[target.cell] = 0;
        }
        for (side, used) in sides.into_iter().zip(used) {
            if !used && let Some(mark) = self.marks.get_mut(side) {
                *mark = SHUT;
            }
        }
        let pivot = wanted
            .iter()
            .any(|target| a == last && target.terminal == 0)
            .then_some(self.cells[0]);
        let far = self.flood(root, pivot, &wanted);
        for target in &wanted {
            self.marks[target.cell] = SHUT;
        }
        // Nominal toll of the root while it can end a leg.
        self.tolls[root] = T::pack(1);
        // Nothing travels to the start or from the goal.
        (self.inward, self.outward) = (a > 0, a < last);
        let hops = W::pack(manhattan_distance(self.terminals[a], self.goal));
        self.nodes.push(Node {
            cell: W::pack(root),
            entry: W::ZERO,
            hops,
            run: [hops, W::pack(root)],
            anchor: W::ZERO,
            depth: W::ZERO,
            jump: W::ZERO,
        });
        self.prices[root] = W::ZERO;
        self.marks[root] = TAKEN | LINKED;
        // Like walls, targets now have no price, for no leg leads through one.
        wanted.retain_mut(|target| {
            target.nominal = std::mem::take(&mut self.prices[target.cell]);
            let nominal = target.nominal.get();
            let dear = self
                .bound
                .is_some_and(|bound| bound < target.rest.saturating_add(nominal));
            nominal != 0 && !dear
        });
        let size = self.prices.len();
        for &Target {
            terminal: b,
            cell,
            nominal,
            ..
        } in &wanted
        {
            if self.inward {
                trees[b].record(a, nominal.get(), last);
            }
            Field {
                prices: &mut self.prices[..size],
                tolls: &self.tolls[..size],
                marks: &mut self.marks[..size],
                nodes: &mut self.nodes,
                region: &mut self.region,
                path: &mut self.path,
                goal: self.goal,
                layout: self.layout,
                inward: self.inward,
                outward: self.outward,
            }
            .settle(cell, nominal);
            if self.outward {
                trees[a].record(b, nominal.get(), last);
                let begin = self.ways.len();
                let mut v = cell;
                let mut course = Course::default();
                while v != root {
                    let way = self.marks[v] >> 4;
                    self.ways.push(3 - way);
                    v = course.step(self.layout, v, way);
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
        let reach = self.harvest(&mut trees[a], a, if self.inward { &wanted } else { &[] });
        self.reset(a, reach.max(far));
    }

    // Clears what a flood from a terminal and its harvest left in the tables. No step
    // is free, so neither went farther than this many.
    fn reset(&mut self, a: usize, reach: usize) {
        let Point { x, y } = self.terminals[a];
        let stride = self.layout.stride;
        let around = |at: usize, end: usize| {
            at.saturating_sub(reach)..end.min(at.saturating_add(reach).saturating_add(1))
        };
        let (mut columns, mut rows) = (around(x, stride), around(y, self.marks.len() / stride));
        if columns.len() == stride {
            // Whole rows are one stretch.
            columns = rows.start * stride..rows.end * stride;
            rows = 0..1;
        }
        for row in rows {
            let cells = row * stride + columns.start..row * stride + columns.end;
            self.prices[cells.clone()].fill(W::ZERO);
            for (mark, &toll) in self.marks[cells.clone()].iter_mut().zip(&self.tolls[cells]) {
                *mark = u8::from(toll == T::ZERO);
            }
        }
    }

    // Joins stretches of open cells from row to row.
    #[inline(never)]
    fn find_rooms(&mut self) {
        // Provisional names. A name's parent is never larger.
        let mut parents = vec![0usize];
        fn find(parents: &mut [usize], mut a: usize) -> usize {
            while parents[a] != a {
                parents[a] = parents[parents[a]];
                a = parents[a];
            }
            a
        }
        #[inline(never)]
        fn join(parents: &mut [usize], a: usize, b: usize) -> usize {
            let (a, b) = (find(parents, a), find(parents, b));
            parents[a.max(b)] = a.min(b);
            a.min(b)
        }
        // Drops the stretches before this one if they are half of all or more, and
        // counts them.
        #[inline(never)]
        fn forget(runs: &mut Vec<(usize, usize, usize)>, above: usize) -> usize {
            let past = if above < runs.len() / 2 { 0 } else { above };
            runs.drain(..past);
            past
        }
        // The cells beside terminals in order, then a last one that no stretch reaches.
        let mut rooms = vec![[0; 4]; self.cells.len()];
        let slots = rooms.as_flattened_mut();
        let mut beside = Vec::with_capacity(slots.len() + 1);
        beside.extend((0..slots.len()).map(|slot| {
            let v = self.cells[slot / 4];
            (self.layout.step(v, (slot % 4) as u8), slot)
        }));
        beside.push((usize::MAX, 0));
        beside.sort_unstable();
        let mut beside = &beside[..];
        // Open stretches as the cells below them, and their names. Those before `above`
        // end too early to touch another.
        let mut runs = Vec::<(usize, usize, usize)>::with_capacity(16);
        let mut above = 0;
        let stride = self.layout.stride;
        let (blocks, rest) = self.marks.as_chunks::<64>();
        let mut tail = [SHUT; 64];
        tail[..rest.len()].copy_from_slice(rest);
        let mut before = 1;
        let mut begin = UNSEEN;
        for (i, block) in blocks.iter().chain([&tail]).enumerate() {
            let mut shut = 0u64;
            for (j, &eight) in block.as_chunks().0.iter().enumerate() {
                // Gathers the low bits of eight bytes in the highest byte.
                let bits = u64::from_le_bytes(eight).wrapping_mul(0x0102_0408_1020_4080) >> 56;
                shut |= bits << (8 * j);
            }
            // The cells that differ from the one before. The gap shuts each row, so every
            // stretch ends in its own.
            let mut edges = shut ^ (shut << 1 | before);
            before = shut >> 63;
            while edges != 0 {
                let end = 64 * i + edges.trailing_zeros() as usize;
                edges &= edges - 1;
                if begin == UNSEEN {
                    begin = end;
                    continue;
                }
                let mut name = 0;
                while let Some(&(from, to, up)) = runs.get(above)
                    && from < end
                {
                    if to > begin {
                        if name == 0 {
                            name = up;
                        } else if name != up {
                            name = join(&mut parents, name, up);
                        }
                    }
                    if to > end {
                        break;
                    }
                    above += 1;
                }
                if name == 0 {
                    name = parents.len();
                    parents.push(name);
                }
                if runs.len() == runs.capacity() {
                    above -= forget(&mut runs, above);
                }
                runs.push((begin + stride, end + stride, name));
                while beside[0].0 < end {
                    let (u, slot) = beside[0];
                    if u >= begin {
                        slots[slot] = name;
                    }
                    beside = &beside[1..];
                }
                begin = UNSEEN;
            }
        }
        for room in slots {
            *room = find(&mut parents, *room);
        }
        self.rooms = rooms;
    }

    // Queue the price INCLUDING the cell about to offer it. Thus every
    // neighbor's first offer is cheapest, and the last target's ends the flood.
    // No cell of a cheapest leg is still missing then. Returns the last price that
    // made offers, which is one at the root.
    #[inline(never)]
    fn flood(&mut self, root: usize, pivot: Option<usize>, targets: &[Target<W>]) -> usize {
        let size = self.prices.len();
        let (prices, tolls) = (&mut self.prices[..size], &self.tolls[..size]);
        let seen = &mut self.marks[..size];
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
        // below, counted from one, or zero at the end.
        let mut soon = [W::ZERO; 64];
        let mut due = 0u64;
        let mut probes = [[W::ZERO; 4]; 16];
        let later = &mut self.later;
        later.clear();
        let mut price = 1usize;
        let mut link = W::pack(root + 1);
        let [up, .., down] = self.layout.offsets;
        loop {
            let mut found = false;
            while link != W::ZERO {
                // Mark all neighbors, whatever they are, but give each its own slot. A
                // probe can wait for every older store whose address is unknown, so
                // none here may depend on another probe.
                let mut new = 0u64;
                for (i, slots) in probes.iter_mut().enumerate() {
                    let v = link.get() - 1;
                    link = std::mem::replace(&mut prices[v], W::pack(price));
                    let around = [v.wrapping_add(up), v.wrapping_sub(1), v + 1, v + down];
                    let mut bits = 0;
                    for (way, (slot, u)) in slots.iter_mut().zip(around).enumerate() {
                        if u < size {
                            *slot = W::pack(u + 1);
                            bits |= u64::from(std::mem::replace(&mut seen[u], SHUT) == 0) << way;
                        }
                    }
                    new |= bits << (4 * i);
                    if link == W::ZERO {
                        break;
                    }
                }
                // One bit per slot with a new cell, about one in four in no pattern a branch
                // could learn.
                while new != 0 {
                    let own = probes.as_flattened()[new.trailing_zeros() as usize & 63];
                    new &= new - 1;
                    let u = own.get() - 1;
                    let toll = tolls[u].get();
                    let Some(total) = price.checked_add(toll) else {
                        continue;
                    };
                    if toll.wrapping_sub(1) < 63 {
                        let bucket = total % 64;
                        prices[u] = std::mem::replace(&mut soon[bucket], own);
                        due |= 1 << bucket;
                    } else {
                        prices[u] = W::pack(total);
                        if toll == 0 {
                            found = true;
                        } else {
                            later.push(Reverse(W::pair(W::pack(total), own)));
                        }
                    }
                }
            }
            if found {
                if self.bound.is_none() && pivot.is_some_and(|cell| prices[cell] != W::ZERO) {
                    self.bound = Some(price);
                }
                limit = reach(self.bound, prices);
            }
            let ahead = due.rotate_right((price % 64) as u32).trailing_zeros() as usize;
            let far = later.peek().map(|&Reverse(pair)| W::split(pair).0.get());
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
                let Reverse(pair) = later.pop().unwrap();
                let (_, own) = W::split(pair);
                prices[own.get() - 1] = std::mem::replace(&mut soon[bucket], own);
            }
            due &= !(1 << bucket);
            link = std::mem::take(&mut soon[bucket]);
        }
        let last = price;
        // Cells still waiting get their price back.
        while due != 0 {
            let ahead = due.rotate_right((price % 64) as u32).trailing_zeros() as usize;
            let bucket = (price + ahead) % 64;
            due &= !(1 << bucket);
            let mut link = soon[bucket];
            while link != W::ZERO {
                let slot = &mut prices[link.get() - 1];
                link = std::mem::replace(slot, W::pack(price + ahead));
            }
        }
        last
    }
}

impl<W: Word, T: Word> Field<'_, W, T> {
    // The ways a cheapest leg can go on to the root from v, which it enters at this
    // price, one bit each. Then those of them that lead to unsettled cells.
    #[inline(always)]
    fn ways_on(&self, v: usize, entry: W) -> (u8, u8) {
        let size = self.prices.len();
        let (prices, tolls, marks) = (&self.prices, &self.tolls[..size], &self.marks[..size]);
        let (mut ways, mut marked) = (0, 0);
        for way in 0..4 {
            let u = self.layout.step(v, way);
            if u < size {
                let mut price = prices[u];
                if marks[u] & LINKED != 0 {
                    price = W::pack(self.nodes[price.get()].entry.get() + tolls[u].get());
                }
                ways |= u8::from(price == entry) << way;
                marked |= u8::from(marks[u] & TAKEN != 0) << way;
            }
        }
        if ways & (ways - 1) != 0 {
            let p = self.layout.point(v);
            let (hops, root) = (manhattan_distance(p, self.goal), self.nodes[0].hops.get());
            if entry.get() == root.abs_diff(hops) {
                // No step costs less than one, so all of the rest cost that and gain on the
                // trip goal, or all lose. Then f and hops never tell the ways on apart. By
                // index alone, travel either way keeps to the upper edge of all of them,
                // and the lowest index stays on it.
                ways &= ways.wrapping_neg();
            } else if !self.inward {
                // Trips from the root alone prefer a nearer neighbor to any other. Leave
                // out the cells that only the others lead to.
                let near = ways & self.homeward(p);
                if near != 0 {
                    ways = near;
                }
            }
        }
        (ways, ways & !marked)
    }

    #[inline(always)]
    fn entry(&self, v: usize) -> W {
        W::pack(self.prices[v].get() - self.tolls[v].get())
    }

    // Settles A*'s ties at every cell on a cheapest way from a target to the root,
    // for travel either way. The rest of a trip through a cell does not depend on
    // where it began, so later targets share the cells of earlier ones.
    #[inline(never)]
    fn settle(mut self, mut v: usize, nominal: W) {
        let mut entry = nominal;
        // At most the price of any cell waiting below.
        let mut least = nominal;
        let (mut ways, mut fresh) = self.ways_on(v, entry);
        'on: loop {
            while ways & (ways - 1) == 0 {
                let way = ways.trailing_zeros() as u8;
                // Branch on a straight run. Then no load decides the next.
                loop {
                    self.marks[v] = TAKEN | way | way << 4;
                    v = self.layout.step(v, way);
                    // Falling prices rule out a cycle, so an unmarked cell is new.
                    if self.marks[v] & TAKEN != 0 {
                        break 'on;
                    }
                    entry = self.entry(v);
                    (ways, fresh) = self.ways_on(v, entry);
                    if ways != 1 << way {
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
                while fresh != 0 {
                    let w = self.layout.step(v, fresh.trailing_zeros() as u8);
                    fresh &= fresh - 1;
                    self.marks[w] = TAKEN;
                    // All ways on cost the same, seldom more than another cell's.
                    let mut i = self.region.len();
                    self.region.push(W::pack(w));
                    if least < entry {
                        while i > taken && self.prices[self.region[i - 1].get()] < entry {
                            self.region.swap(i - 1, i);
                            i -= 1;
                        }
                    }
                    least = least.min(entry);
                }
                let Some(next) = self.region.get(taken) else {
                    break 'on;
                };
                v = next.get();
                entry = self.entry(v);
                (ways, fresh) = self.ways_on(v, entry);
                if taken + 1 == self.region.len() {
                    self.region.pop();
                    break;
                }
            }
        }
        self.make_room(self.region.len());
        let mut region = std::mem::take(self.region);
        for v in region.iter().rev() {
            let v = v.get();
            self.untie(v, self.marks[v] >> 4);
        }
        region.clear();
        *self.region = region;
    }

    // Picks the ways that A* takes through v once all its ways on are settled.
    #[inline(always)]
    fn untie(&mut self, v: usize, mut ways: u8) {
        let homeward = self.homeward(self.layout.point(v));
        let mut to = ways.trailing_zeros() as u8;
        let mut from = to;
        let mut next = self.node(self.layout.step(v, to));
        let mut last = next;
        loop {
            ways &= ways - 1;
            if ways == 0 {
                break;
            }
            let way = ways.trailing_zeros() as u8;
            let rival = self.node(self.layout.step(v, way));
            if self.inward && self.sooner(rival, next) {
                (to, next) = (way, rival);
            }
            // From the root the nearer neighbor has the lower f. Next the earlier
            // run of constant f goes first. Within a run monotone branches keep
            // their index order.
            let run = |way: u8, node: usize| (!homeward >> way & 1, self.nodes[node].run);
            if self.outward && run(way, rival) < run(from, last) {
                (from, last) = (way, rival);
            }
        }
        self.link(v, [to, from], homeward, next, last);
    }

    // The node of a settled cell. Cells with one way on get theirs on demand.
    #[inline(always)]
    fn node(&mut self, v: usize) -> usize {
        if self.marks[v] & LINKED == 0 {
            // Lend a copy, so that `self` stays in registers.
            Field {
                prices: self.prices,
                marks: self.marks,
                nodes: self.nodes,
                region: self.region,
                path: self.path,
                ..*self
            }
            .link_run(v);
        }
        self.prices[v].get()
    }

    #[inline(never)]
    fn link_run(&mut self, mut v: usize) {
        while self.marks[v] & LINKED == 0 {
            self.path.push(W::pack(v));
            v = self.layout.step(v, self.marks[v] & 3);
        }
        self.make_room(self.path.len());
        let mut p = self.layout.point(v);
        while let Some(v) = self.path.pop() {
            let v = v.get();
            let mark = self.marks[v];
            p = moved(p, 3 - (mark & 3));
            let next = self.prices[self.layout.step(v, mark & 3)].get();
            self.link(v, [mark & 3, mark >> 4], self.homeward(p), next, next);
        }
    }

    // Grow the largest scratch table by little more than it needs.
    #[inline(always)]
    fn make_room(&mut self, more: usize) {
        if self.nodes.capacity() - self.nodes.len() < more {
            self.nodes.reserve_exact(more.max(self.nodes.len() / 16));
        }
    }

    #[inline(always)]
    fn link(&mut self, v: usize, [to, from]: [u8; 2], homeward: u8, next: usize, last: usize) {
        let nearer = |way: u8| homeward >> way & 1 != 0;
        let (nodes, one) = (&self.nodes, T::pack(1));
        let below = &nodes[next];
        let cell = W::pack(v);
        let hops = W::pack(below.hops.get() + 2 * usize::from(nearer(to)) - 1);
        let mut node = Node {
            cell,
            entry: self.entry(v),
            hops,
            run: [hops, cell],
            anchor: W::ZERO,
            depth: W::ZERO,
            jump: W::ZERO,
        };
        if self.outward && self.tolls[v] == one && !nearer(from) {
            node.run = nodes[last].run;
        }
        if self.inward {
            // The root alone is its own anchor.
            if next != 0 && nearer(to) && self.tolls[self.layout.step(v, to)] == one {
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
        self.prices[v] = W::pack(nodes.len());
        self.marks[v] = TAKEN | LINKED | to | from << 4;
        self.make_room(1);
        self.nodes.push(node);
    }

    // The ways that lead from p nearer to the trip goal, one bit each.
    #[inline(always)]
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
                    let short = nodes[far.get()].depth < depth;
                    a = select_unpredictable(short, nodes[a].anchor, far).get();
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
        let climb = a.entry.get().wrapping_sub(b.entry.get());
        let away = a.hops.get().wrapping_sub(b.hops.get());
        if climb == away {
            (a.hops, a.cell) < (b.hops, b.cell)
        } else {
            climb.wrapping_sub(away) as isize > 0
        }
    }
}

impl<W: Word, T: Word> Survey<'_, W, T> {
    // Joins all legs to b, once every other terminal's flood or b's own has settled them.
    // Returns the length of the longest leg from another flood.
    #[inline(never)]
    fn harvest(&mut self, tree: &mut Tree, b: usize, settled: &[Target<W>]) -> usize {
        let root = self.cells[b];
        // Each leaf marks only its new branch. Retain every confluence once. A
        // branch only ever joins an earlier one, so later branches go first.
        let mut nodes = std::mem::take(&mut self.joints);
        nodes.clear();
        let mut length = 0;
        let own = settled.iter().map(|target| (target.terminal, None));
        let legs = self.legs.iter().filter(|leg| leg.to == b);
        let reach = legs.clone().map(|leg| leg.ways.len()).max().unwrap_or(0);
        let legs = legs.map(|leg| (leg.from, Some(self.ways[leg.ways.clone()].iter())));
        for (source, mut ways) in own.chain(legs) {
            let mut v = self.cells[source];
            nodes.push((length, v, source));
            let mut course = Course::default();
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
                v = course.step(self.layout, v, way);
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
            let mut p = self.layout.point(v);
            let mut hops = manhattan_distance(p, self.goal);
            let mut course = Course::default();
            loop {
                let way = self.marks[v] & 3;
                let u = course.step(self.layout, v, way);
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
        self.joints = nodes;
        reach
    }
}

#[cfg(test)]
mod tests;
