//! Minimal one- and two-door cuts across all cheapest four-way routes.
//!
//! The sweep constructs two witness paths that share only mandatory cells.
//! A minimal pair needs one exclusive door from each path. Links between
//! the paths bound the range of possible partners for each door.

use std::{
    cmp::Reverse,
    collections::{BinaryHeap, TryReserveError},
    ops::{Add, Sub},
};

use crate::{Cell, Grid, GridSearchError, Point, SearchRequest, search::validate_request};

/// All minimal closures of one or two listed doors that eliminate every
/// cheapest route. Each closure is independent, relative to the original grid.
#[derive(Debug, PartialEq, Eq)]
pub struct DoorCuts {
    /// Original minimum entry cost, even when it exceeds `usize::MAX`.
    pub price: u128,
    /// Zero-based offsets into `doors`, in increasing order, that suffice alone.
    pub singles: Vec<usize>,
    /// Pairs of offsets `[i, j]` with `i < j`. Neither suffices alone.
    /// Each pair appears once, in travel order along the first witness
    /// path and then the second, not sorted by offset.
    pub pairs: Vec<[usize; 2]>,
}

/// Why [`DoorCuts::find`] could not return a complete answer.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum DoorCutsError {
    /// The start or goal is outside the grid or blocked.
    #[error(transparent)]
    Endpoint(GridSearchError),
    /// Offset of a blocked, out-of-bounds or endpoint door.
    #[error("invalid door at offset {0}")]
    InvalidDoor(usize),
    /// Offset of the repeated occurrence.
    #[error("duplicate door at offset {0}")]
    DuplicateDoor(usize),
    /// More than `pair_limit` pairs would be needed.
    #[error("door pairs exceed the output limit")]
    PairLimit,
    /// Could not reserve working storage or output space.
    #[error("could not reserve space for door cuts")]
    Capacity,
}

impl From<TryReserveError> for DoorCutsError {
    fn from(_: TryReserveError) -> Self {
        Self::Capacity
    }
}

fn filled<T: Copy>(n: usize, value: T) -> Result<Vec<T>, DoorCutsError> {
    let mut out = Vec::new();
    out.try_reserve_exact(n)?;
    out.resize(n, value);
    Ok(out)
}

// MAX is reserved for a missing price, cell, door or path position.
trait Word: Copy + Ord + Add<Output = Self> + Sub<Output = Self> {
    const MAX: Self;
    fn pack(value: usize) -> Self;
    fn get(self) -> usize;
}

macro_rules! words {
    ($($word:ty),*) => {$(
        impl Word for $word {
            const MAX: Self = Self::MAX;
            fn pack(value: usize) -> Self {
                value as Self
            }
            fn get(self) -> usize {
                self as usize
            }
        }
    )*};
}
words!(u32, usize, u128);

impl DoorCuts {
    /// Finds the minimal closures that raise the price or disconnect the trip.
    /// Four-way movement pays each entered cell, excluding the start. This considers
    /// all cheapest routes, without selecting one tie or pricing replacements.
    /// `Ok(None)` means the original trip was disconnected. A stationary trip
    /// costs zero and has no cuts. Rerun after changing cells, costs, endpoints
    /// or the order or contents of `doors`.
    ///
    /// # Errors
    /// Checks start then goal, then each door in order. Doors must be distinct,
    /// open, in bounds and different from both endpoints, even for a disconnected
    /// trip. `pair_limit` caps only the number of returned pairs, not singles,
    /// time or working memory. A limit of zero succeeds only if there are no
    /// pairs. Exceeding the limit or failing a reservation returns a
    /// [`DoorCutsError`] without partial results.
    pub fn find(
        grid: &Grid,
        start: Point,
        goal: Point,
        doors: &[Point],
        pair_limit: usize,
    ) -> Result<Option<Self>, DoorCutsError> {
        validate_request(grid, SearchRequest::new(start, goal)).map_err(DoorCutsError::Endpoint)?;
        // No offer exceeds a toll per cell, and no estimate adds more than a
        // step per cell. Even maximum tolls fit in u128.
        let top = (grid.max_assigned_cost() as u128 + 1) * grid.cell_count() as u128;
        if top < u32::MAX.into() {
            sweep::<u32, u32>(grid, start, goal, doors, pair_limit)
        } else {
            sweep::<u128, usize>(grid, start, goal, doors, pair_limit)
        }
    }
}

fn sweep<P: Word + Into<u128>, I: Word>(
    grid: &Grid,
    start: Point,
    goal: Point,
    doors: &[Point],
    pair_limit: usize,
) -> Result<Option<DoorCuts>, DoorCutsError> {
    // On an open unit grid the price is Manhattan distance. With doors to
    // check, aligned endpoints also give a unique cheapest path.
    let direct = start == goal
        || (grid.is_all_open()
            && grid.is_unit_cost()
            && (doors.is_empty() || start.x == goal.x || start.y == goal.y));
    let need_ids = !direct || doors.len() > 1;
    let mut id = filled(if need_ids { grid.cell_count() } else { 0 }, I::MAX)?;
    for (i, &p) in doors.iter().enumerate() {
        if p == start || p == goal || !grid.is_walkable(p) {
            return Err(DoorCutsError::InvalidDoor(i));
        }
        if need_ids {
            let slot = &mut id[grid.index_of(p).unwrap()];
            if *slot != I::MAX {
                return Err(DoorCutsError::DuplicateDoor(i));
            }
            *slot = I::pack(i);
        }
    }
    if !grid.is_reachable(start, goal) {
        return Ok(None);
    }

    let distance = start.x.abs_diff(goal.x) + start.y.abs_diff(goal.y);
    let mut cuts = DoorCuts {
        price: distance as u128,
        singles: Vec::new(),
        pairs: Vec::new(),
    };
    if direct {
        let x = start.x.min(goal.x)..=start.x.max(goal.x);
        let y = start.y.min(goal.y)..=start.y.max(goal.y);
        for (i, p) in doors.iter().enumerate() {
            if x.contains(&p.x) && y.contains(&p.y) {
                push(&mut cuts.singles, i)?;
            }
        }
        return Ok(Some(cuts));
    }

    let mut stack = Vec::new();
    stack.try_reserve(grid.width() + grid.height())?;
    let price = if grid.is_unit_cost() {
        flood::<P, I, true>(grid, start, goal, &mut stack)?
    } else {
        flood::<P, I, false>(grid, start, goal, &mut stack)?
    };
    stack.clear();
    let s = grid.index_of(start).unwrap();
    let t = grid.index_of(goal).unwrap();
    if price[t] == P::MAX {
        return Ok(None);
    }
    cuts.price = price[t].into();

    // A door-free cheapest path rules out every cut. Failure to find one
    // greedily does not prove that a cut exists.
    let mut free = Some(t);
    while let Some(v) = free {
        if v == s {
            return Ok(Some(cuts));
        }
        let p = grid.point_from_index(v);
        let tall = p.y.abs_diff(start.y) > p.x.abs_diff(start.x);
        free = None;
        before(grid, &price, v, |u, way| {
            if id[u] == I::MAX && (free.is_none() || tall == matches!(way, 1 | 8)) {
                free = Some(u);
            }
        });
        // At the Manhattan bound every cheapest route starts toward the goal.
        // If both first steps are doors leading directly to this door-free
        // suffix, the two doors together are the only minimal cut.
        if free.is_none()
            && price[v] == P::pack(2)
            && p.x != start.x
            && p.y != start.y
            && price[t] == P::pack(distance)
        {
            let a = grid.index_of(Point::new(p.x, start.y)).unwrap();
            let b = grid.index_of(Point::new(start.x, p.y)).unwrap();
            if price[a] == P::pack(1) && price[b] == P::pack(1) {
                if pair_limit == 0 {
                    return Err(DoorCutsError::PairLimit);
                }
                let (i, j) = (id[a].get(), id[b].get());
                cuts.pairs.try_reserve_exact(1)?;
                cuts.pairs.push([i.min(j), i.max(j)]);
                return Ok(Some(cuts));
            }
        }
    }
    let mut spine = Vec::new();
    spine.try_reserve(grid.width() + grid.height())?;
    let mut v = t;
    while v != s {
        push(&mut spine, I::pack(v))?;
        let mut next = None;
        before(grid, &price, v, |u, _| {
            next.get_or_insert(u);
        });
        v = next.unwrap();
    }
    push(&mut spine, I::pack(s))?;
    spine.reverse();

    // Rank zero means the door is absent from that witness. The extra slot
    // at `doors.len()` represents the start when computing prefix links.
    let mut lanes = [Vec::new(), Vec::new()];
    let mut rank = filled(doors.len() + 1, [I::pack(0); 2])?;
    let mut trip = Trip::new(grid, id, doors.len())?;
    trip.witnesses(&price, &spine, &mut stack, |i, side| {
        push(&mut lanes[side], i)?;
        rank[i][side] = I::pack(lanes[side].len());
        Ok(())
    })?;
    drop(price);
    let both = |[a, b]: [I; 2]| a.min(b) != I::pack(0);
    for (i, &at) in rank.iter().enumerate() {
        if both(at) {
            push(&mut cuts.singles, i)?;
        }
    }
    for lane in &mut lanes {
        lane.retain(|&i| !both(rank[i]));
        if lane.is_empty() {
            return Ok(Some(cuts));
        }
    }

    // A minimal pair must hit both witnesses, one exclusive door each.
    // Compress the rest into links to the next such door (or the goal).
    // An avoiding path must cross from either strict prefix to either
    // strict suffix in a single link, which also suffices by splicing.
    // Prefix maxima make both partner-window boundaries monotone.
    let cell = |i: usize| grid.index_of(doors[i]).unwrap();
    for v in lanes.iter().flatten().map(|&i| cell(i)).chain([s]) {
        trip.arcs[v] |= SIDES[0] | SIDES[1];
    }
    let mut links = filled(rank.len(), [I::pack(0); 2])?;
    let mut spread = |v: usize, seen: u8, far: [I; 2]| {
        push(&mut stack, I::pack(v))?;
        trip.walk_back(&mut stack, seen, |i| {
            if let Some(best) = links.get_mut(i) {
                *best = [best[0].max(far[0]), best[1].max(far[1])];
            }
        })
    };
    // Farthest first, so every cell only passes on the first link it finds.
    spread(t, SIDES[0] | SIDES[1], [I::MAX; 2])?;
    for (side, lane) in lanes.iter().enumerate() {
        for &i in lane.iter().rev() {
            spread(cell(i), SIDES[side], rank[i])?;
        }
    }
    let mut rows = [Vec::new(), Vec::new()];
    for (side, lane) in lanes.iter().enumerate() {
        rows[side].try_reserve_exact(lane.len())?;
        let mut prefix = links[doors.len()];
        for &i in lane {
            let own = rank[i][side];
            // A link jumping strictly over this door on its own witness
            // rules it out. A cross-link imposes a lower bound on its mate.
            if prefix[side] <= own {
                rows[side].push(Gate {
                    id: i,
                    rank: own,
                    other: prefix[1 - side],
                });
            }
            prefix = [prefix[0].max(links[i][0]), prefix[1].max(links[i][1])];
        }
    }
    // Pair output can be quadratic even though the sweep tables are linear.
    drop((trip, links));
    let [left, right] = rows;
    // Check the complete count against the cap before allocating pair output.
    let mut windows = Vec::new();
    windows.try_reserve_exact(left.len())?;
    let (mut lo, mut hi, mut total) = (0, 0, 0);
    for a in &left {
        while lo < right.len() && right[lo].rank < a.other {
            lo += 1;
        }
        while hi < right.len() && right[hi].other <= a.rank {
            hi += 1;
        }
        let count = hi.saturating_sub(lo);
        if count > pair_limit - total {
            return Err(DoorCutsError::PairLimit);
        }
        total += count;
        windows.push(lo..lo + count);
    }
    cuts.pairs.try_reserve_exact(total)?;
    for (a, window) in left.iter().zip(windows) {
        let row = right[window].iter();
        cuts.pairs
            .extend(row.map(|b| [a.id.min(b.id), a.id.max(b.id)]));
    }
    Ok(Some(cuts))
}

struct Gate<I> {
    id: usize,
    rank: I,
    other: I,
}

fn push<T>(row: &mut Vec<T>, item: T) -> Result<(), DoorCutsError> {
    row.try_reserve(1)?;
    row.push(item);
    Ok(())
}

// Manhattan distance bounds the remaining cost from below. Keep the entire
// final estimate level: other cells tied with the goal may also contribute
// cheapest routes, regardless of their expansion order.
fn flood<P: Word, I: Word, const UNIT: bool>(
    grid: &Grid,
    start: Point,
    goal: Point,
    ready: &mut Vec<I>,
) -> Result<Vec<P>, DoorCutsError> {
    let left = |p: Point| P::pack(p.x.abs_diff(goal.x) + p.y.abs_diff(goal.y));
    let s = grid.index_of(start).unwrap();
    let t = grid.index_of(goal).unwrap();
    let mut price = filled(grid.cell_count(), P::MAX)?;
    if UNIT && grid.is_all_open() {
        // Keep the two outer layers of the endpoint rectangle. A pair
        // must hit both perimeter routes. An inner row or column bypasses
        // hits on opposite edges. For adjacent edges it bypasses both
        // unless they are the two first or two last steps. Those pairs
        // keep their travel order. Thin rectangles keep every cell.
        let (x0, x1) = (start.x.min(goal.x), start.x.max(goal.x));
        let (y0, y1) = (start.y.min(goal.y), start.y.max(goal.y));
        for y in y0..=y1 {
            let row = y * grid.width();
            let set = |x: usize| {
                price[row + x] = P::pack(x.abs_diff(start.x) + y.abs_diff(start.y));
            };
            if x1 - x0 >= 4 && y - y0 >= 2 && y1 - y >= 2 {
                [x0, x0 + 1, x1 - 1, x1].into_iter().for_each(set);
            } else {
                (x0..=x1).for_each(set);
            }
        }
        return Ok(price);
    }
    price[s] = P::pack(0);
    let mut least = left(start);
    // On a unit grid, stepping away from the goal raises the estimate by two.
    let mut detours = Vec::new();
    // Each move changes the estimate by its toll plus or minus one.
    // For small tolls the next sixteen estimates fit in a circular queue.
    // Bit d in `pending` marks a bucket at estimate `least + d`.
    let small = grid.max_assigned_cost() < 16;
    let mask = (grid.max_assigned_cost().min(15) + 1).next_power_of_two() - 1;
    let mut buckets = [const { Vec::new() }; 16];
    let mut pending = 0u32;
    let mut later = BinaryHeap::new();
    push(ready, I::pack(s))?;
    'search: loop {
        while let Some(u) = ready.pop() {
            let u = u.get();
            if u == t {
                if UNIT {
                    break 'search;
                }
                continue;
            }
            ready.try_reserve(4)?;
            if UNIT {
                detours.try_reserve(4)?;
            } else if !small {
                later.try_reserve(4)?;
            }
            let paid = price[u];
            let u = grid.point_from_index(u);
            for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                let p = Point::new(u.x.wrapping_add_signed(dx), u.y.wrapping_add_signed(dy));
                let Some(v) = grid.index_of(p) else { continue };
                let toll = if UNIT { 1 } else { grid.traversal_costs()[v] };
                let offer = paid + P::pack(toll);
                if offer < price[v] && grid.cells()[v] == Cell::Open {
                    price[v] = offer;
                    let estimate = offer + left(p);
                    if estimate == least {
                        ready.push(I::pack(v));
                    } else if UNIT {
                        detours.push(I::pack(v));
                    } else if small {
                        let bucket = &mut buckets[estimate.get() & mask];
                        if bucket.len() == bucket.capacity() {
                            bucket.try_reserve(grid.width().min(grid.height()))?;
                        }
                        bucket.push(I::pack(v));
                        pending |= 1 << (estimate - least).get();
                    } else {
                        later.push(Reverse((estimate, I::pack(v))));
                    }
                }
            }
        }
        if let Some(Reverse((estimate, u))) = later.pop() {
            least = estimate;
            ready.push(u);
        } else if !detours.is_empty() {
            least = least + P::pack(2);
            std::mem::swap(ready, &mut detours);
        } else if pending != 0 {
            let step = pending.trailing_zeros();
            least = least + P::pack(step as usize);
            pending = ((pending - 1) & pending) >> step;
            std::mem::swap(ready, &mut buckets[least.get() & mask]);
        } else {
            return Ok(price);
        }
        if least > price[t] {
            return Ok(price);
        }
    }
    // On a unit floor, drain the last layer using only steps towards the goal.
    while let Some(u) = ready.pop() {
        ready.try_reserve(2)?;
        let u = u.get();
        let p = grid.point_from_index(u);
        let offer = price[u] + P::pack(1);
        let mut visit = |v: usize| {
            if offer < price[v] && grid.cells()[v] == Cell::Open {
                price[v] = offer;
                ready.push(I::pack(v));
            }
        };
        if p.x != goal.x {
            visit(if p.x < goal.x { u + 1 } else { u - 1 });
        }
        if p.y != goal.y {
            visit(if p.y < goal.y {
                u + grid.width()
            } else {
                u - grid.width()
            });
        }
    }
    Ok(price)
}

// Cheapest predecessors share the same cost before entering `v`. Visit
// them in row-major order to fix the spine used for witness selection.
#[inline(always)]
fn before<P: Word>(grid: &Grid, price: &[P], v: usize, mut visit: impl FnMut(usize, u8)) {
    if price[v] == P::pack(0) {
        return;
    }
    let toll = if grid.is_unit_cost() {
        1
    } else {
        grid.traversal_costs()[v]
    };
    let paid = price[v] - P::pack(toll);
    let (w, x) = (grid.width(), v % grid.width());
    if v >= w && price[v - w] == paid {
        visit(v - w, 1);
    }
    if x > 0 && price[v - 1] == paid {
        visit(v - 1, 2);
    }
    if x + 1 < w && price[v + 1] == paid {
        visit(v + 1, 4);
    }
    if v + w < price.len() && price[v + w] == paid {
        visit(v + w, 8);
    }
}

// Cheapest-path edges retained for the cut sweep, including detours off the spine.
struct Trip<'a, I> {
    grid: &'a Grid,
    // Low four bits: the ways found by `before`. High four: marks of the
    // passes that saw the cell.
    arcs: Vec<u8>,
    // The offset of a listed door. For other cells marked SPINE or DETOUR,
    // the number of doors plus their place, so the start follows all doors.
    id: Vec<I>,
    // The same place for each door marked SPINE or DETOUR.
    at: Vec<I>,
}

const SPINE: u8 = 16;
const DETOUR: u8 = 32;
const SIDES: [u8; 2] = [64, 128];

impl<'a, I: Word> Trip<'a, I> {
    fn new(grid: &'a Grid, id: Vec<I>, doors: usize) -> Result<Self, DoorCutsError> {
        Ok(Self {
            grid,
            arcs: filled(id.len(), 0)?,
            at: filled(doors, I::MAX)?,
            id,
        })
    }

    /// Remember where a cell is on the spine, or where its detour returns.
    fn put(&mut self, v: usize, place: usize) {
        match self.at.get_mut(self.id[v].get()) {
            Some(at) => *at = I::pack(place),
            None => self.id[v] = I::pack(self.at.len() + place),
        }
    }

    fn place(&self, v: usize) -> usize {
        let i = self.id[v].get();
        self.at
            .get(i)
            .map_or_else(|| i - self.at.len(), |at| at.get())
    }

    // Follow cheapest predecessors until reaching a marked cell. Its ID
    // identifies a potential source of a link into this suffix.
    fn walk_back(
        &mut self,
        stack: &mut Vec<I>,
        seen: u8,
        mut stop: impl FnMut(usize),
    ) -> Result<(), DoorCutsError> {
        while let Some(v) = stack.pop() {
            stack.try_reserve(4)?;
            let (v, w) = (v.get(), self.grid.width());
            let ways = self.arcs[v];
            let mut visit = |u: usize| {
                if self.arcs[u] & seen == 0 {
                    self.arcs[u] |= seen;
                    stack.push(I::pack(u));
                } else {
                    stop(self.id[u].get());
                }
            };
            if ways & 1 != 0 {
                visit(v - w);
            }
            if ways & 2 != 0 {
                visit(v - 1);
            }
            if ways & 4 != 0 {
                visit(v + 1);
            }
            if ways & 8 != 0 {
                visit(v + w);
            }
        }
        Ok(())
    }

    /// Mark the departures on two tight paths sharing precisely the
    /// mandatory vertices. The goal itself cannot be a door.
    fn witnesses<P: Word>(
        &mut self,
        price: &[P],
        spine: &[I],
        stack: &mut Vec<I>,
        mut mark: impl FnMut(usize, usize) -> Result<(), DoorCutsError>,
    ) -> Result<(), DoorCutsError> {
        for (i, &v) in spine.iter().enumerate() {
            self.arcs[v.get()] |= SPINE;
            self.put(v.get(), i);
        }
        // Process possible returns in reverse spine order. The first return
        // to reach a detour cell is its farthest possible reentry point.
        let mut jump = filled(spine.len(), 0)?;
        for (end, &v) in spine.iter().enumerate().rev() {
            push(stack, v)?;
            while let Some(v) = stack.pop() {
                stack.try_reserve(4)?;
                let v = v.get();
                before(self.grid, price, v, |u, way| {
                    self.arcs[v] |= way;
                    if self.arcs[u] & SPINE != 0 {
                        let from = &mut jump[self.place(u)];
                        *from = end.max(*from);
                    } else if self.arcs[u] & DETOUR == 0 {
                        self.arcs[u] |= DETOUR;
                        self.put(u, end);
                        stack.push(I::pack(u));
                    }
                });
            }
        }
        // Break ties between successors reaching the same return point in
        // left, right, up, down order.
        let step = |v: usize, end: usize| {
            let w = self.grid.width();
            [
                (v.wrapping_sub(1), 4),
                (v + 1, 2),
                (v.wrapping_sub(w), 8),
                (v + w, 1),
            ]
            .into_iter()
            .find(|&(u, arc)| {
                self.arcs
                    .get(u)
                    .is_some_and(|a| a & arc != 0 && a & (SPINE | DETOUR) != 0)
                    && self.place(u) == end
            })
            .unwrap()
            .0
        };

        // Extend the trailing witness from `a` past `b` if a detour permits.
        // If none does, both witnesses must visit `b`. The detours cannot
        // meet off the spine: that would give the earlier one a farther return.
        let (mut a, mut b, mut side) = (0, 0, 0);
        while a + 1 < spine.len() {
            let (mut tail, mut end) = (b, b);
            for (i, &j) in (a..).zip(&jump[a..b.max(a + 1)]) {
                if j > end {
                    (tail, end) = (i, j);
                }
            }
            let mut mark = |v: usize| {
                let i = self.id[v].get();
                if i < self.at.len() {
                    mark(i, side)
                } else {
                    Ok(())
                }
            };
            for &v in &spine[a..tail] {
                mark(v.get())?;
            }
            let mut v = spine[tail].get();
            while v != spine[end].get() {
                mark(v)?;
                v = step(v, end);
            }
            (a, b, side) = (b, end, 1 - side);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
