//! A minimum-sum pair of posted routes surviving any one designated door outage.
//! Only doors have unit capacity. Without a cap, a second unit of flow may
//! cancel parts of the first. With a cap, split on doors the walks share.

mod capped;

use super::UNSEEN;
use crate::{Grid, GridSearchError, Point, SearchRequest, search::validate_request};
use std::{
    cmp::Reverse,
    collections::{BinaryHeap, TryReserveError, VecDeque},
    ops::{Add, Sub},
};

/// Two owned alternatives with minimum combined fare for one possible door closure.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BackupRoutes {
    /// Four-way walks including both endpoints. Neither route has priority.
    pub routes: [Vec<Point>; 2],
    /// Entry cost of each corresponding walk, even above `usize::MAX`.
    pub fares: [u128; 2],
    /// Sum of the two fares, counting shared arrivals on both routes.
    pub total: u128,
}

/// Why a [`BackupRoutes`] query could not answer. Door offsets are zero-based.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum BackupRoutesError {
    /// The start or goal is blocked or outside the grid.
    #[error(transparent)]
    Endpoint(GridSearchError),
    /// This door lies outside the grid.
    #[error("door outside the grid at offset {0}")]
    InvalidDoor(usize),
    /// This door is the start or goal.
    #[error("door on trip endpoint at offset {0}")]
    EndpointDoor(usize),
    /// This door is already blocked.
    #[error("blocked door at offset {0}")]
    UnavailableDoor(usize),
    /// This door already appeared earlier in the list.
    #[error("duplicate door at offset {0}")]
    DuplicateDoor(usize),
    /// [`BackupRoutes::find_capped`] needs more nodes to certify an answer.
    #[error("backup route search exhausted its node allowance")]
    NodeLimit,
    /// Working or output storage could not be reserved.
    #[error("could not reserve space for backup routes")]
    Capacity,
}

impl From<TryReserveError> for BackupRoutesError {
    fn from(_: TryReserveError) -> Self {
        Self::Capacity
    }
}

fn filled<T: Copy>(len: usize, value: T) -> Result<Vec<T>, BackupRoutesError> {
    let mut buf = Vec::new();
    buf.try_reserve_exact(len)?;
    buf.resize(len, value);
    Ok(buf)
}

const LEFT: u8 = 1;
const RIGHT: u8 = 2;
const UP: u8 = 3;
const DOWN: u8 = 4;

fn follow(from: usize, dir: u8, width: usize) -> usize {
    match dir {
        LEFT => from - 1,
        RIGHT => from + 1,
        UP => from - width,
        DOWN => from + width,
        _ => unreachable!("missing flow edge"),
    }
}

// Two three-bit arrows (zero means absent) and a door bit share each cell.
#[derive(Clone, Copy)]
struct Flow(u8);

impl Flow {
    const DOOR: Self = Self(1 << 6);
    fn marked(self) -> bool {
        self.0 & Self::DOOR.0 != 0
    }
    fn first(self) -> u8 {
        self.0 & 7
    }
    fn second(self) -> u8 {
        (self.0 >> 3) & 7
    }
    fn set_first(&mut self, step: u8) {
        self.0 = (self.0 & !7) | step;
    }
    fn set_second(&mut self, step: u8) {
        self.0 = (self.0 & !(7 << 3)) | (step << 3);
    }
}

// The same bound covers prices and cell indices, so the compact versions
// can order both together in one integer, price first and then cell index.
trait Price: Copy + Ord + Add<Output = Self> + Sub<Output = Self> + Into<u128> {
    type Key: Ord;
    const UNSEEN: Self;
    fn new(value: usize) -> Self;
    fn key(self, cell: usize) -> Self::Key;
    fn read(key: Self::Key) -> (Self, usize);
}

impl Price for u16 {
    type Key = u32;
    const UNSEEN: Self = Self::MAX;
    fn new(value: usize) -> Self {
        value as u16
    }
    fn key(self, cell: usize) -> u32 {
        (u32::from(self) << 16) | cell as u32
    }
    fn read(key: u32) -> (Self, usize) {
        ((key >> 16) as u16, key as u16 as usize)
    }
}

impl Price for u32 {
    type Key = u64;
    const UNSEEN: Self = Self::MAX;
    fn new(value: usize) -> Self {
        value as u32
    }
    fn key(self, cell: usize) -> u64 {
        (u64::from(self) << 32) | cell as u64
    }
    fn read(key: u64) -> (Self, usize) {
        ((key >> 32) as u32, key as u32 as usize)
    }
}

// One price covers at most n usize tolls. Grid already owns n of them,
// so twice the pointer width leaves room for an unreached sentinel too.
#[cfg(target_pointer_width = "32")]
type Wide = u64;
#[cfg(not(target_pointer_width = "32"))]
type Wide = u128;

impl Price for Wide {
    type Key = (Self, usize);
    const UNSEEN: Self = Self::MAX;
    fn new(value: usize) -> Self {
        value as Self
    }
    fn key(self, cell: usize) -> Self::Key {
        (self, cell)
    }
    fn read(key: Self::Key) -> (Self, usize) {
        key
    }
}

impl BackupRoutes {
    fn validate(
        grid: &Grid,
        start: Point,
        goal: Point,
        doors: &[Point],
    ) -> Result<(usize, usize, Vec<Flow>), BackupRoutesError> {
        validate_request(grid, SearchRequest::new(start, goal))
            .map_err(BackupRoutesError::Endpoint)?;
        let s = grid.index_of(start).expect("validated start");
        let t = grid.index_of(goal).expect("validated goal");
        let mut out = filled(grid.cell_count(), Flow(0))?;
        for (i, &door) in doors.iter().enumerate() {
            let cell = grid
                .index_of(door)
                .ok_or(BackupRoutesError::InvalidDoor(i))?;
            if cell == s || cell == t {
                return Err(BackupRoutesError::EndpointDoor(i));
            }
            if !grid.is_walkable(door) {
                return Err(BackupRoutesError::UnavailableDoor(i));
            }
            if out[cell].marked() {
                return Err(BackupRoutesError::DuplicateDoor(i));
            }
            out[cell] = Flow::DOOR;
        }
        Ok((s, t, out))
    }

    /// Plans both routes before any one listed door fails. Pick a surviving
    /// route after the failure. Only listed doors are exclusive: ordinary
    /// cells and even an entire door-free route can be shared. Each walk pays
    /// for every entered cell except its start. Staying put costs zero twice.
    ///
    /// `Ok(None)` proves no pair exists, including when there is no walk.
    /// Ties and route order are unspecified. Use [`Self::find_capped`] to
    /// limit each fare. Neither query guarantees simultaneous traffic or
    /// protection against two failures.
    /// Rerun after editing the map, endpoints or list.
    ///
    /// # Errors
    /// Checks start then goal, then each door in order, even on disconnected
    /// or stationary trips. Doors must be distinct, open, in bounds and off
    /// both endpoints. An empty list is valid. Invalid input or a failed
    /// reservation returns a [`BackupRoutesError`] without partial results.
    pub fn find(
        grid: &Grid,
        start: Point,
        goal: Point,
        doors: &[Point],
    ) -> Result<Option<Self>, BackupRoutesError> {
        let (s, t, mut out) = Self::validate(grid, start, goal, doors)?;
        let n = grid.cell_count();

        if (grid.is_unit_cost() && grid.is_all_open()) || s == t {
            return Self::open(grid, start, goal, &out);
        }

        // A settled residual chain is simple. Adding the potential back to
        // its price gives the original cost: reversals refund an arrival,
        // folded doors cost zero. Even the next offer pays at most n tolls.
        let ceiling = if grid.is_unit_cost() {
            1
        } else {
            grid.max_assigned_cost()
        };
        let mut bound = n as u128 * ceiling as u128;
        if bound >= u32::MAX as u128 && n < u32::MAX as usize {
            // A past edit or an isolated expensive cell can inflate the bound.
            // A simple chain pays each arrival at most once, plus one offer.
            // Charge one per wall so this still bounds every cell index.
            bound = 0;
            for i in 0..n {
                bound += 2 * grid.traversal_cost_at_index(i).unwrap_or(1) as u128;
                if bound >= u32::MAX as u128 {
                    break;
                }
            }
        }
        let plan = if bound < u16::MAX as u128 {
            Self::plan::<u16>(grid, s, t, &mut out)
        } else if bound < u32::MAX as u128 {
            Self::plan::<u32>(grid, s, t, &mut out)
        } else {
            Self::plan::<Wide>(grid, s, t, &mut out)
        };
        let Some((total, constrained)) = plan? else {
            return Ok(None);
        };

        // Positive tolls exclude cycles. Consume the first arrow before
        // the second at shared floor. With no used door, copy the first card.
        let mut take = || -> Result<_, BackupRoutesError> {
            let mut route = Self::card(start, goal)?;
            let mut fare = 0;
            let mut at = s;
            loop {
                route.try_reserve(1)?;
                route.push(grid.point_from_index(at));
                if at == t {
                    return Ok((route, fare));
                }
                let cell = out[at];
                let next = if cell.first() != 0 {
                    out[at].set_first(0);
                    cell.first()
                } else {
                    cell.second()
                };
                at = follow(at, next, grid.width());
                fare += grid.traversal_costs()[at] as u128;
            }
        };
        let (first, a) = take()?;
        if !constrained {
            return Self::duplicate(first, a).map(Some);
        }
        let (second, b) = take()?;
        debug_assert_eq!(a + b, total);
        Ok(Some(Self {
            routes: [first, second],
            fares: [a, b],
            total,
        }))
    }

    fn open(
        grid: &Grid,
        start: Point,
        goal: Point,
        out: &[Flow],
    ) -> Result<Option<Self>, BackupRoutesError> {
        // In reverse, the lowest-index Manhattan predecessor is up, then
        // horizontal, then down. The forward walk follows the same priority.
        let mut route = Self::card(start, goal)?;
        let mut p = start;
        loop {
            route.push(p);
            if p.y > goal.y {
                p.y -= 1;
            } else if p.x > goal.x {
                p.x -= 1;
            } else if p.x < goal.x {
                p.x += 1;
            } else if p.y < goal.y {
                p.y += 1;
            } else {
                break;
            }
        }
        let door = |p: Point| out[p.y * grid.width() + p.x].marked();
        let fare = (route.len() - 1) as u128;
        let mut pair = Self::duplicate(route, fare)?;
        let [first, second] = &mut pair.routes;
        let Some(lo) = first.iter().position(|&p| door(p)) else {
            return Ok(Some(pair));
        };
        if start.x == goal.x || start.y == goal.y {
            // A straight walk needs two extra steps around any door.
            // The lower-index parallel lane wins. It first receives
            // the start's offer or the last one before the door,
            // depending on which lane the heap expands first.
            let beside = |mut p: Point| {
                let lane = if start.x == goal.x {
                    &mut p.x
                } else {
                    &mut p.y
                };
                *lane = if *lane == 0 { 1 } else { *lane - 1 };
                p
            };
            let Some(side) = grid.index_of(beside(start)) else {
                return Ok(None);
            };
            let at = if side < grid.index_of(first[1]).unwrap() {
                0
            } else {
                lo - 1
            };
            second.try_reserve(2)?;
            second.insert(at, first[at]);
            for p in &mut second[at + 1..] {
                *p = beside(*p);
            }
            second.push(goal);
            pair.fares[1] += 2;
            pair.total += 2;
        } else {
            // The first walk hugs the upper edge. In an open rectangle
            // a shortest backup can always pass inside that corner.
            // Row-major priority keeps the longest legal prefix and
            // rejoins as soon as the rest of the upper walk is clear.
            let hi = first.iter().rposition(|&p| door(p)).unwrap();
            let bend = if start.y < goal.y {
                start.x.abs_diff(goal.x)
            } else {
                start.y - goal.y
            };
            let right = first[bend].x == start.x.min(goal.x);
            for p in &mut second[lo.min(bend)..=hi.max(bend)] {
                p.y += 1;
                p.x = if right { p.x + 1 } else { p.x - 1 };
            }
        }
        Ok(Some(pair))
    }

    fn card(start: Point, goal: Point) -> Result<Vec<Point>, BackupRoutesError> {
        // Skip the early growth steps without changing the final capacity.
        let points = start.x.abs_diff(goal.x) + start.y.abs_diff(goal.y) + 1;
        let mut route = Vec::new();
        route.try_reserve(points.next_power_of_two())?;
        Ok(route)
    }

    fn duplicate(first: Vec<Point>, fare: u128) -> Result<Self, BackupRoutesError> {
        let mut second = Vec::new();
        second.try_reserve_exact(first.capacity())?;
        second.extend_from_slice(&first);
        Ok(Self {
            routes: [first, second],
            fares: [fare; 2],
            total: 2 * fare,
        })
    }

    fn plan<C: Price>(
        grid: &Grid,
        s: usize,
        t: usize,
        out: &mut [Flow],
    ) -> Result<Option<(u128, bool)>, BackupRoutesError> {
        let n = grid.cell_count();
        let unseen = C::UNSEEN;
        let cost = C::new;
        let toll = |i: usize| {
            if grid.is_unit_cost() {
                cost(1)
            } else {
                cost(grid.traversal_costs()[i])
            }
        };

        // First offer suffices: every predecessor pays the same entry toll.
        // Grid already owns n usize tolls, so even (2n+2)*usize::MAX fits u128
        // on 32/64-bit. Never encode an unreached price as usize::MAX.
        let mut price = filled(n, unseen)?;
        let mut heap = BinaryHeap::new();
        price[s] = cost(0);
        let mut u = s;
        if grid.is_unit_cost() {
            // On discovery of t every distance strictly below its price is
            // known. The residual search clamps everything else to that price.
            let mut queue = VecDeque::new();
            while price[t] == unseen {
                queue.try_reserve(4)?;
                let next_price = price[u] + cost(1);
                grid.for_each_neighbor4(grid.point_from_index(u), |_, v| {
                    if price[v] == unseen {
                        price[v] = next_price;
                        queue.push_back(v);
                    }
                });
                let Some(next) = queue.pop_front() else {
                    return Ok(None);
                };
                u = next;
            }
            u = t;
        }
        while u != t {
            heap.try_reserve(4)?;
            grid.for_each_neighbor4(grid.point_from_index(u), |_, v| {
                if price[v] == unseen {
                    price[v] = price[u] + toll(v);
                    heap.push(Reverse(price[v].key(v)));
                }
            });
            let Some(Reverse(key)) = heap.pop() else {
                return Ok(None);
            };
            u = C::read(key).1;
        }

        let width = grid.width();
        let arrow = |from: usize, to: usize| {
            if to == UNSEEN {
                0
            } else if from + width == to {
                DOWN
            } else if to + width == from {
                UP
            } else if from < to {
                RIGHT
            } else {
                LEFT
            }
        };
        let mut constrained = false;
        while u != s {
            constrained |= out[u].marked();
            // The first heap offer comes from the lowest-index tight parent.
            let mut prev = UNSEEN;
            let wanted = price[u] - toll(u);
            grid.for_each_neighbor4(grid.point_from_index(u), |_, v| {
                if price[v] == wanted {
                    prev = prev.min(v);
                }
            });
            // The second slot is free until augmentation: keep the reverse
            // arrow here, then replace it wherever a second walk leaves.
            out[u].set_second(arrow(u, prev));
            out[prev].set_first(arrow(prev, u));
            u = prev;
        }
        let mut total = 2 * price[t].into();
        if constrained {
            // Subtract the first walk from any feasible pair. The difference
            // is a residual s-to-t walk plus cycles. Nonnegative reduced costs
            // let us discard those cycles, so a cheapest augmentation is optimal.
            // Stop-at-goal potentials min(distance, distance[t]) keep all forward
            // costs nonnegative. Used edges are tight; their reversals cost zero.
            let limit = price[t];
            for d in &mut price {
                *d = (*d).min(limit);
            }
            heap.clear();
            // A backlink either cancels an edge directly, or records the
            // return direction from the cell entered (possibly a folded door).
            const UNDO: u8 = 0;
            const FOLD: u8 = 1 << 3;
            let mut extra = filled(n, unseen)?;
            let mut back = filled(n, UNDO)?;
            let zero = cost(0);
            let (mut low, mut high) = (n, 0);
            // Each backward hop can force a rescan of one row, or two on
            // a fold. Limit that to eight words per row; otherwise use the heap.
            // On tiny grids the extra allocation costs more than the heap work.
            let words = if n > 64 && width <= 8 * 64 {
                n.div_ceil(64)
            } else {
                0
            };
            let mut active = filled(words, 0u64)?;
            let mut first = active.len();
            extra[s] = zero;
            while u != t {
                let paid = extra[u];
                let free = paid == zero && words != 0;
                if !free {
                    heap.try_reserve(5)?;
                }
                let mut offer = |next: usize, via: u8, cost: C| {
                    if cost < extra[next] {
                        extra[next] = cost;
                        back[next] = via;
                        if !free {
                            heap.push(Reverse(cost.key(next)));
                        } else if cost == zero {
                            active[next / 64] |= 1 << (next % 64);
                            first = first.min(next / 64);
                        } else {
                            low = low.min(next);
                            high = high.max(next);
                        }
                    }
                };
                if u != s && out[u].first() != 0 {
                    offer(follow(u, out[u].second(), width), UNDO, paid);
                }
                let arrival = paid + price[u];
                grid.for_each_neighbor4(grid.point_from_index(u), |_, v| {
                    // At a saturated split door v, the in-side has exactly one
                    // exit: undo its previous arrival. Fold that zero-reduced-cost
                    // step into this offer, but remember the actual cell entered.
                    let cost = arrival + toll(v) - price[v];
                    let dir = arrow(v, u);
                    if out[v].marked() && out[v].first() != 0 {
                        offer(follow(v, out[v].second(), width), FOLD | dir, cost);
                    } else {
                        offer(v, dir, cost);
                    }
                });
                // Only enqueue positive offers if the zero-cost frontier
                // empties before reaching the goal. Keep the best per cell.
                if free {
                    while first < active.len() && active[first] == 0 {
                        first += 1;
                    }
                    if first < active.len() {
                        u = first * 64 + active[first].trailing_zeros() as usize;
                        active[first] &= active[first] - 1;
                        continue;
                    }
                    for (v, &due) in extra.iter().enumerate().take(high + 1).skip(low) {
                        if due != zero && due != unseen {
                            heap.try_reserve(1)?;
                            heap.push(Reverse(due.key(v)));
                        }
                    }
                }
                loop {
                    let Some(Reverse(key)) = heap.pop() else {
                        return Ok(None);
                    };
                    let (cost, next) = C::read(key);
                    if cost == extra[next] {
                        u = next;
                        break;
                    }
                }
            }
            total += extra[t].into();
            while u != s {
                // The still-intact first arrow identifies the cancelled edge.
                let (prev, entered) = match back[u] {
                    UNDO => (follow(u, out[u].first(), width), UNSEEN),
                    dir if dir & FOLD != 0 => {
                        let door = follow(u, out[u].first(), width);
                        (follow(door, dir & !FOLD, width), door)
                    }
                    dir => (follow(u, dir, width), u),
                };
                if entered != u {
                    out[u].set_first(0);
                }
                out[prev].set_second(arrow(prev, entered));
                u = prev;
            }
        }
        Ok(Some((total, constrained)))
    }
}

#[cfg(test)]
mod tests;
