//! `replanning-grid/edit-band`: many independent builder previews of one trip.
//! Two outward cost fields certify the ends of a route. Search only the
//! uncertain progress interval and any cells outside the old component.
//! Bounds through each opened or cheaper cell keep distant edits narrow.
//! Return any cheapest complete four-way route, never a quote or a partial path.
//! Positive entry tolls, free start, no budgets, canonical ties or persistent edits.
//! Next: seed openings straight from the old costs. Opening a large island
//! still searches ground whose costs did not change. Then measure first answers
//! and peak memory on recorded editor sessions.
//! Require a repeatable whole-session win over fresh search and repair on target
//! devices before promotion. `just test-grid-lib edit_band`, `just test-fast replanning`.

use std::{cmp::Reverse, collections::BinaryHeap, num::NonZeroUsize};

use super::UNSEEN;
use crate::{
    Cell, Dijkstra, Grid, GridEditError, GridSearchError, Pathfinder, Point, SearchRequest,
    search::validate_request,
};

type Write = (Point, Option<NonZeroUsize>);
type Route = (u128, Vec<Point>);

#[derive(Debug, PartialEq)]
enum Error {
    Edit(GridEditError),
    Endpoint(GridSearchError),
}

struct EditBand<'a> {
    base: &'a Grid,
    trip: SearchRequest,
    index: Option<Index>,
}

// Each field, discount sum and Manhattan span fits one n * max_toll bound.
// Leave room for two gains, signed progress, both tree legs and a middle walk.
const LIMIT: usize = i32::MAX as usize / 16;
const INF: i32 = i32::MAX;
const NONE: u32 = u32::MAX;
const MAX_WRITES: usize = 16;

impl<'a> EditBand<'a> {
    fn new(base: &'a Grid, start: Point, goal: Point) -> Result<Self, GridSearchError> {
        let trip = SearchRequest::new(start, goal);
        validate_request(base, trip)?;
        let index = if start != goal && base.max_assigned_cost() <= LIMIT / base.cell_count() {
            Index::build(base, trip)
        } else {
            None
        };
        Ok(Self { base, trip, index })
    }

    /// Absolute assignments: None closes, Some opens at that price or reprices.
    /// The last assignment wins. Reject bad proposals before touching scratch.
    fn preview(&mut self, writes: &[Write]) -> Result<Option<Route>, Error> {
        let base = self.base;
        let mut max = base.max_assigned_cost();
        for &(point, toll) in writes {
            if !base.contains(point) {
                return Err(Error::Edit(GridEditError::OutOfBounds {
                    point,
                    width: base.width(),
                    height: base.height(),
                }));
            }
            max = max.max(toll.map_or(0, NonZeroUsize::get));
        }
        let SearchRequest { start, goal, .. } = self.trip;
        let closed = |p| matches!(writes.iter().rfind(|w| w.0 == p), Some((_, None)));
        if closed(start) {
            return Err(Error::Endpoint(GridSearchError::InvalidStart {
                point: start,
            }));
        }
        if closed(goal) {
            return Err(Error::Endpoint(GridSearchError::InvalidGoal {
                point: goal,
            }));
        }
        if start == goal {
            return Ok(Some((0, vec![start])));
        }
        if let Some(index) = &mut self.index
            && writes.len() <= MAX_WRITES
            && max <= LIMIT / base.cell_count()
        {
            return Ok(index.preview(base, writes));
        }
        let mut grid = base.clone();
        for &(p, toll) in writes {
            if let Some(w) = toll {
                grid.set_cell(p, Cell::Open).unwrap();
                grid.set_traversal_cost(p, w.get()).unwrap();
            } else {
                grid.set_cell(p, Cell::Blocked).unwrap();
            }
        }
        if max <= usize::MAX / grid.cell_count() {
            let result = Dijkstra.search(&grid, self.trip).map_err(Error::Endpoint)?;
            return Ok(result
                .path()
                .map(|p| (p.cost() as u128, p.steps().to_vec())));
        }
        Ok(wide(&grid, self.trip))
    }
}

/// A connected trip can exceed Path's usize. Still emit its full witness.
/// All arrivals at a cell pay the same toll, so the first offer is the least.
fn wide(grid: &Grid, trip: SearchRequest) -> Option<Route> {
    let [root, goal] = [trip.start, trip.goal].map(|p| grid.index_of(p).unwrap());
    let mut labels = vec![(u128::MAX, UNSEEN); grid.cell_count()];
    labels[root].0 = 0;
    let mut heap = BinaryHeap::from([Reverse((0, root))]);
    while let Some(Reverse((d, u))) = heap.pop() {
        if u == goal {
            let mut steps = Vec::new();
            let mut u = goal;
            while u != UNSEEN {
                steps.push(grid.point_from_index(u));
                u = labels[u].1;
            }
            steps.reverse();
            return Some((d, steps));
        }
        grid.for_each_neighbor4(grid.point_from_index(u), |_, v| {
            if labels[v].0 == u128::MAX {
                labels[v] = (d + grid.traversal_costs()[v] as u128, u);
                heap.push(Reverse((labels[v].0, v)));
            }
        });
    }
    None
}

/// Everything a repair reads about one cell. A closed border surrounds the map.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Node {
    // The price in this proposal. Zero is closed.
    toll: i32,
    // Complete old costs outward from the start and from the goal, whose own
    // tolls are free. INF off the old component.
    cost: [i32; 2],
    // Queue link of a flood, then the search label. NONE between proposals.
    label: u32,
}

struct Index {
    nodes: Vec<Node>,
    stride: usize,
    start: usize,
    goal: usize,
    // Connected cells by progress. Empty until a proposal needs the goal costs.
    order: Vec<u32>,
    // The cheapest old trip.
    old: Vec<Point>,
    max_toll: i32,
    goal_toll: i32,
}

struct Zone {
    lo: i32,
    hi: i32,
    doors: Vec<Door>,
}

/// An opened contact or discounted old cell. No walk between two of them can
/// undercut the old costs, so a few bounds per door guide the whole search.
struct Door {
    cell: usize,
    at: Point,
    toll: i32,
    // Least start cost and greatest goal price among the old cells beside it.
    near: (i32, i32),
    // Start cost and goal price of the door itself, as seen by those cells.
    own: (i32, i32),
    // Leads off the old component, where only distance bounds a walk.
    island: bool,
    // Lower bound on the price from the door to the goal.
    rest: i32,
}

impl Door {
    /// Bound a trip on through this door to the goal, from an old cell by its
    /// start cost and goal price or from an island by its position.
    fn via(&self, (s, g): (i32, i32), island: Option<Point>) -> i32 {
        let walk = if let Some(p) = island {
            (self.at.x.abs_diff(p.x) + self.at.y.abs_diff(p.y)) as i32 - 1
        } else {
            (self.near.0 - s).max(g - self.near.1)
        };
        walk.max(0) + self.toll + self.rest
    }
}

enum Side {
    Prefix,
    Suffix,
    Middle,
}

impl Index {
    fn build(base: &Grid, trip: SearchRequest) -> Option<Self> {
        let stride = base.width() + 1;
        // Closed cells look settled until their flood is done.
        let shut = Node {
            toll: 0,
            cost: [-1; 2],
            label: NONE,
        };
        let mut nodes = Vec::with_capacity(stride * (base.height() + 2));
        nodes.resize(stride, shut);
        let tolls = base.traversal_costs().chunks_exact(base.width());
        for (cells, tolls) in base.cells().chunks_exact(base.width()).zip(tolls) {
            nodes.extend(cells.iter().zip(tolls).map(|(&cell, &toll)| {
                if cell == Cell::Open {
                    Node {
                        toll: toll as i32,
                        cost: [INF; 2],
                        label: NONE,
                    }
                } else {
                    shut
                }
            }));
            nodes.push(shut);
        }
        nodes.resize(nodes.len() + stride, shut);
        let mut index = Self {
            nodes,
            stride,
            start: 0,
            goal: 0,
            order: Vec::new(),
            old: Vec::new(),
            max_toll: base.max_assigned_cost() as i32,
            goal_toll: base.traversal_cost(trip.goal)? as i32,
        };
        index.start = index.cell(trip.start);
        index.goal = index.cell(trip.goal);
        index.flood::<0>(index.start);
        if index.nodes[index.goal].cost[0] == INF {
            return None;
        }
        let mut old = Vec::new();
        index.trace::<0>(index.goal, &mut old);
        old.reverse();
        index.old = old;
        Some(index)
    }

    /// Index the way to the goal for the first proposal that needs it.
    fn finish(&mut self) {
        let mut order = Vec::with_capacity(self.flood::<1>(self.goal));
        for (i, node) in self.nodes.iter().enumerate() {
            if node.cost[0] != INF {
                order.push((node.progress(), i as u32));
            }
        }
        order.sort_unstable_by_key(|p| p.0);
        self.order = order.into_iter().map(|p| p.1).collect();
        // Collecting reuses the pairs' buffer.
        self.order.shrink_to_fit();
    }

    fn cell(&self, p: Point) -> usize {
        (p.y + 1) * self.stride + p.x
    }

    fn point(&self, cell: usize) -> Point {
        Point::new(cell % self.stride, cell / self.stride - 1)
    }

    // Settling cells by cost offers each cell its lowest entry price first: all
    // arrivals pay the same toll. So one label per cell suffices, and the links
    // of a timing wheel can hold every queued cell without growing.
    fn flood<const K: usize>(&mut self, root: usize) -> usize {
        let (stride, nodes) = (self.stride, &mut self.nodes[..]);
        nodes[root].cost[K] = 0;
        nodes[root].label = NONE;
        // A cost waits at the highest base 64 digit where it differs from now.
        // Digits in a level's wheel are later than now's. LIMIT fits 5 levels.
        let mut wheels = [[NONE; 64]; 5];
        let mut used = [0u64; 5];
        wheels[0][0] = root as u32;
        used[0] = 1;
        let (mut now, mut settled) = (0, 0);
        while let Some(level) = used.iter().position(|&slots| slots != 0) {
            let slot = used[level].trailing_zeros() as usize;
            used[level] &= used[level] - 1;
            let mut u = std::mem::replace(&mut wheels[level][slot], NONE);
            let shift = 6 * level;
            now = (now >> shift >> 6 << 6 | slot as i32) << shift;
            let mut link = |node: &mut Node, v: usize| {
                let ahead = node.cost[K] ^ now;
                let level = if ahead < 64 {
                    0
                } else {
                    ahead.ilog2() as usize / 6
                };
                let slot = (node.cost[K] >> (6 * level)) as usize % 64;
                node.label = std::mem::replace(&mut wheels[level][slot], v as u32);
                used[level] |= 1 << slot;
            };
            while u != NONE {
                let i = u as usize;
                u = nodes[i].label;
                if level > 0 {
                    link(&mut nodes[i], i);
                    continue;
                }
                settled += 1;
                for v in around(stride, i) {
                    let node = &mut nodes[v];
                    if node.cost[K] == INF {
                        node.cost[K] = now + node.toll;
                        link(node, v);
                    }
                }
            }
        }
        for node in nodes {
            node.label = NONE;
            if node.toll == 0 {
                node.cost[K] = INF;
            }
        }
        settled
    }

    /// Append a cell's old path to the root of a flood. Cells settle by (cost,
    /// index), and every offer to a cell adds the same toll. So the parent is
    /// the first neighbor by index at the right cost.
    fn trace<const K: usize>(&self, mut cell: usize, steps: &mut Vec<Point>) {
        let mut p = self.point(cell);
        loop {
            steps.push(p);
            let node = &self.nodes[cell];
            if node.cost[K] == 0 {
                return;
            }
            let from = node.cost[K] - node.toll;
            let [up, left, right, down] = around(self.stride, cell);
            if self.nodes[up].cost[K] == from {
                (cell, p.y) = (up, p.y - 1);
            } else if self.nodes[left].cost[K] == from {
                (cell, p.x) = (left, p.x - 1);
            } else if self.nodes[right].cost[K] == from {
                (cell, p.x) = (right, p.x + 1);
            } else {
                (cell, p.y) = (down, p.y + 1);
            }
        }
    }

    fn preview(&mut self, base: &Grid, writes: &[Write]) -> Option<Route> {
        if self.order.is_empty() {
            // Edits that touch no connected cell leave the old trip as it is.
            let connected = |cell: usize| self.nodes[cell].cost[0] != INF;
            if !writes.iter().any(|&(p, _)| {
                let cell = self.cell(p);
                connected(cell) || around(self.stride, cell).into_iter().any(connected)
            }) {
                let price = self.nodes[self.goal].cost[0];
                return Some((price as u128, self.old.clone()));
            }
            self.finish();
        }
        // Leaving the start is free, and every trip pays the goal once. Keep
        // their old tolls in the search and settle the goal's at the end.
        let mut goal_toll = self.goal_toll;
        for &(p, toll) in writes {
            let toll = toll.map_or(0, |w| w.get() as i32);
            let cell = self.cell(p);
            if cell == self.goal {
                goal_toll = toll;
            } else if cell != self.start {
                self.nodes[cell].toll = toll;
            }
        }
        let route = self.repair(base, writes);
        for &(p, _) in writes {
            let cell = self.cell(p);
            self.nodes[cell].toll = base.traversal_cost(p).unwrap_or(0) as i32;
        }
        route.map(|(price, steps)| ((price - self.goal_toll + goal_toll) as u128, steps))
    }

    /// Never more than the new price from a cell, once entered, to the goal.
    fn quote(&self, zone: &Zone, cell: usize) -> i32 {
        let node = &self.nodes[cell];
        let (own, island) = if node.cost[0] == INF {
            ((0, INF), Some(self.point(cell)))
        } else {
            let rest = node.cost[1] - node.toll + self.goal_toll;
            ((node.cost[0], rest), None)
        };
        zone.doors.iter().fold(own.1, |rest, d| {
            rest.min(if d.cell == cell {
                d.rest
            } else {
                d.via(own, island)
            })
        })
    }

    /// The uncertain interval and the price of the old trip, if it survives.
    fn zone(&self, base: &Grid, writes: &[Write]) -> (Option<Zone>, i32) {
        let nodes = &self.nodes[..];
        let mut edits: Vec<_> = writes.iter().map(|&(p, _)| (self.cell(p), p)).collect();
        edits.sort_unstable_by_key(|e| e.0);
        edits.dedup();
        // Mark changed old vertices and surviving contacts with new openings.
        // Old islands can only enter the trip through such a contact.
        let (mut lo, mut hi) = (i32::MAX, i32::MIN);
        let mut mark = |node: &Node| {
            let x = node.progress();
            lo = lo.min(x);
            hi = hi.max(x);
        };
        let mut contacts = Vec::new();
        let mut doors = Vec::new();
        let mut discounts = 0;
        let mut price = nodes[self.goal].cost[0];
        for (cell, at) in edits {
            let node = &nodes[cell];
            let (toll, [s, g]) = (node.toll, node.cost);
            let old = base.traversal_cost(at).unwrap_or(0) as i32;
            if old == toll {
                continue;
            }
            if s != INF {
                mark(node);
                // Start costs increase along the old trip.
                let i = (self.old).partition_point(|&p| nodes[self.cell(p)].cost[0] < s);
                if self.old[i..].first() == Some(&at) && price != INF {
                    price = if toll == 0 { INF } else { price + toll - old };
                }
                if toll != 0 && toll < old {
                    discounts += old - toll;
                    let rest = g - old + self.goal_toll;
                    doors.push(Door {
                        cell,
                        at,
                        toll,
                        near: (s - old, rest + old),
                        own: (s, rest),
                        island: false,
                        rest,
                    });
                }
            } else if old == 0 {
                let (mut near, mut own, mut island) = ((INF, 0), (0, INF), false);
                for v in around(self.stride, cell) {
                    let node = &nodes[v];
                    if node.toll == 0 {
                        continue;
                    }
                    let [s, g] = node.cost;
                    if s == INF {
                        island = true;
                        continue;
                    }
                    mark(node);
                    let old = base.traversal_cost(self.point(v)).unwrap() as i32;
                    contacts.push((node.cost, old, at, toll));
                    near = (near.0.min(s), near.1.max(g - old + self.goal_toll));
                    own = (own.0.max(s - old), own.1.min(g + self.goal_toll));
                }
                if own.1 != INF {
                    doors.push(Door {
                        cell,
                        at,
                        toll,
                        near,
                        own,
                        island,
                        rest: own.1,
                    });
                }
            }
        }
        if lo > hi {
            return (None, price);
        }
        // From first entrance a to last opening b, even multiple excursions
        // cost at least Manhattan(a,b). Charge discounts on the two remaining
        // old pieces at most once in total, since an optimum is simple.
        let [forward, back_gain] = [0, 1].map(|k| {
            let mut gain = 0;
            for &(u, _, a, toll) in &contacts {
                for &(v, old, b, _) in &contacts {
                    let span = (a.x.abs_diff(b.x) + a.y.abs_diff(b.y)) as i32;
                    gain = gain.max(v[k] - old - u[k] - toll - span);
                }
            }
            gain + discounts
        });
        // A cheapest trip leaves its last door over old ground. Settle the
        // doors before it from their distance to a next door.
        let mut changed = doors.len() > 1;
        while changed {
            changed = false;
            for i in 0..doors.len() {
                let d = &doors[i];
                let island = d.island.then_some(d.at);
                let rest = (doors.iter())
                    .filter(|e| e.cell != d.cell)
                    .fold(d.rest, |rest, e| rest.min(e.via(d.own, island)));
                changed |= rest < d.rest;
                doors[i].rest = rest;
            }
        }
        // Progress never decreases on the old start tree. Retreating by r
        // after the last mark costs at least r above the old field by the
        // goal triangle inequality. Strict improvement needs r < forward.
        // Keep the mark itself even at zero gain (closures). Mirror for G.
        let zone = Zone {
            lo: lo - (forward - 1).max(0),
            hi: hi + (back_gain - 1).max(0),
            doors,
        };
        (Some(zone), price)
    }

    fn side(&self, zone: &Zone, v: usize, node: &Node) -> Side {
        if v == self.start {
            return Side::Prefix;
        }
        if v == self.goal {
            return Side::Suffix;
        }
        if node.cost[0] == INF {
            return Side::Middle;
        }
        let x = node.progress();
        if x < zone.lo {
            Side::Prefix
        } else if x > zone.hi {
            Side::Suffix
        } else {
            Side::Middle
        }
    }

    fn repair(&mut self, base: &Grid, writes: &[Write]) -> Option<(i32, Vec<Point>)> {
        let (zone, price) = self.zone(base, writes);
        // The old trip is an upper bound while it is legal.
        let mut best = price;
        let mut route = None;
        let floor = zone.as_ref().map_or(INF, |z| self.quote(z, self.start));
        if let Some(zone) = zone
            && floor < price
        {
            let mut work = Search {
                index: self,
                zone,
                touched: Vec::with_capacity(128),
                queue: Queue {
                    floor,
                    heads: [NONE; 64],
                    used: 0,
                    links: Vec::with_capacity(128),
                    spare: NONE,
                    far: BinaryHeap::new(),
                },
                bound: price - 1,
                best: (price, -1, 0),
                exit: None,
            };
            work.run();
            best = work.best.0;
            let (exit, touched) = (work.exit, work.touched);
            route = exit.map(|exit| self.route(exit));
            for i in touched {
                self.nodes[i as usize].label = NONE;
            }
        }
        (best != INF).then(|| (best, route.unwrap_or_else(|| self.old.clone())))
    }

    /// Join the start tree, labeled middle and goal tree at the winning crossing.
    fn route(&self, (mut u, v): (usize, usize)) -> Vec<Point> {
        let mut steps = Vec::with_capacity(2 * self.old.len());
        while self.nodes[u].label != NONE {
            steps.push(self.point(u));
            u = around(self.stride, u)[(self.nodes[u].label & 3) as usize];
        }
        self.trace::<0>(u, &mut steps);
        steps.reverse();
        self.trace::<1>(v, &mut steps);
        steps
    }
}

impl Node {
    fn progress(&self) -> i32 {
        self.cost[0] - self.cost[1]
    }
}

/// Neighbors by index: up, left, right, down.
fn around(stride: usize, cell: usize) -> [usize; 4] {
    [cell - stride, cell - 1, cell + 1, cell + stride]
}

/// Labeled cells by their least possible complete price, in any order below
/// the floor. Prices close above it have a list each. Others wait in a heap.
struct Queue {
    floor: i32,
    // The list for price p starts at heads[p % 64], as (cell, next) links.
    heads: [u32; 64],
    used: u64,
    links: Vec<(u32, u32)>,
    // Links to use again.
    spare: u32,
    far: BinaryHeap<Reverse<(i32, u32)>>,
}

impl Queue {
    fn push(&mut self, quote: i32, cell: u32) {
        let quote = quote.max(self.floor);
        if quote - self.floor < 64 {
            let head = &mut self.heads[quote as usize % 64];
            let link = (cell, *head);
            if let Some(spare) = self.links.get_mut(self.spare as usize) {
                *head = std::mem::replace(&mut self.spare, spare.1);
                *spare = link;
            } else {
                *head = self.links.len() as u32;
                self.links.push(link);
            }
            self.used |= 1 << (quote % 64);
        } else {
            self.far.push(Reverse((quote, cell)));
        }
    }

    /// Take a cell with the least price and raise the floor to it.
    fn pop(&mut self) -> Option<u32> {
        let ahead = self.used.rotate_right(self.floor as u32 % 64);
        if let Some(&Reverse((quote, cell))) = self.far.peek()
            && (ahead == 0 || quote < self.floor + ahead.trailing_zeros() as i32)
        {
            self.floor = quote;
            self.far.pop();
            return Some(cell);
        }
        if ahead == 0 {
            return None;
        }
        self.floor += ahead.trailing_zeros() as i32;
        let slot = self.floor as usize % 64;
        let i = self.heads[slot];
        let (cell, next) = self.links[i as usize];
        self.heads[slot] = next;
        self.links[i as usize].1 = std::mem::replace(&mut self.spare, i);
        if next == NONE {
            self.used ^= 1 << slot;
        }
        Some(cell)
    }
}

struct Search<'a> {
    index: &'a mut Index,
    zone: Zone,
    // Labeled middle cells. A label holds cost << 3 | (4 if the parent is
    // middle) | the side of the parent. Comparing them picks the first offer.
    touched: Vec<u32>,
    queue: Queue,
    bound: i32,
    // Complete price, then the middle label and cell that offered it first.
    best: (i32, i32, usize),
    exit: Option<(usize, usize)>,
}

impl Search<'_> {
    fn run(&mut self) {
        let (start, max_toll) = (self.index.start, self.index.max_toll);
        self.expand(start, 0, 0);
        // A direct crossing or seed must leave an old prefix. Across one
        // old edge progress can rise by at most the sum of its two tolls.
        // Include this strip even if no middle cell survives.
        let nodes = &self.index.nodes;
        let left = self.zone.lo - 2 * max_toll;
        let mut k = (self.index.order).partition_point(|&i| nodes[i as usize].progress() < left);
        while let Some(&i) = self.index.order.get(k) {
            let u = i as usize;
            let node = self.index.nodes[u];
            if node.progress() >= self.zone.lo {
                break;
            }
            if u != start && node.progress() + node.toll + max_toll >= self.zone.lo {
                self.expand(u, node.cost[0], 0);
            }
            k += 1;
        }
        while let Some(u) = self.queue.pop()
            && self.queue.floor <= self.bound
        {
            let u = u as usize;
            self.expand(u, (self.index.nodes[u].label >> 3) as i32, 4);
        }
    }

    /// Offer a settled cell to its neighbors. Offers from the prefix come
    /// first (late = 0), in order, then those of the middle by (cost, cell).
    fn expand(&mut self, u: usize, d: i32, late: u32) {
        let [up, left, right, down] = around(self.index.stride, u);
        // Ties at the same crossing keep this order.
        for (v, back) in [(left, 2), (right, 1), (up, 3), (down, 0)] {
            let index = &mut *self.index;
            let node = index.nodes[v];
            if node.toll == 0 {
                continue;
            }
            match index.side(&self.zone, v, &node) {
                Side::Prefix => (),
                Side::Suffix => {
                    // Entry at v cancels the toll subtracted when reversing G.
                    let price = d + node.cost[1] + index.goal_toll;
                    let offer = if late == 0 {
                        (price, -1, 0)
                    } else {
                        (price, d, u)
                    };
                    if price <= self.bound && offer < self.best {
                        self.best = offer;
                        self.bound = price;
                        self.exit = Some((u, v));
                    }
                }
                Side::Middle => {
                    let cost = (d + node.toll) as u32;
                    let offer = cost << 3 | late | back;
                    if offer >= node.label || (late == 0 && cost == node.label >> 3) {
                        continue;
                    }
                    if cost < node.label >> 3 {
                        let quote = cost as i32 + index.quote(&self.zone, v);
                        if quote > self.bound {
                            continue;
                        }
                        if node.label == NONE {
                            self.touched.push(v as u32);
                        }
                        self.queue.push(quote, v as u32);
                    }
                    index.nodes[v].label = offer;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
