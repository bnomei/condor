//! `replanning-grid/edit-band`: independent route previews for one fixed trip.
//!
//! Progress is the base cost from the start minus the base cost from the goal.
//! The repair reuses route prefixes and suffixes outside the band affected by
//! edits. Newly reachable cells have no base costs, so the search can extend
//! beyond the original component even when the band is narrow.

use std::{
    cmp::Reverse,
    collections::{BinaryHeap, VecDeque},
    hint::select_unpredictable,
    mem::{replace, take},
    num::NonZeroUsize,
};

use super::UNSEEN;
use crate::{
    Cell, Dijkstra, Grid, GridEditError, GridSearchError, Pathfinder, Point, SearchRequest,
    search::validate_request,
};

type Write = (Point, Option<NonZeroUsize>);

/// Minimum entry price and owned steps from start through goal, inclusive.
/// The start is free. The price can exceed `usize::MAX`.
pub type EditBandRoute = (u128, Vec<Point>);

/// Invalid input to [`EditBand::preview`].
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum EditBandError {
    /// The first out-of-bounds write, in input order.
    #[error(transparent)]
    Edit(GridEditError),
    /// The final writes close the start or goal.
    #[error(transparent)]
    Endpoint(GridSearchError),
}

/// Independent four-way previews of one trip on a borrowed base grid.
///
/// Each preview starts from the same base, even after an error. Previews
/// take no budget and return no visit counts.
///
/// Coincident endpoints need no search. For distinct endpoints, a preview
/// reuses base costs if the base connects the endpoints, the batch contains
/// at most 16 writes and `cell_count * max_toll <= i32::MAX / 16`. Otherwise
/// it searches an edited copy. Repeated writes count separately. `max_toll`
/// is the largest toll assigned in the base grid's history or proposed in
/// this batch, including overwritten values.
pub struct EditBand<'a> {
    base: &'a Grid,
    trip: SearchRequest,
    index: Option<Index>,
}

// Each field, discount sum and Manhattan span fits one n * max_toll bound.
// Leave room for two gains, signed progress, both tree legs and a middle walk.
const LIMIT: usize = i32::MAX as usize / 16;
const INF: i32 = i32::MAX;
// An open cell that a flood did not reach, or not yet.
const UNMET: i32 = -1;
const NONE: u32 = u32::MAX;
const MAX_WRITES: usize = 16;
// Searched cells before each look at half as many around the goal.
const PATIENCE: u32 = 1024;
// Costs one word of flags can tell apart.
const STEPS: usize = usize::BITS as usize;

impl<'a> EditBand<'a> {
    /// Borrows the base for a fixed trip. The endpoints need not be connected.
    ///
    /// # Errors
    /// Rejects a blocked or out-of-bounds start, then goal, on the base grid.
    pub fn new(base: &'a Grid, start: Point, goal: Point) -> Result<Self, GridSearchError> {
        let trip = SearchRequest::new(start, goal);
        validate_request(base, trip)?;
        let index = if start != goal && base.max_assigned_cost() <= LIMIT / base.cell_count() {
            Index::build(base, trip)
        } else {
            None
        };
        Ok(Self { base, trip, index })
    }

    /// Previews absolute cell assignments. `None` blocks a cell, `Some(toll)`
    /// opens or reprices it. The last write per cell wins. Omitted cells keep
    /// their base state. An empty slice queries the unmodified base.
    ///
    /// Returns any cheapest [`EditBandRoute`], even above `usize::MAX`, or
    /// `Ok(None)` only if disconnected. Ties need not follow [`crate::AStar`].
    ///
    /// # Errors
    /// Rejects the first out-of-bounds write before checking whether the final
    /// assignments close the start, then the goal.
    pub fn preview(
        &mut self,
        writes: &[(Point, Option<NonZeroUsize>)],
    ) -> Result<Option<EditBandRoute>, EditBandError> {
        let base = self.base;
        let mut max = base.max_assigned_cost();
        for &(point, toll) in writes {
            if !base.contains(point) {
                return Err(EditBandError::Edit(GridEditError::OutOfBounds {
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
            return Err(EditBandError::Endpoint(GridSearchError::InvalidStart {
                point: start,
            }));
        }
        if closed(goal) {
            return Err(EditBandError::Endpoint(GridSearchError::InvalidGoal {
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
        // A disconnected base has no reusable trip, but an opening can connect it.
        let mut grid = base.clone();
        for &(p, toll) in writes {
            if let Some(w) = toll {
                grid.set_cell(p, Cell::Open).unwrap();
                grid.set_traversal_cost(p, w.get()).unwrap();
            } else {
                grid.set_cell(p, Cell::Blocked).unwrap();
            }
        }
        // Use ordinary Dijkstra only when the bound fits its usize path cost.
        if max <= usize::MAX / grid.cell_count() {
            let result = Dijkstra
                .search(&grid, self.trip)
                .map_err(EditBandError::Endpoint)?;
            return Ok(result
                .path()
                .map(|p| (p.cost() as u128, p.steps().to_vec())));
        }
        Ok(wide(&grid, self.trip))
    }
}

/// Reconstructs a route with `u128` costs when the `usize` bound fails.
/// The heap pops predecessors by cost and all pay the same toll to enter a
/// given cell, so the first offer to that cell is cheapest.
fn wide(grid: &Grid, trip: SearchRequest) -> Option<EditBandRoute> {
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
    // Outward base costs from the start and goal, each with a free root.
    // The goal field is lazy. INF marks base walls, UNMET unreached open cells.
    cost: [i32; 2],
    // Queue link of a flood, then the search label. NONE between proposals.
    label: u32,
}

struct Index {
    nodes: Vec<Node>,
    stride: usize,
    start: usize,
    goal: usize,
    // Connected cells by progress. Empty until a proposal needs some.
    order: Vec<u32>,
    // More sampled open pairs have unequal tolls than equal tolls.
    rough: bool,
    // Cumulative counts by progress relative to the start, empty for wide ranges.
    ends: Vec<u32>,
    // Whether a full sort has fixed the traversal order within tied groups.
    settled: bool,
    // The cheapest old trip.
    old: Vec<Point>,
    // Empty buffers of the last search.
    touched: Vec<u32>,
    links: Vec<(u32, u32)>,
    level: VecDeque<u32>,
    max_toll: i32,
    goal_toll: i32,
}

struct Zone {
    lo: i32,
    hi: i32,
    doors: Vec<Door>,
    // Nondominated bounds via doors from a base cell with known start cost
    // and goal price: max(.0 - start, goal - .1, .2).
    guides: Vec<(i32, i32, i32)>,
    // Bit cell % STEPS is set for every door.
    marks: usize,
}

/// An opening adjacent to the base component or a discount within it.
/// The repair bounds the remaining cost via each possible next door.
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
    /// Lower bound via this door using base costs inside the component
    /// and Manhattan distance on an island.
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
        let shut = Node {
            toll: 0,
            cost: [INF; 2],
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
                        cost: [UNMET; 2],
                        label: NONE,
                    }
                } else {
                    shut
                }
            }));
            nodes.push(shut);
        }
        nodes.resize(nodes.len() + stride, shut);
        // The sample only selects immediate or batched queue linking in
        // `flood_near`. Both variants assign costs on first discovery.
        let mut sample = [0; 2];
        for pair in nodes.windows(2).step_by(31) {
            let [a, b] = [pair[0].toll, pair[1].toll];
            sample[usize::from(a != b)] += u32::from(a != 0 && b != 0);
        }
        let mut index = Self {
            nodes,
            rough: sample[1] > sample[0],
            stride,
            start: 0,
            goal: 0,
            order: Vec::new(),
            ends: Vec::new(),
            settled: false,
            old: Vec::new(),
            touched: Vec::new(),
            links: Vec::new(),
            level: VecDeque::new(),
            max_toll: base.max_assigned_cost() as i32,
            goal_toll: base.traversal_cost(trip.goal)? as i32,
        };
        index.start = index.cell(trip.start);
        index.goal = index.cell(trip.goal);
        index.flood::<0>(index.start);
        if !index.nodes[index.goal].connected() {
            return None;
        }
        let mut old = Vec::new();
        index.trace::<0>(index.goal, &mut old);
        old.reverse();
        index.old = old;
        Some(index)
    }

    /// Groups connected cells by progress. Use counting buckets for a narrow
    /// range until a route tie requires the sorted order within a group.
    fn gather(&mut self, settle: bool) {
        // Both triangle inequalities put every cell between the endpoints.
        let first = self.nodes[self.start].progress();
        let span = (self.nodes[self.goal].progress() - first) as usize + 1;
        let cells = (self.nodes.iter().enumerate()).filter(|(_, node)| node.connected());
        self.settled = settle || span > self.nodes.len();
        if self.settled {
            let known = take(&mut self.order).len().max(self.old.len());
            let mut order = Vec::with_capacity(known);
            for (i, node) in cells {
                let n = order.len();
                if n == order.capacity() {
                    order.reserve_exact(n.min(self.nodes.len() - n));
                }
                order.push((node.progress(), i as u32));
            }
            order.sort_unstable_by_key(|p| p.0);
            self.order = order.into_iter().map(|p| p.1).collect();
            self.order.shrink_to_fit();
            return;
        }
        let mut ends = vec![0u32; span];
        for (_, node) in cells.clone() {
            ends[(node.progress() - first) as usize] += 1;
        }
        let mut total = 0;
        for end in &mut ends {
            total += *end;
            *end = total - *end;
        }
        let mut order = vec![0; total as usize];
        for (i, node) in cells {
            let end = &mut ends[(node.progress() - first) as usize];
            order[*end as usize] = i as u32;
            *end += 1;
        }
        self.order = order;
        self.ends = ends;
    }

    /// Count the ordered cells before some progress.
    fn rank(&self, progress: i32) -> usize {
        let ahead = progress - self.nodes[self.start].progress();
        if self.ends.is_empty() {
            (self.order).partition_point(|&i| self.nodes[i as usize].progress() < progress)
        } else if ahead <= 0 {
            0
        } else {
            self.ends[ahead as usize - 1] as usize
        }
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
    fn flood<const K: usize>(&mut self, root: usize) {
        if (self.max_toll as usize) < STEPS {
            return if self.rough {
                self.flood_near::<K, true>(root)
            } else {
                self.flood_near::<K, false>(root)
            };
        }
        let (stride, nodes) = (self.stride, &mut self.nodes[..]);
        nodes[root].cost[K] = 0;
        // A cost waits at the highest base 64 digit where it differs from now.
        // Digits in a level's wheel are later than now's. LIMIT fits 5 levels.
        let mut wheels = [[NONE; 64]; 5];
        let mut used = [0u64; 5];
        wheels[0][0] = root as u32;
        used[0] = 1;
        let mut now = 0;
        while let Some(level) = used.iter().position(|&slots| slots != 0) {
            let slot = used[level].trailing_zeros() as usize;
            used[level] &= used[level] - 1;
            let mut u = replace(&mut wheels[level][slot], NONE);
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
                node.label = replace(&mut wheels[level][slot], v as u32);
                used[level] |= 1 << slot;
            };
            while u != NONE {
                let i = u as usize;
                u = replace(&mut nodes[i].label, NONE);
                if level > 0 {
                    link(&mut nodes[i], i);
                    continue;
                }
                for v in around(stride, i) {
                    let node = &mut nodes[v];
                    if node.cost[K] == UNMET {
                        node.cost[K] = now + node.toll;
                        link(node, v);
                    }
                }
            }
        }
    }

    /// The same flood where every queued cost is less than a word ahead of now.
    fn flood_near<const K: usize, const ROUGH: bool>(&mut self, root: usize) {
        let (stride, nodes) = (self.stride, &mut self.nodes[..]);
        nodes[root].cost[K] = 0;
        // The list for cost c starts at heads[c % STEPS]. Bit k of ahead tells
        // whether any cell waits at now + k.
        let mut heads = [NONE; STEPS];
        heads[0] = root as u32;
        let mut ahead = 1usize;
        let mut met = [0; 256];
        let mut now = 0;
        while ahead != 0 {
            let step = ahead.trailing_zeros();
            now += step as i32;
            ahead = ahead >> step & !1;
            let mut u = replace(&mut heads[now as usize % STEPS], NONE);
            while u != NONE && !ROUGH {
                let i = u as usize;
                u = replace(&mut nodes[i].label, NONE);
                for v in around(stride, i) {
                    let node = &mut nodes[v];
                    if node.cost[K] == UNMET {
                        let cost = now + node.toll;
                        node.cost[K] = cost;
                        node.label = replace(&mut heads[cost as usize % STEPS], v as u32);
                        ahead |= 1 << (node.toll as usize % STEPS);
                    }
                }
            }
            // Mark each cell immediately so two parents in a batch cannot queue it twice.
            while u != NONE {
                let mut n = 0;
                while u != NONE && n <= met.len() - 4 {
                    let i = u as usize;
                    u = replace(&mut nodes[i].label, NONE);
                    for v in around(stride, i) {
                        let node = &mut nodes[v];
                        let unmet = node.cost[K] == UNMET;
                        node.cost[K] = select_unpredictable(unmet, now + node.toll, node.cost[K]);
                        met[n % 256] = v as u32;
                        n += usize::from(unmet);
                    }
                }
                for &v in &met[..n] {
                    let node = &mut nodes[v as usize];
                    let head = &mut heads[node.cost[K] as usize % STEPS];
                    node.label = replace(head, v);
                    ahead |= 1 << (node.toll as usize % STEPS);
                }
            }
        }
    }

    /// Traces a base path back to the flood root. Choose the first neighbor
    /// in index order with the required predecessor cost, regardless of the
    /// order in which the flood processed tied cells.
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

    fn preview(&mut self, base: &Grid, writes: &[Write]) -> Option<EditBandRoute> {
        if self.nodes[self.start].cost[1] == UNMET {
            // A batch touching neither the start component nor its neighbors
            // leaves the trip unchanged, so the goal flood can stay deferred.
            let connected = |cell: usize| self.nodes[cell].connected();
            if !writes.iter().any(|&(p, _)| {
                let cell = self.cell(p);
                connected(cell) || around(self.stride, cell).into_iter().any(connected)
            }) {
                let price = self.nodes[self.goal].cost[0];
                return Some((price as u128, self.old.clone()));
            }
            self.flood::<1>(self.goal);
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
    #[inline(always)]
    fn quote(&self, zone: &Zone, cell: usize, node: &Node) -> i32 {
        if !node.connected() {
            return self.quote_doors(zone, cell, (0, INF), Some(self.point(cell)));
        }
        let (s, g) = (node.cost[0], node.cost[1] - node.toll + self.goal_toll);
        if zone.marks >> (cell % STEPS) & 1 != 0 {
            self.quote_doors(zone, cell, (s, g), None)
        } else {
            (zone.guides.iter()).fold(g, |rest, d| rest.min((d.0 - s).max(g - d.1).max(d.2)))
        }
    }

    /// The same bound for a cell off the old component or perhaps a door itself.
    #[inline(never)]
    fn quote_doors(&self, zone: &Zone, cell: usize, own: (i32, i32), island: Option<Point>) -> i32 {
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
            if node.connected() {
                mark(node);
                // Equal total cost puts this cell on some cheapest route.
                // Increasing start costs locate it on the stored route, if present.
                if price != INF && s + g - old + self.goal_toll == nodes[self.goal].cost[0] {
                    let i = (self.old).partition_point(|&p| nodes[self.cell(p)].cost[0] < s);
                    if self.old[i] == at {
                        price = if toll == 0 { INF } else { price + toll - old };
                    }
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
                    if !node.connected() {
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
        // doors before it from their distance to a next door, cheapest first:
        // no walk through a waiting door can undercut the least of them.
        for k in 1..doors.len() {
            let least = (k - 1..doors.len()).min_by_key(|&i| doors[i].rest).unwrap();
            doors.swap(k - 1, least);
            let (settled, waiting) = doors.split_at_mut(k);
            for d in waiting {
                let island = d.island.then_some(d.at);
                d.rest = d.rest.min(settled[k - 1].via(d.own, island));
            }
        }
        let mut guides: Vec<(i32, i32, i32)> = Vec::with_capacity(doors.len());
        let mut marks = 0;
        for d in &doors {
            marks |= 1 << (d.cell % STEPS);
            let on = d.toll + d.rest;
            let new = (d.near.0 + on, d.near.1 - on, on);
            let covers =
                |a: (i32, i32, i32), b: (i32, i32, i32)| a.0 <= b.0 && a.1 >= b.1 && a.2 <= b.2;
            if !guides.iter().any(|&old| covers(old, new)) {
                guides.retain(|&old| !covers(new, old));
                guides.push(new);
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
            guides,
            marks,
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
        if !node.connected() {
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
        let floor = zone
            .as_ref()
            .map_or(INF, |z| self.quote(z, self.start, &self.nodes[self.start]));
        if let Some(zone) = zone
            && floor < price
        {
            let (touched, links) = (take(&mut self.touched), take(&mut self.links));
            let level = take(&mut self.level);
            let mut work = Search {
                index: self,
                zone,
                touched,
                queue: Queue {
                    floor,
                    heads: [NONE; STEPS],
                    used: 0,
                    links,
                    spare: NONE,
                    far: BinaryHeap::new(),
                    level,
                },
                bound: price - 1,
                best: (price, -1, 0),
                exit: None,
                tied: false,
            };
            work.run();
            if work.tied && !work.index.settled {
                work.settle();
            }
            best = work.best.0;
            let exit = work.exit;
            let (mut touched, mut links) = (work.touched, work.queue.links);
            let mut level = work.queue.level;
            route = exit.map(|exit| self.route(exit));
            for i in touched.drain(..) {
                self.nodes[i as usize].label = NONE;
            }
            links.clear();
            level.clear();
            (self.touched, self.links, self.level) = (touched, links, level);
        }
        (best != INF).then(|| (best, route.unwrap_or_else(|| self.old.clone())))
    }

    /// Probes from the goal until its component is exhausted (`true`) or
    /// meets the start or a search label (`false`). `None` resumes next time.
    fn shut_in(&self, seen: &mut Vec<usize>, stack: &mut Vec<u32>) -> Option<bool> {
        if seen.is_empty() {
            seen.resize(self.nodes.len() / STEPS + 1, 0);
            stack.push(self.goal as u32);
        }
        for _ in 0..PATIENCE / 2 {
            let Some(u) = stack.pop() else {
                return Some(true);
            };
            let u = u as usize;
            if u == self.start || self.nodes[u].label != NONE {
                return Some(false);
            }
            // Turn toward the start first.
            let mut near = around(self.stride, u);
            if self.start < self.goal {
                near.reverse();
            }
            for v in near {
                let bit = 1 << (v % STEPS);
                if self.nodes[v].toll != 0 && seen[v / STEPS] & bit == 0 {
                    seen[v / STEPS] |= bit;
                    stack.push(v as u32);
                }
            }
        }
        None
    }

    /// Join the start tree, labeled middle and goal tree at the winning crossing.
    fn route(&mut self, (mut u, v): (usize, usize)) -> Vec<Point> {
        let mut steps = Vec::with_capacity(2 * self.old.len());
        while self.nodes[u].label != NONE {
            steps.push(self.point(u));
            let near = around(self.stride, u);
            let label = self.nodes[u].label;
            u = near[(label & 3) as usize];
            if label & 4 == 0 && !self.settled {
                // The first of several equal prefix cells labels the middle.
                let node = self.nodes[u];
                let equal = |v: usize| near.contains(&v) && self.nodes[v].cost == node.cost;
                if near.into_iter().filter(|&v| equal(v)).count() > 1 {
                    self.gather(true);
                    let (nodes, order) = (&self.nodes, &self.order);
                    let k = self.rank(node.progress());
                    let equal = |v: usize| near.contains(&v) && nodes[v].cost == node.cost;
                    u = order[k..]
                        .iter()
                        .map(|&i| i as usize)
                        .find(|&v| equal(v))
                        .unwrap();
                }
            }
        }
        self.trace::<0>(u, &mut steps);
        steps.reverse();
        self.trace::<1>(v, &mut steps);
        steps
    }
}

impl Node {
    /// Membership in the base start component, even before the goal flood.
    fn connected(&self) -> bool {
        (self.cost[0] as u32) < INF as u32
    }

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
    // The list for price p starts at heads[p % STEPS], as (cell, next) links.
    heads: [u32; STEPS],
    used: usize,
    links: Vec<(u32, u32)>,
    // Links to use again.
    spare: u32,
    far: BinaryHeap<Reverse<(i32, u32)>>,
    // FIFO for new quotes at or below the current floor.
    level: VecDeque<u32>,
}

impl Queue {
    fn push(&mut self, quote: i32, cell: u32) {
        if quote <= self.floor {
            self.level.push_back(cell);
        } else {
            self.defer(quote, cell);
        }
    }

    fn defer(&mut self, quote: i32, cell: u32) {
        if quote - self.floor < STEPS as i32 {
            let head = &mut self.heads[quote as usize % STEPS];
            let link = (cell, *head);
            if let Some(spare) = self.links.get_mut(self.spare as usize) {
                *head = replace(&mut self.spare, spare.1);
                *spare = link;
            } else {
                *head = self.links.len() as u32;
                self.links.push(link);
            }
            self.used |= 1 << (quote as usize % STEPS);
        } else {
            self.far.push(Reverse((quote, cell)));
        }
    }

    /// Drains the current level before raising the floor to the next quote.
    fn pop(&mut self) -> Option<u32> {
        if let Some(cell) = self.level.pop_front() {
            return Some(cell);
        }
        let ahead = self.used.rotate_right(self.floor as u32 % STEPS as u32);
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
        let slot = self.floor as usize % STEPS;
        let i = self.heads[slot];
        let (cell, next) = self.links[i as usize];
        self.heads[slot] = next;
        self.links[i as usize].1 = replace(&mut self.spare, i);
        if next == NONE {
            self.used ^= 1 << slot;
        }
        Some(cell)
    }
}

struct Search<'a> {
    index: &'a mut Index,
    zone: Zone,
    // Middle cells whose labels need clearing. Bits 0–1 point to the parent,
    // bit 2 marks a middle parent, and higher bits hold the cost.
    touched: Vec<u32>,
    queue: Queue,
    bound: i32,
    // Complete price, then predecessor cost and cell. Prefixes use (-1, 0).
    best: (i32, i32, usize),
    exit: Option<(usize, usize)>,
    // Whether the order of equal prefix cells picked the exit.
    tied: bool,
}

impl Search<'_> {
    fn run(&mut self) {
        let (start, max_toll) = (self.index.start, self.index.max_toll);
        self.expand::<false>(start, 0);
        // The start comes before all other cells.
        if self.index.order.is_empty() && self.index.nodes[start].progress() < self.zone.lo {
            self.index.gather(false);
        }
        // A direct crossing or seed must leave an old prefix. Across one
        // old edge progress can rise by at most the sum of its two tolls.
        // Include this strip even if no middle cell survives.
        let mut k = self.index.rank(self.zone.lo - 2 * max_toll);
        while let Some(&i) = self.index.order.get(k) {
            let u = i as usize;
            let node = self.index.nodes[u];
            if node.progress() >= self.zone.lo {
                break;
            }
            if u != start && node.progress() + node.toll + max_toll >= self.zone.lo {
                self.expand::<false>(u, node.cost[0]);
            }
            k += 1;
        }
        let (mut spent, mut shut) = (0u32, None);
        let (mut seen, mut stack) = (Vec::new(), Vec::new());
        while let Some(u) = self.queue.pop()
            && self.queue.floor <= self.bound
        {
            let u = u as usize;
            self.expand::<true>(u, (self.index.nodes[u].label >> 3) as i32);
            // A long search without any trip may face a goal that is shut in.
            spent += 1;
            if spent % PATIENCE == 0 && self.best.0 == INF && shut.is_none() {
                shut = (self.index).shut_in(&mut seen, &mut stack);
                if shut == Some(true) {
                    return;
                }
            }
        }
    }

    /// Resolves a tied exit using the full sort's order at the same progress.
    fn settle(&mut self) {
        let Some((first, _)) = self.exit.take() else {
            return;
        };
        self.index.gather(true);
        // Only an offer at the best price passes.
        self.best.0 += 1;
        let mut k = self.index.rank(self.index.nodes[first].progress());
        while self.exit.is_none() {
            let u = self.index.order[k] as usize;
            self.expand::<false>(u, self.index.nodes[u].cost[0]);
            k += 1;
        }
    }

    /// For equal-price exits, prefix offers win in traversal order, then
    /// middle (`LATE`) offers compare by cost and cell index.
    fn expand<const LATE: bool>(&mut self, u: usize, d: i32) {
        let [up, left, right, down] = around(self.index.stride, u);
        // Ties at the same crossing keep this order.
        self.offer::<LATE>(u, d, left, 2);
        self.offer::<LATE>(u, d, right, 1);
        self.offer::<LATE>(u, d, up, 3);
        self.offer::<LATE>(u, d, down, 0);
    }

    #[inline(always)]
    fn offer<const LATE: bool>(&mut self, u: usize, d: i32, v: usize, back: u32) {
        let index = &mut *self.index;
        let node = index.nodes[v];
        // Only middle cells carry labels.
        let cost = (d + node.toll) as u32;
        let offer = cost << 3 | if LATE { 4 } else { 0 } | back;
        if node.toll == 0 || offer >= node.label {
            return;
        }
        match index.side(&self.zone, v, &node) {
            Side::Prefix => (),
            Side::Suffix => {
                // Entry at v cancels the toll subtracted when reversing G.
                let price = d + node.cost[1] + index.goal_toll;
                let offer = if LATE { (price, d, u) } else { (price, -1, 0) };
                if price > self.bound {
                    return;
                }
                if offer < self.best {
                    self.best = offer;
                    self.bound = price;
                    self.exit = Some((u, v));
                    self.tied = false;
                } else if !LATE && let Some((first, _)) = self.exit {
                    let nodes = &index.nodes;
                    self.tied |= first != index.start
                        && u != first
                        && nodes[u].progress() == nodes[first].progress();
                }
            }
            Side::Middle => {
                if cost < node.label >> 3 {
                    let quote = cost as i32 + index.quote(&self.zone, v, &node);
                    if quote > self.bound {
                        return;
                    }
                    if node.label == NONE {
                        self.touched.push(v as u32);
                    }
                    self.queue.push(quote, v as u32);
                } else if !LATE {
                    return;
                }
                index.nodes[v].label = offer;
            }
        }
    }
}

#[cfg(test)]
mod tests;
