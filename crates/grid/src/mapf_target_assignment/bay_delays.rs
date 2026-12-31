//! Minimum-cost flow for interchangeable bays with one-tick deadline extensions.
//! At the minimum assignment distance, every move decreases the assignment
//! potential by one. This rules out swaps and return visits, so only a move
//! into a bay on its extra tick counts as a postponement.

use super::{Grid, MapfTargetAssignment, Point, TargetAssignmentError};
use crate::{MapfAgentPath, MapfPlan};

#[cfg(test)]
mod tests;

const SOURCE: u32 = 0;
const SINK: u32 = 1;
const FIRST_SLOT: u32 = 2;
const NONE: u32 = u32::MAX;

/// A rejected shift or deadline request. A valid but infeasible rescue is `Ok(None)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum BayDelayError {
    /// Mismatched lengths, unusable endpoints or duplicates within one set.
    #[error("invalid endpoints or incorrect number of starts, bays or dates")]
    Invalid,
    /// A connected component has different numbers of starts and bays.
    #[error("no complete matching of reachable bays")]
    Unbalanced,
    /// The shift exceeds the courier or cell-time limit. Feasibility is unknown.
    #[error("shift exceeds the supported size")]
    Limit,
}

/// A collision-free schedule using the fewest one-tick postponements at minimum movement.
#[derive(Debug, PartialEq, Eq)]
pub struct BayRescue {
    /// Zero-based indices into the input bays in ascending order, one tick each.
    pub delayed: Vec<usize>,
    /// Paths in start order, labeled by decimal zero-based start index. Each row
    /// includes ticks 0 through the horizon, with waits at its final bay.
    pub plan: MapfPlan,
    /// Total cardinal moves across all paths, excluding waits.
    pub moves: usize,
}

/// A prepared shift with interchangeable bays and editable parking deadlines.
///
/// [`Self::rescue`] minimizes postponements among schedules using the fewest
/// total cardinal moves. It can use any minimum-distance pairing, not just
/// the one returned by [`MapfTargetAssignment`]. Terrain costs are ignored.
/// Ties are unspecified; neither makespan nor arrival sum is an objective.
#[derive(Debug)]
pub struct BayDelays<'a> {
    grid: &'a Grid,
    starts: &'a [Point],
    bays: &'a [Point],
    horizon: usize,
    minimum: usize,
    // Cells up to the price bound, cheapest first, and the directions
    // of the neighbors of each cell that are one unit cheaper. Both
    // use indices relative to the start of the price band.
    origin: usize,
    order: Vec<u32>,
    downhill: Vec<u8>,
}

impl<'a> BayDelays<'a> {
    /// Maximum number of couriers in one shift.
    pub const MAX_COURIERS: usize = 256;
    /// Maximum grid cells (including walls) times `horizon + 1`.
    pub const MAX_SLOTS: usize = 1 << 17;

    /// Borrow a fixed grid, starts and bays for repeated [`Self::rescue`] calls.
    /// Each set must contain distinct walkable cells. A start can also be a bay.
    /// Preparation computes the movement minimum, not whether a schedule
    /// fits the inclusive horizon.
    ///
    /// # Errors
    ///
    /// Checks equal lengths first ([`BayDelayError::Invalid`]), then
    /// [`Self::MAX_COURIERS`] and [`Self::MAX_SLOTS`] ([`BayDelayError::Limit`]),
    /// then endpoints ([`BayDelayError::Invalid`]) and finally component balance
    /// ([`BayDelayError::Unbalanced`]). An empty shift is allowed.
    pub fn prepare(
        grid: &'a Grid,
        starts: &'a [Point],
        bays: &'a [Point],
        horizon: usize,
    ) -> Result<Self, BayDelayError> {
        if starts.len() != bays.len() {
            return Err(BayDelayError::Invalid);
        }
        if starts.len() > Self::MAX_COURIERS || horizon >= Self::MAX_SLOTS / grid.cell_count() {
            return Err(BayDelayError::Limit);
        }
        for set in [starts, bays] {
            if set.iter().enumerate().any(|(i, p)| set[..i].contains(p)) {
                return Err(BayDelayError::Invalid);
            }
        }
        let (assignment, column_potential) = MapfTargetAssignment
            .assign_with_dual(grid, starts, bays)
            .map_err(|e| match e {
                TargetAssignmentError::Infeasible => BayDelayError::Unbalanced,
                TargetAssignmentError::Limit => BayDelayError::Limit,
                _ => BayDelayError::Invalid,
            })?;
        let minimum = assignment.total_distance;
        let mut shift = Self {
            grid,
            starts,
            bays,
            horizon,
            minimum,
            origin: 0,
            order: Vec::new(),
            downhill: Vec::new(),
        };
        // No deadline can change a stationary shift or provide more than
        // `horizon` moves per courier. Neither case needs the flow graph.
        if minimum == 0 || minimum > starts.len() * horizon {
            return Ok(shift);
        }

        // phi(x) = min_j(distance(x, bay_j) - b_j). Bays start at different
        // prices and every hop adds one, so cells queue in price order if each
        // bay joins once the wave reaches its price. By then it ties with the
        // whole queue or is already in it. Skip components without endpoints.
        let mut sources: Vec<_> = bays
            .iter()
            .zip(column_potential.iter().skip(1))
            .map(|(&bay, b)| (u32::try_from(-b).unwrap(), grid.index_of(bay).unwrap()))
            .collect();
        sources.sort_unstable();
        // Each start's price is its row potential: the matched bay's
        // price plus their distance. Each row gets at most one copy of
        // each nonnegative matching increment, whose sum is `minimum`.
        // Clipping one above that bound keeps all downhill paths intact.
        let unseen = minimum as u32 + 1;
        // A hop changes the grid index by at most one row. Include one
        // more hop for inspecting neighbors at the edge of the wave. The
        // margin fits: minimum <= couriers * horizon, so even multiplying
        // by width costs at most MAX_COURIERS * MAX_SLOTS.
        let margin = (minimum + 1) * grid.width();
        let mut origin = 0;
        let mut len = grid.cell_count();
        if margin < len {
            let cells = sources.iter().map(|&(_, cell)| cell);
            origin = cells.clone().min().unwrap().saturating_sub(margin);
            len = len.min(cells.max().unwrap() + margin + 1) - origin;
        }
        let mut price = vec![unseen; len];
        let mut downhill = vec![0; len];
        let mut sources = sources.into_iter().peekable();
        let mut order: Vec<u32> = Vec::with_capacity(len);
        let mut head = 0;
        loop {
            let ahead = order
                .get(head)
                .map_or(u32::MAX, |&cell| price[cell as usize]);
            if let Some((p, cell)) = sources.next_if(|&(p, _)| p <= ahead) {
                let cell = cell - origin;
                if p < price[cell] {
                    price[cell] = p;
                    order.push(cell as u32);
                }
                continue;
            }
            let Some(&cell) = order.get(head) else {
                break;
            };
            head += 1;
            // All cheaper cells are already settled, so record exits on
            // this visit rather than scanning the grid a second time.
            let cell = cell as usize;
            let mut mask = 0;
            let next_price = ahead + 1;
            grid.for_each_neighbor4(grid.point_from_index(origin + cell), |_, next| {
                let next = next - origin;
                if next_price < price[next] {
                    price[next] = next_price;
                    order.push(next as u32);
                } else if price[next] < ahead {
                    assert_eq!(price[next] + 1, ahead);
                    mask |= if next + 1 == cell {
                        1
                    } else if next == cell + 1 {
                        2
                    } else if next < cell {
                        4
                    } else {
                        8
                    };
                }
            });
            downhill[cell] = mask;
        }
        debug_assert!(order.is_sorted_by_key(|&cell| price[cell as usize]));
        // One hop decreases phi by at most one. If the total drop equals
        // the matching cost, every hop of a minimum schedule must drop one.
        let sum = |points: &[Point]| {
            points
                .iter()
                .map(|&p| {
                    let value = price[grid.index_of(p).unwrap() - origin];
                    assert_ne!(value, unseen);
                    i64::from(value)
                })
                .sum::<i64>()
        };
        assert_eq!(sum(starts) - sum(bays), minimum as i64);
        shift.origin = origin;
        shift.order = order;
        shift.downhill = downhill;
        Ok(shift)
    }

    /// Minimum total cardinal moves before applying deadlines or the horizon.
    #[must_use]
    pub const fn minimum_moves(&self) -> usize {
        self.minimum
    }

    /// Find a schedule with the fewest one-tick postponements.
    ///
    /// `due[j]` is the inclusive deadline for the final occupant of bay `j`,
    /// not its first visitor. A postponement allows exactly one extra tick
    /// without extending the horizon. Deadlines at or beyond the horizon
    /// (including `usize::MAX`) never require postponement.
    ///
    /// `Ok(None)` means no schedule using [`Self::minimum_moves`] fits even
    /// with all permitted extensions. The shift can be reused with different
    /// deadlines after any outcome.
    ///
    /// # Errors
    ///
    /// Returns [`BayDelayError::Invalid`] unless there is one deadline per bay.
    pub fn rescue(&self, due: &[usize]) -> Result<Option<BayRescue>, BayDelayError> {
        if due.len() != self.bays.len() {
            return Err(BayDelayError::Invalid);
        }
        if self.minimum == 0 {
            let paths = self
                .starts
                .iter()
                .enumerate()
                .map(|(i, &p)| MapfAgentPath::new(i.to_string(), vec![p; self.horizon + 1]))
                .collect();
            return Ok(Some(BayRescue {
                delayed: Vec::new(),
                plan: MapfPlan::new(paths),
                moves: 0,
            }));
        }
        // Each final occupant can move at most once per tick until close.
        // Distinct bays keep the sum within the cell-time limit.
        let available: usize = due
            .iter()
            .map(|date| self.horizon.min(date.saturating_add(1)))
            .sum();
        if available < self.minimum {
            return Ok(None);
        }
        let Some(mut network) = self.network(due) else {
            return Ok(None);
        };
        Ok(network.cheapest(self.starts.len()).map(|fees| {
            let answer = self.unpack(network, due);
            assert_eq!(answer.delayed.len(), fees);
            answer
        }))
    }

    fn index(&self, p: Point) -> usize {
        self.grid.index_of(p).unwrap() - self.origin
    }

    // Neighbors one unit lower in assignment potential, in `neighbors4` order.
    #[inline(always)]
    fn descend(&self, cell: usize, mut visit: impl FnMut(usize)) {
        let mask = self.downhill[cell];
        let width = self.grid.width();
        if mask & 1 != 0 {
            visit(cell - 1);
        }
        if mask & 2 != 0 {
            visit(cell + 1);
        }
        if mask & 4 != 0 {
            visit(cell - width);
        }
        if mask & 8 != 0 {
            visit(cell + width);
        }
    }

    // Ignoring other couriers, waits make feasible cell times contiguous.
    // Intersect forward reachability with the latest time a downhill route
    // can still reach a bay. An empty endpoint window rules out a full flow.
    fn windows(&self, due: &[usize]) -> Option<Vec<Window>> {
        let index = |p: &Point| self.index(*p);
        let mut windows = vec![Window::default(); self.downhill.len()];
        for (bay, &date) in self.bays.iter().zip(due) {
            let close = self.horizon.min(date.saturating_add(1)) as u32;
            windows[index(bay)] = Window {
                end: close + 1,
                kind: if date < self.horizon { close } else { FIXED },
                ..Window::default()
            };
        }
        for start in self.starts {
            windows[index(start)].open = 0;
        }
        for &cell in self.order.iter().rev() {
            let Window {
                open, end, kind, ..
            } = windows[cell as usize];
            let last = if kind == PASSAGE {
                self.horizon as u32
            } else {
                end - 1
            };
            if open < last {
                self.descend(cell as usize, |next| {
                    let next = &mut windows[next];
                    if next.kind == PASSAGE || open + 1 < next.end {
                        next.open = next.open.min(open + 1);
                    }
                });
            }
        }
        for &cell in &self.order {
            if windows[cell as usize].kind == PASSAGE {
                let mut end = 0;
                self.descend(cell as usize, |next| end = end.max(windows[next].end));
                windows[cell as usize].end = end.saturating_sub(1);
            }
        }
        let mut endpoints = self.starts.iter().chain(self.bays);
        endpoints
            .all(|p| {
                let window = &windows[index(p)];
                window.open < window.end
            })
            .then_some(windows)
    }

    fn network(&self, due: &[usize]) -> Option<Network> {
        let mut windows = self.windows(due)?;
        let mut next = FIRST_SLOT;
        let mut capacity = self.starts.len();
        for &cell in &self.order {
            let window = &mut windows[cell as usize];
            window.slot = next;
            let ticks = window.end.saturating_sub(window.open);
            next += ticks;
            capacity += (ticks * (1 + self.downhill[cell as usize].count_ones())) as usize;
        }
        let mut arcs = Vec::with_capacity(capacity);
        let mut slots = Vec::with_capacity(next as usize + 1);
        slots.push(Slot::new(0, DEAD));
        for &p in self.starts {
            let slot = windows[self.index(p)].slot;
            arcs.push(Arc::new(slot, 0));
        }
        slots.push(Slot::new(arcs.len(), DEAD));
        for &cell in &self.order {
            let Window {
                open, end, kind, ..
            } = windows[cell as usize];
            for t in open..end {
                let slot = slots.len() as u32;
                slots.push(Slot::new(arcs.len(), Arc::new(slot, 0)));
                if kind != PASSAGE && t + 1 == end {
                    // Full flow must use every bay's final slot. Only its
                    // final occupant can remain there after closing.
                    arcs.push(Arc::new(SINK, 0));
                    continue;
                }
                arcs.push(if t + 1 < end {
                    Arc::new(slot + 1, 0)
                } else {
                    DEAD
                });
                self.descend(cell as usize, |next| {
                    let next = &windows[next];
                    if t + 1 < next.end {
                        // Waiting across the original deadline is free. A new
                        // occupant on the extra tick consumes one delay.
                        let to = next.slot + (t + 1 - next.open);
                        arcs.push(Arc::new(to, i16::from(t + 1 == next.kind)));
                    } else if next.kind == PASSAGE {
                        arcs.push(DEAD);
                    }
                });
            }
        }
        slots.push(Slot::new(arcs.len(), DEAD));
        Some(Network {
            windows,
            slots,
            arcs,
        })
    }

    fn unpack(&self, mut net: Network, due: &[usize]) -> BayRescue {
        let mut rows = vec![Vec::new(); self.starts.len()];
        let mut delayed = Vec::new();
        let mut moves = 0;
        for (j, (&bay, &date)) in self.bays.iter().zip(due).enumerate() {
            let end = self.horizon.min(date.saturating_add(1));
            let mut row = vec![bay; self.horizon + 1];
            let mut u = self.index(bay);
            for t in (1..=end).rev() {
                // A used entrance has exactly one residual edge: back to
                // the preceding exit. The split edge has also been reversed.
                let window = &net.windows[u];
                let slot = window.slot + (t as u32 - window.open);
                // Consume each occupied cell-time once. After a bay closes
                // only its final hold exists; no other row has a slot there.
                let pred = std::mem::replace(&mut net.slots[slot as usize].entrance, DEAD).to();
                assert_ne!(pred, SOURCE);
                let left = |v: usize| {
                    let window = &net.windows[v];
                    let tick = t as u32 - 1;
                    (window.open..window.end).contains(&tick)
                        && window.slot + (tick - window.open) == pred
                };
                if left(u) {
                    row[t - 1] = row[t];
                } else {
                    let mut from = None;
                    self.grid.for_each_neighbor4(row[t], |point, v| {
                        let v = v.wrapping_sub(self.origin);
                        if v < net.windows.len() && left(v) {
                            from = Some((v, point));
                        }
                    });
                    (u, row[t - 1]) = from.unwrap();
                    moves += 1;
                }
            }
            // Only the last hop into the extra slot costs a postponement.
            if date < self.horizon && row[date] != bay {
                delayed.push(j);
            }
            let start = self.starts.iter().position(|&s| s == row[0]).unwrap();
            assert!(rows[start].is_empty());
            rows[start] = row;
        }
        // Each row traces waits or open neighbors to a distinct start. At
        // the lower bound all moves go downhill: no swaps or return visits.
        assert_eq!(moves, self.minimum);
        drop(net);
        let paths = rows
            .into_iter()
            .enumerate()
            .map(|(i, row)| MapfAgentPath::new(i.to_string(), row))
            .collect();
        BayRescue {
            delayed,
            plan: MapfPlan::new(paths),
            moves,
        }
    }
}

// Candidate ticks `open..end` and the first network slot for this cell.
#[derive(Clone)]
struct Window {
    open: u32,
    end: u32,
    slot: u32,
    // PASSAGE, FIXED, or the tick when entering this bay costs one delay.
    kind: u32,
}

const PASSAGE: u32 = u32::MAX;
const FIXED: u32 = 0;

impl Default for Window {
    fn default() -> Self {
        Self {
            open: u32::MAX,
            end: 0,
            slot: 0,
            kind: PASSAGE,
        }
    }
}

// Unit capacities: store only the available direction of each residual arc.
// The target is above two bits for the fee plus one.
#[derive(Clone, Copy)]
struct Arc(u32);

// Searches never re-enter the source. This placeholder for an infeasible
// hop preserves the arc order used to break ties between paths.
const DEAD: Arc = Arc::new(SOURCE, 0);

impl Arc {
    const fn new(to: u32, fee: i16) -> Self {
        Self(to << 2 | (fee + 1) as u32)
    }

    fn to(self) -> u32 {
        self.0 >> 2
    }

    fn fee(self) -> i16 {
        (self.0 & 3) as i16 - 1
    }
}

// One cell at one tick, split so that a single courier passes. An entrance has
// one arc: to its own exit while free, else back to the exit that filled it.
// Augmentation replaces one arc at each intermediate exit, preserving its
// list length. Only the source list shrinks. Prices are flow duals.
struct Slot {
    first: u32,
    entrance: Arc,
    enter_price: i16,
    exit_price: i16,
    // The exit and entrance from which this search reached each half, and the
    // number of slots on that path. Spent exits drop out of their layer.
    entered: u32,
    left: u32,
    depth: u32,
}

impl Slot {
    fn new(first: usize, entrance: Arc) -> Self {
        Self {
            first: first as u32,
            entrance,
            enter_price: 0,
            exit_price: 0,
            entered: NONE,
            left: NONE,
            depth: NONE,
        }
    }
}

// Slots begin with the source and the sink and end with a sentinel.
struct Network {
    windows: Vec<Window>,
    slots: Vec<Slot>,
    arcs: Vec<Arc>,
}

impl Network {
    fn exits(&self, slot: u32) -> std::ops::Range<usize> {
        let slot = slot as usize;
        self.slots[slot].first as usize..self.slots[slot + 1].first as usize
    }

    // Augment only along zero reduced-cost arcs. A reverse arc can cancel
    // an earlier postponement, so the choice of delayed bays is not final
    // until the flow fills every bay.
    fn cheapest(&mut self, count: usize) -> Option<usize> {
        let mut queue = Vec::with_capacity(self.slots.len());
        let mut cost = 0;
        let mut remaining = count;
        while remaining > 0 {
            let mut others = self.search(&mut queue);
            let bay = self.slots[SINK as usize].entered;
            if bay != NONE {
                let last = self.slots[bay as usize].depth;
                loop {
                    self.augment();
                    cost += self.slots[SINK as usize].enter_price as usize;
                    remaining -= 1;
                    if remaining == 0 || others == 0 || !self.next_path(last, &mut queue) {
                        break;
                    }
                    others -= 1;
                }
            } else {
                self.raise()?;
                // A full flow pays at most once per bay. Each remaining unit
                // has to pay at least the current source-to-sink price gap.
                if cost + remaining * self.slots[SINK as usize].enter_price as usize > count {
                    return None;
                }
            }
        }
        Some(cost)
    }

    // Breadth first over tight arcs. Exits lead only to entrances and every
    // entrance to one exit, so queueing just the exits keeps the visit order.
    // Returns how many more bays close in the layer that reached the sink.
    fn search(&mut self, queue: &mut Vec<u32>) -> usize {
        for slot in &mut self.slots {
            slot.entered = NONE;
            slot.left = NONE;
            slot.depth = NONE;
        }
        let source = &mut self.slots[SOURCE as usize];
        (source.entered, source.left, source.depth) = (SOURCE, SOURCE, 0);
        queue.clear();
        queue.push(SOURCE);
        let mut i = 0;
        while i < queue.len() && self.slots[SINK as usize].entered == NONE {
            let u = queue[i];
            i += 1;
            let Slot {
                exit_price: price,
                depth,
                ..
            } = self.slots[u as usize];
            for &arc in &self.arcs[self.exits(u)] {
                let next = &mut self.slots[arc.to() as usize];
                if next.entered == NONE && price + arc.fee() == next.enter_price {
                    next.entered = u;
                    let (back, price) = (next.entrance, next.enter_price);
                    let exit = &mut self.slots[back.to() as usize];
                    if exit.left == NONE && price + back.fee() == exit.exit_price {
                        exit.left = arc.to();
                        exit.depth = depth + 1;
                        queue.push(back.to());
                    }
                }
            }
        }
        let depth = self.slots[queue[i - 1] as usize].depth;
        let price = self.slots[SINK as usize].enter_price;
        queue[i..]
            .iter()
            .map(|&u| &self.slots[u as usize])
            .take_while(|slot| slot.depth == depth)
            .filter(|slot| self.arcs[slot.first as usize].to() == SINK && slot.exit_price == price)
            .count()
    }

    // Another search would return the first path in arc order among the shortest
    // ones. While their length stays the same, they cross the layers of the last
    // search, so walk those in arc order and drop every exit that fails.
    fn next_path(&mut self, last: u32, path: &mut Vec<u32>) -> bool {
        let sink_price = self.slots[SINK as usize].enter_price;
        path.clear();
        path.push(SOURCE);
        while let Some(&u) = path.last() {
            let Slot { exit_price, .. } = self.slots[u as usize];
            let depth = path.len() as u32 - 1;
            let mut found = false;
            for &arc in &self.arcs[self.exits(u)] {
                if depth == last {
                    if arc.to() == SINK && exit_price == sink_price {
                        self.slots[SINK as usize].entered = u;
                        return true;
                    }
                    continue;
                }
                let next = &self.slots[arc.to() as usize];
                if exit_price + arc.fee() != next.enter_price {
                    continue;
                }
                let (back, price) = (next.entrance, next.enter_price);
                let exit = &mut self.slots[back.to() as usize];
                if exit.depth == depth + 1 && price + back.fee() == exit.exit_price {
                    exit.left = arc.to();
                    self.slots[arc.to() as usize].entered = u;
                    path.push(back.to());
                    found = true;
                    break;
                }
            }
            if !found {
                self.slots[u as usize].depth = NONE;
                path.pop();
            }
        }
        false
    }

    fn augment(&mut self) {
        let mut v = SINK;
        loop {
            let u = self.slots[v as usize].entered;
            let list = self.exits(u);
            let last = list.end - 1;
            let index = list.start
                + self.arcs[list]
                    .iter()
                    .position(|arc| arc.to() == v)
                    .unwrap();
            let fee = self.arcs[index].fee();
            self.arcs[index] = self.arcs[last];
            self.slots[v as usize].entrance = Arc::new(u, -fee);
            if u == SOURCE {
                // The sink has no list, so the source can give up its last arc.
                self.slots[SINK as usize].first -= 1;
                return;
            }
            v = self.slots[u as usize].left;
            self.slots[u as usize].depth = NONE;
            let fee = self.slots[v as usize].entrance.fee();
            self.arcs[last] = Arc::new(v, -fee);
        }
    }

    // Raising unreached potentials by the minimum slack makes at least one
    // crossing arc tight without introducing negative reduced costs. No
    // crossing arc means the remaining flow cannot reach the sink.
    fn raise(&mut self) -> Option<()> {
        let mut delta = i16::MAX;
        for (u, slot) in self.slots.iter().enumerate() {
            if slot.left != NONE {
                for arc in &self.arcs[self.exits(u as u32)] {
                    let next = &self.slots[arc.to() as usize];
                    if next.entered == NONE {
                        delta = delta.min(slot.exit_price + arc.fee() - next.enter_price);
                    }
                }
            }
            if slot.entered != NONE {
                let exit = &self.slots[slot.entrance.to() as usize];
                if exit.left == NONE {
                    delta = delta.min(slot.enter_price + slot.entrance.fee() - exit.exit_price);
                }
            }
        }
        if delta == i16::MAX {
            return None;
        }
        for slot in &mut self.slots {
            if slot.entered == NONE {
                slot.enter_price += delta;
            }
            if slot.left == NONE {
                slot.exit_price += delta;
            }
        }
        Some(())
    }
}
