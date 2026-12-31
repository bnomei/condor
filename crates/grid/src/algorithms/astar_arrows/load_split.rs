//! Minimize peak monitored traffic on cheapest routes to one depot.

use std::{cmp::Reverse, collections::BTreeMap, collections::BinaryHeap};

use super::{DOWN, LEFT, RIGHT, UP, offset};
use crate::{Cell, Grid, Path, Point, algorithms::UNSEEN};

/// Invalid preparation or the first failed order in ascending ID order.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum LoadSplitError {
    /// The depot is blocked or out of bounds.
    #[error("invalid depot")]
    InvalidDepot,
    /// The monitor is blocked or out of bounds.
    #[error("invalid monitor at {0:?}")]
    InvalidMonitor(Point),
    /// This order starts on a blocked or out-of-bounds tile.
    #[error("invalid start for order {0}")]
    InvalidStart(u64),
    /// This order cannot reach the depot at a cost that fits in `usize`.
    #[error("no representable route for order {0}")]
    NoRepresentableRoute(u64),
}

/// A complete dispatch and a witness that no smaller peak is possible.
#[derive(Debug, PartialEq, Eq)]
pub struct LoadSplitPlan {
    /// One cheapest walk per order, in ascending ID order.
    pub routes: Vec<(u64, Path)>,
    /// The smallest possible maximum number of orders visiting any watched tile.
    /// A watched start counts once per order. The depot never counts. If no
    /// watched tile is visited, the peak is zero.
    pub peak: usize,
    /// Distinct watched tiles that prove the peak. For a positive peak, more than
    /// `(peak - 1) * cut.len()` orders must touch this set on every cheapest walk.
    /// Empty when the peak is zero.
    pub cut: Vec<Point>,
}

struct Tight<'a> {
    grid: &'a Grid,
    depot: usize,
    price: Vec<usize>,
    exits: Vec<u8>,
}

impl<'a> Tight<'a> {
    fn new(grid: &'a Grid, depot: Point) -> Result<(Self, Vec<usize>), LoadSplitError> {
        let toll = grid
            .traversal_cost(depot)
            .ok_or(LoadSplitError::InvalidDepot)?;
        let depot = grid.index_of(depot).unwrap();
        let (width, height) = (grid.width(), grid.height());
        let mut price = vec![0; grid.cell_count()];
        // A zero exit mask marks an unseen open tile. Blocked tiles and the
        // depot keep nonzero masks and a price of zero, below every offer.
        let shut = |&cell: &Cell| u8::from(cell != Cell::Open);
        let mut exits: Vec<u8> = grid.cells().iter().map(shut).collect();
        exits[depot] = 1;
        let mut order = Vec::with_capacity(grid.cell_count());
        // Process cells by remaining cost plus entry toll, then by index.
        // The first offer fixes a neighbor's cost as a free start. Equal
        // offers add all other cheapest exits before the neighbor's turn.
        let mut cost = toll;
        let mut wave = vec![depot];
        let mut next = Vec::new();
        let mut heap = BinaryHeap::new();
        while !wave.is_empty() {
            wave.sort_unstable();
            for v in wave.drain(..) {
                let mut offer = |u: usize, exit| {
                    if exits[u] == 0 {
                        price[u] = cost;
                        exits[u] = exit;
                        order.push(u);
                        // Even when no predecessor can pay to enter u, u may
                        // start a route, including at exactly usize::MAX.
                        match cost.checked_add(grid.traversal_costs()[u]) {
                            Some(total) if total == cost + 1 => next.push(u),
                            Some(total) => heap.push(Reverse((total, u))),
                            None => {}
                        }
                    } else if price[u] == cost {
                        exits[u] |= exit;
                    }
                };
                let Point { x, y } = grid.point_from_index(v);
                if x > 0 {
                    offer(v - 1, RIGHT);
                }
                if x + 1 < width {
                    offer(v + 1, LEFT);
                }
                if y > 0 {
                    offer(v - width, DOWN);
                }
                if y + 1 < height {
                    offer(v + width, UP);
                }
            }
            std::mem::swap(&mut wave, &mut next);
            if !wave.is_empty() {
                cost += 1;
            } else if let Some(&Reverse((total, _))) = heap.peek() {
                cost = total;
            }
            while let Some(&Reverse((total, u))) = heap.peek()
                && total == cost
            {
                heap.pop();
                wave.push(u);
            }
        }
        Ok((
            Self {
                grid,
                depot,
                price,
                exits,
            },
            order,
        ))
    }

    fn start(&self, id: u64, p: Point) -> Result<usize, LoadSplitError> {
        if !self.grid.is_walkable(p) {
            return Err(LoadSplitError::InvalidStart(id));
        }
        let i = self.grid.index_of(p).unwrap();
        if i != self.depot && self.price[i] == 0 {
            return Err(LoadSplitError::NoRepresentableRoute(id));
        }
        Ok(i)
    }

    fn step(&self, i: usize, bit: u8) -> usize {
        i.wrapping_add(offset(bit, self.grid.width()))
    }
}

const SINK: usize = 0;
// The distance of a port cut off from the depot. One more still fits.
const GONE: usize = UNSEEN - 1;

// A monitored fork has a capacity gate immediately after its fork node
// in allocation order. This bit recovers the fork index from the gate.
const WATCHED: u8 = 16;

/// Minimizes peak traffic on watched tiles among cheapest four-way routes.
///
/// Reuse for independent batches. Rebuild after changing the borrowed grid,
/// depot or monitor set. Ties can differ from [`crate::AStar`]. Routes may
/// overlap: this does not schedule movement or prevent collisions.
pub struct LoadSplit<'a> {
    field: Tight<'a>,
    // First network node reached from each tile, or SINK for a monitor-free suffix.
    ports: Vec<usize>,
    net: Network,
}

impl<'a> LoadSplit<'a> {
    /// Prepares the cheapest routes to an open depot. Checks the depot first,
    /// then rejects the first blocked or out-of-bounds monitor. Duplicate
    /// monitors count once, and the depot is never monitored.
    pub fn new(grid: &'a Grid, depot: Point, monitors: &[Point]) -> Result<Self, LoadSplitError> {
        let (mut field, order) = Tight::new(grid, depot)?;
        let mut watched = vec![false; grid.cell_count()];
        for &p in monitors {
            if !grid.is_walkable(p) {
                return Err(LoadSplitError::InvalidMonitor(p));
            }
            watched[grid.index_of(p).unwrap()] = p != depot;
        }
        let mut net = Draft {
            edges: Vec::with_capacity(order.len()),
            ..Draft::default()
        };
        net.node(); // depot
        net.steps[SINK] = 0;
        let mut ports = vec![SINK; grid.cell_count()];
        // Prices strictly fall along every exit, so child ports already exist.
        for i in order {
            let mut bits = field.exits[i];
            let first = bits & bits.wrapping_neg();
            let common = ports[field.step(i, first)];
            let mut same = true;
            while bits != 0 {
                let bit = bits & bits.wrapping_neg();
                let child = ports[field.step(i, bit)];
                // A monitor-free suffix cannot increase the peak. Exits
                // reaching the same port have identical load choices.
                if child == SINK {
                    field.exits[i] = bit;
                    same = false;
                    break;
                }
                same &= child == common;
                bits &= bits - 1;
            }
            if same {
                field.exits[i] = first;
            }
            let exits = field.exits[i];
            let out = if exits.is_power_of_two() {
                ports[field.step(i, exits)]
            } else {
                let fork = net.node();
                field.exits[i] |= u8::from(watched[i]) * WATCHED;
                for bit in [LEFT, RIGHT, UP, DOWN] {
                    if exits & bit != 0 {
                        net.connect(fork, ports[field.step(i, bit)]);
                    }
                }
                fork
            };
            ports[i] = if watched[i] {
                let enter = net.node();
                net.connect(enter, out);
                net.gates.push((enter, i));
                enter
            } else {
                out
            };
        }
        Ok(Self {
            field,
            ports,
            net: net.finish(),
        })
    }

    /// Assigns one cheapest route per ID, minimizing peak watched load among ties.
    /// Different IDs may share a start. Each route pays for the cells it enters,
    /// not its start. A total of `usize::MAX` is valid. An empty batch has peak zero.
    ///
    /// An invalid start, disconnection or cost overflow rejects the entire
    /// batch at the lowest failing ID. The planner retains no batch state.
    pub fn dispatch(&self, orders: &BTreeMap<u64, Point>) -> Result<LoadSplitPlan, LoadSplitError> {
        let mut demand = vec![0; self.net.steps.len()];
        for (&id, &p) in orders {
            let i = self.field.start(id, p)?;
            demand[self.ports[i]] += 1;
        }
        let (peak, cut, mut residual) = self.net.balance(&demand, orders.len());
        let grid = self.field.grid;
        let width = grid.width();
        let mut routes: Vec<(u64, Path)> = Vec::with_capacity(orders.len());
        // A single-exit stretch can be copied up to the next fork or depot.
        // `seen` stores the lane and next step; `lanes` stores the source
        // route and exclusive end. Lane zero means no cached stretch.
        let mut lanes = vec![(0, 0)];
        let mut seen = vec![(0u32, 0u32); grid.cell_count()];
        for (&id, &start) in orders {
            let mut i = grid.index_of(start).unwrap();
            let price = self.field.price[i];
            let mut p = start;
            let mut steps = Vec::with_capacity(
                start.x.abs_diff(self.field.depot % width)
                    + start.y.abs_diff(self.field.depot / width)
                    + 1,
            );
            steps.push(start);
            let mut lane = 0;
            while i != self.field.depot {
                let mut bits = self.field.exits[i];
                if !bits.is_power_of_two() {
                    lanes[lane].1 = steps.len();
                    lane = 0;
                    // All orders share a sink, so any exit with remaining
                    // positive flow can supply this order's cheapest suffix.
                    let watched = usize::from(bits / WATCHED);
                    let mut arc = self.net.last_arc(self.ports[i] - watched);
                    while residual[self.net.arcs[arc].twin] == 0 {
                        bits &= bits - 1;
                        arc -= 1;
                    }
                    residual[self.net.arcs[arc].twin] -= 1;
                    bits &= bits.wrapping_neg();
                } else if seen[i].0 != 0 {
                    let (from, at) = seen[i];
                    let (route, end) = lanes[from as usize];
                    steps.extend_from_slice(&routes[route].1.steps()[at as usize..end]);
                    p = steps[steps.len() - 1];
                    i = p.y * width + p.x;
                    continue;
                } else {
                    if lane == 0 {
                        lane = lanes.len();
                        lanes.push((routes.len(), 0));
                    }
                    // Past 32 bits a tile stays unseen and is walked again.
                    if let (Ok(lane), Ok(at)) = (lane.try_into(), steps.len().try_into()) {
                        seen[i] = (lane, at);
                    }
                }
                i = self.field.step(i, bits);
                match bits {
                    LEFT => p.x -= 1,
                    RIGHT => p.x += 1,
                    UP => p.y -= 1,
                    _ => p.y += 1,
                }
                steps.push(p);
            }
            lanes[lane].1 = steps.len();
            routes.push((id, Path::from_steps_with_cost(steps, price).unwrap()));
        }
        let cut = cut.into_iter().map(|i| grid.point_from_index(i)).collect();
        Ok(LoadSplitPlan { routes, peak, cut })
    }
}

#[derive(Default)]
struct Draft {
    steps: Vec<usize>,
    // From each node to an older one.
    edges: Vec<(usize, usize)>,
    gates: Vec<(usize, usize)>,
}

impl Draft {
    fn node(&mut self) -> usize {
        self.steps.push(GONE);
        self.steps.len() - 1
    }

    fn connect(&mut self, from: usize, to: usize) {
        self.steps[from] = self.steps[from].min(self.steps[to] + 1);
        self.edges.push((from, to));
    }

    fn finish(self) -> Network {
        // `first` runs one place ahead until every arc is in.
        let mut first = vec![0; self.steps.len() + 2];
        for &(u, v) in &self.edges {
            first[u + 2] += 1;
            first[v + 2] += 1;
        }
        let mut end = 0;
        for place in &mut first {
            end += *place;
            *place = end;
        }
        let mut arcs = vec![Arc::default(); end];
        for &(u, v) in self.edges.iter().rev() {
            let (a, b) = (first[u + 1], first[v + 1]);
            first[u + 1] += 1;
            first[v + 1] += 1;
            arcs[a] = Arc { to: v, twin: b };
            arcs[b] = Arc { to: u, twin: a };
        }
        first.pop();
        Network {
            steps: self.steps,
            first,
            arcs,
            gates: self.gates,
        }
    }
}

#[derive(Clone, Copy, Default)]
struct Arc {
    to: usize,
    // The same edge the other way.
    twin: usize,
}

struct Network {
    // Fewest arcs from each node to the depot.
    steps: Vec<usize>,
    // Node v has arcs first[v]..first[v + 1], newest edge first. Forward
    // arcs point to earlier nodes, so their twins have smaller indices.
    first: Vec<usize>,
    arcs: Vec<Arc>,
    // Each monitored port and its tile. The forward arc carries the peak limit.
    gates: Vec<(usize, usize)>,
}

impl Network {
    fn arcs(&self, u: usize) -> impl Iterator<Item = (usize, Arc)> {
        let range = self.first[u]..self.first[u + 1];
        range.clone().zip(self.arcs[range].iter().copied())
    }

    fn last_arc(&self, u: usize) -> usize {
        self.first[u + 1] - 1
    }

    // Ports with unmet demand are roots for shortest augmenting paths.
    // A residual cut bounds the next common monitor capacity. Raising the
    // capacity preserves the existing flow.
    //
    // Augmentation order determines tied routes: lowest distance label,
    // then root index, then the first residual arc descending one level.
    // Labels bound the remaining distance from below. Until capacity rises
    // they only increase, so a cursor need not restart until its label changes.
    fn balance(&self, demand: &[usize], count: usize) -> (usize, Vec<usize>, Vec<usize>) {
        let nodes = demand.len();
        let mut left = demand.to_vec();
        left[SINK] = 0;
        let mut roots: Vec<usize> = (0..nodes).filter(|&v| left[v] != 0).collect();
        let own = |(a, arc): (usize, &Arc)| if arc.twin < a { count } else { 0 };
        let mut residual: Vec<usize> = self.arcs.iter().enumerate().map(own).collect();
        for &(u, _) in &self.gates {
            residual[self.last_arc(u)] = 0;
        }
        let mut limit = 0;
        let mut cut = Vec::new();
        let mut dist = self.steps.clone();
        let mut cursor = vec![UNSEEN; nodes];
        let mut queue = Vec::new();
        let mut path: Vec<(usize, usize)> = Vec::new();
        let mut reach = Vec::new();
        // At zero capacity all roots are cut off: monitor-free routes were
        // collapsed into SINK. Each later iteration starts at another cut.
        while !roots.is_empty() {
            queue.clone_from(&roots);
            roots.iter().for_each(|&r| cursor[r] = GONE);
            let mut read = 0;
            while let Some(&u) = queue.get(read) {
                read += 1;
                dist[u] = GONE;
                for (a, arc) in self.arcs(u) {
                    if residual[a] > 0 && cursor[arc.to] != GONE {
                        cursor[arc.to] = GONE;
                        queue.push(arc.to);
                    }
                }
            }
            // Only monitored arcs can cross this residual cut: movement arcs
            // hold the entire batch and less than that was sent.
            cut.clear();
            for &(u, i) in &self.gates {
                if cursor[u] == GONE && cursor[self.arcs[self.last_arc(u)].to] != GONE {
                    cut.push(i);
                }
            }
            let forced: usize = queue.iter().map(|&v| demand[v]).sum();
            let next = forced.div_ceil(cut.len());
            queue.clear();
            for &(u, _) in &self.gates {
                let gate = self.last_arc(u);
                let d = dist[self.arcs[gate].to] + 1;
                if residual[gate] == 0 && dist[u] > d {
                    dist[u] = d;
                    queue.push(u);
                }
                residual[gate] += next - limit;
            }
            limit = next;
            queue.sort_unstable_by_key(|&u| dist[u]);
            self.lower(&residual, &mut dist, &mut queue);
            cursor.copy_from_slice(&self.first[..nodes]);

            let mut moves = 0;
            while !roots.is_empty() {
                // After repeated local relabels, recompute distances from
                // the sink over the portion reachable by this batch.
                let size = if reach.is_empty() { nodes } else { reach.len() };
                if moves > size / 16 {
                    moves = 0;
                    if reach.is_empty() {
                        reach = self.reach(demand);
                    }
                    reach.iter().for_each(|&v| dist[v] = GONE);
                    dist[SINK] = 0;
                    queue.clear();
                    queue.push(SINK);
                    self.lower(&residual, &mut dist, &mut queue);
                    cursor.copy_from_slice(&self.first[..nodes]);
                }
                let depth = roots.iter().map(|&r| dist[r]).min().unwrap();
                if depth == GONE {
                    break;
                }
                for &root in &roots {
                    if dist[root] != depth {
                        continue;
                    }
                    let mut u = root;
                    while left[root] > 0 {
                        if u == SINK {
                            let send = path
                                .iter()
                                .fold(left[root], |n, &(_, a)| n.min(residual[a]));
                            left[root] -= send;
                            let mut keep = path.len();
                            for (k, &(v, a)) in path.iter().enumerate().rev() {
                                residual[a] -= send;
                                residual[self.arcs[a].twin] += send;
                                if residual[a] == 0 {
                                    (keep, u) = (k, v);
                                }
                            }
                            path.truncate(keep);
                            continue;
                        }
                        let end = self.first[u + 1];
                        let mut a = cursor[u];
                        while a < end && (residual[a] == 0 || dist[self.arcs[a].to] + 1 != dist[u])
                        {
                            a += 1;
                        }
                        cursor[u] = a;
                        if a < end {
                            path.push((u, a));
                            u = self.arcs[a].to;
                            continue;
                        }
                        dist[u] = GONE;
                        for (a, arc) in self.arcs(u) {
                            if residual[a] > 0 && dist[arc.to] + 1 < dist[u] {
                                dist[u] = dist[arc.to] + 1;
                                cursor[u] = a;
                            }
                        }
                        moves += 1;
                        let Some((back, _)) = path.pop() else { break };
                        u = back;
                    }
                    path.clear();
                }
                roots.retain(|&r| left[r] != 0);
            }
        }
        (limit, cut, residual)
    }

    // Propagate shorter distance labels backward along positive residual arcs.
    fn lower(&self, residual: &[usize], dist: &mut [usize], queue: &mut Vec<usize>) {
        let mut read = 0;
        while let Some(&v) = queue.get(read) {
            read += 1;
            let d = dist[v] + 1;
            for (_, arc) in self.arcs(v) {
                if dist[arc.to] > d && residual[arc.twin] > 0 {
                    dist[arc.to] = d;
                    queue.push(arc.to);
                }
            }
        }
    }

    // The only nodes that flow for this batch can ever enter.
    fn reach(&self, demand: &[usize]) -> Vec<usize> {
        let mut seen: Vec<bool> = demand.iter().map(|&n| n != 0).collect();
        let mut queue: Vec<usize> = (0..seen.len()).filter(|&v| seen[v]).collect();
        let mut read = 0;
        while let Some(&u) = queue.get(read) {
            read += 1;
            for (a, arc) in self.arcs(u) {
                if arc.twin < a && !seen[arc.to] {
                    seen[arc.to] = true;
                    queue.push(arc.to);
                }
            }
        }
        queue
    }
}

#[cfg(test)]
mod tests;
