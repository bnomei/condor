//! Identifies the tickets to pause when transforming one simple four-way walk
//! into another by equal-toll corner swaps. Booking ticks index positions in
//! a walk, not edits in a script. The prepared pair borrows the grid and both
//! walks; each clearance query checks an independent batch of bookings.

use std::collections::{HashMap, HashSet};

use crate::{Grid, Point};

/// Why a route edit, booking query or playback request could not finish.
/// Only [`Self::DifferentClass`] proves that no script exists.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum RouteEditError {
    /// A walk is empty, leaves the open grid, repeats a cell or takes a non-cardinal step.
    #[error("expected a nonempty simple four-way walk on open cells")]
    InvalidRoute,
    /// A booking names a closed or missing cell, or a step other than one four-way move.
    #[error("expected an open cell or a directed step between open neighbors")]
    InvalidBooking,
    /// Both walks are valid but no legal edits connect them, even with all tickets paused.
    #[error("corner edits cannot transform the original walk into the replacement")]
    DifferentClass,
    /// A caller-supplied bound was exceeded, possibly before validation finished.
    #[error("route edit limit exceeded")]
    Limit,
    /// The edit distance lower bound exceeds `usize::MAX`.
    #[error("route edit count does not fit in usize")]
    DistanceOverflow,
    /// A storage request was too large or failed to allocate.
    #[error("insufficient storage for route edit")]
    Capacity,
}

/// Inclusive bounds, not byte or elapsed-time budgets. Prepare again to raise them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RouteEditLimits {
    /// Maximum cells in each walk, including the start. Checked before scanning either.
    pub ranks: usize,
    /// Maximum corner edits, even without playback. Checked before proving connectivity.
    pub edits: usize,
    /// Maximum raw records per query, including duplicates. Checked before scanning them.
    pub bookings: usize,
}

/// What the courier may not do at a [`Booking`]'s tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BookingBlock {
    /// Occupy this open cell, including while parked at the goal.
    Cell(Point),
    /// Depart from the first cell for the second, an open four-way neighbor.
    /// Reverse another actor's step to forbid a head-on swap. Book its cells
    /// separately to prevent sharing them.
    Step(Point, Point),
}

/// One timed restriction. Pausing a ticket disables all records with that ID.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Booking {
    /// Caller-owned ID. Different IDs may forbid the same event.
    pub ticket: usize,
    /// Zero-based walk index, independent of edit order. The courier stays at
    /// the goal from arrival onward and takes no further steps.
    pub tick: usize,
    /// The forbidden event for this courier.
    pub block: BookingBlock,
}

impl Booking {
    fn hits(self, route: &[Point]) -> bool {
        let end = route.len() - 1;
        match self.block {
            BookingBlock::Cell(p) => route[self.tick.min(end)] == p,
            BookingBlock::Step(p, q) => {
                self.tick < end && route[self.tick] == p && route[self.tick + 1] == q
            }
        }
    }
}

/// Minimum edit count and ticket IDs to pause for a route change.
/// Each list is sorted and duplicate-free. The two walks may hit the same ticket.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Clearance {
    /// Minimum number of corner edits from the original to the replacement.
    pub edits: usize,
    /// All IDs hit on the original walk, including IDs also hit on the replacement.
    pub original: Vec<usize>,
    /// All IDs hit on the replacement. Keep these paused after the last edit.
    pub replacement: Vec<usize>,
    /// IDs required by every edit script, including hits on the original,
    /// intermediate and replacement walks. This set suffices for any shortest
    /// script; longer scripts can require additional tickets.
    pub required: Vec<usize>,
}

/// A fixed pair of walks connected by equal-toll corner edits on one borrowed grid.
/// Query fresh bookings with [`Self::clearance`]; request [`Self::script`] separately.
/// This checks discrete walks, not animation between them or a traffic plan.
#[derive(Debug)]
pub struct RouteEdit<'a> {
    grid: &'a Grid,
    before: &'a [Point],
    after: &'a [Point],
    x: Vec<usize>, // physical coordinate after each signed move on that axis
    y: Vec<usize>,
    counts: Vec<(usize, usize)>, // horizontal progress before and after, by tick
    edits: usize,
    max_bookings: usize,
}

fn buffer<T>(size: usize) -> Result<Vec<T>, RouteEditError> {
    let mut v = Vec::new();
    v.try_reserve_exact(size)
        .map_err(|_| RouteEditError::Capacity)?;
    Ok(v)
}

fn straight(axis: &[usize]) -> bool {
    axis[0].abs_diff(axis[axis.len() - 1]) == axis.len() - 1
}

// For two in-bounds cells the sum is at most the grid's cell count minus one.
fn distance(p: Point, q: Point) -> usize {
    p.x.abs_diff(q.x) + p.y.abs_diff(q.y)
}

fn walkable(grid: &Grid, p: Point) -> bool {
    if grid.is_all_open() {
        grid.contains(p)
    } else {
        grid.is_walkable(p)
    }
}

// Validated walks stay in bounds, including lifts that combine an x from
// one rank with a y from another. Interior cells can still be blocked.
fn index(grid: &Grid, p: Point) -> usize {
    p.y * grid.width() + p.x
}

impl<'a> RouteEdit<'a> {
    /// Checks whether corner swaps connect two nonempty simple four-way walks.
    /// Neither needs to be cheapest. Each edit swaps two consecutive
    /// perpendicular moves, replacing their middle cell with an unused open
    /// cell of equal entry toll. No waits or repeated cells are allowed.
    /// A singleton walk is valid.
    ///
    /// For walks of `N` cells and a minimum of `D` edits, preparation uses
    /// `O(N)` space and expected `O(N + D)` time. `D` can be quadratic in `N`.
    /// With reversals on both axes, preparation may simulate all edits without
    /// storing the script. Prepare again if the grid or walks change.
    ///
    /// # Errors
    /// Returns [`RouteEditError::InvalidRoute`] for a bad walk or
    /// [`RouteEditError::DifferentClass`] for incompatible valid walks, including
    /// different lengths or endpoints. `Limit`, `DistanceOverflow` and `Capacity`
    /// leave connectivity undecided.
    pub fn prepare(
        grid: &'a Grid,
        before: &'a [Point],
        after: &'a [Point],
        limits: RouteEditLimits,
    ) -> Result<Self, RouteEditError> {
        let pair = Self::read(grid, before, after, limits)?;
        // A single swap lands directly on the other validated walk.
        if pair.edits <= 1 {
            return Ok(pair);
        }

        // With one non-reversing axis, simplicity just requires a separator
        // between consecutive inverse steps of the other axis. The separator
        // counts are nondecreasing, strictly so at reversals. Decrement to
        // the pointwise minimum from each side, left to right. This realizes
        // exactly the corridor if all its interior cells have the right toll.
        if straight(&pair.x) || straight(&pair.y) || pair.straight_changes() {
            if !(grid.is_all_open() && grid.is_unit_cost()) {
                for (t, &(a, b)) in pair.counts.iter().enumerate() {
                    if a.abs_diff(b) < 2 {
                        continue;
                    }
                    let toll = grid.traversal_cost_at_index(index(grid, before[t]));
                    let (lo, hi) = (a.min(b), a.max(b));
                    // The endpoints are validated. Inside, x advances as y
                    // retreats: the progress counts always sum to t.
                    let xs = &pair.x[lo + 1..hi];
                    let ys = &pair.y[t - hi + 1..t - lo];
                    for (&x, &y) in xs.iter().zip(ys.iter().rev()) {
                        if grid.traversal_cost_at_index(index(grid, Point::new(x, y))) != toll {
                            return Err(RouteEditError::DifferentClass);
                        }
                    }
                }
            }
        } else {
            // Matching axis moves and tolls do not establish whether
            // intermediate walks avoid repeated cells.
            pair.play(|_| {})?;
        }
        Ok(pair)
    }

    // A swap preserves the order of signed moves on each axis and the toll
    // at each tick. These are necessary conditions, not a connectivity proof.
    fn read(
        grid: &'a Grid,
        before: &'a [Point],
        after: &'a [Point],
        limits: RouteEditLimits,
    ) -> Result<Self, RouteEditError> {
        if before.len().max(after.len()) > limits.ranks {
            return Err(RouteEditError::Limit);
        }
        let bitset_bytes = grid.cells().len().div_ceil(8);
        let validate = |route: &[Point]| {
            if route.is_empty() || !walkable(grid, route[0]) {
                return Err(RouteEditError::InvalidRoute);
            }
            let mut horizontal = 0;
            for w in route.windows(2) {
                if !walkable(grid, w[1]) || distance(w[0], w[1]) != 1 {
                    return Err(RouteEditError::InvalidRoute);
                }
                horizontal += usize::from(w[0].x != w[1].x);
            }
            let p = route[0];
            let q = route[route.len() - 1];
            if distance(p, q) == route.len() - 1 {
                return Ok(horizontal);
            }
            if p.x.abs_diff(q.x) == horizontal || p.y.abs_diff(q.y) == route.len() - 1 - horizontal
            {
                // A repeat cannot leave and reenter a line on the straight
                // axis. Within that line a repeat requires an immediate U-turn.
                if route.windows(3).any(|w| w[0] == w[2]) {
                    return Err(RouteEditError::InvalidRoute);
                }
            } else if bitset_bytes <= size_of_val(route) {
                // One bit per cell, capped at the bytes of the input walk.
                let mut occupied = buffer(bitset_bytes)?;
                occupied.resize(bitset_bytes, 0u8);
                for &p in route {
                    let i = index(grid, p);
                    let byte = &mut occupied[i / 8];
                    let mask = 1 << (i % 8);
                    if *byte & mask != 0 {
                        return Err(RouteEditError::InvalidRoute);
                    }
                    *byte |= mask;
                }
            } else {
                let mut occupied = HashSet::new();
                occupied
                    .try_reserve(route.len())
                    .map_err(|_| RouteEditError::Capacity)?;
                if !route.iter().all(|&p| occupied.insert(index(grid, p))) {
                    return Err(RouteEditError::InvalidRoute);
                }
            }
            Ok(horizontal)
        };
        let horizontal = validate(before)?;
        validate(after)?;
        if before.len() != after.len() || before[0] != after[0] || before.last() != after.last() {
            return Err(RouteEditError::DifferentClass);
        }
        let n = before.len();
        let mut x = buffer(horizontal + 1)?;
        let mut y = buffer(n - horizontal)?;
        x.push(before[0].x);
        y.push(before[0].y);
        for w in before.windows(2) {
            if w[0].x != w[1].x {
                x.push(w[1].x);
            } else {
                y.push(w[1].y);
            }
        }
        let mut counts = buffer(n)?;
        counts.push((0, 0));
        let (mut a, mut b) = (0usize, 0usize);
        let mut edits = 0usize;
        for t in 1..n {
            a += usize::from(before[t].x != before[t - 1].x);
            b += usize::from(after[t].x != after[t - 1].x);
            if x.get(b) != Some(&after[t].x)
                || y.get(t - b) != Some(&after[t].y)
                || (!grid.is_unit_cost()
                    && grid.traversal_costs()[index(grid, before[t])]
                        != grid.traversal_costs()[index(grid, after[t])])
            {
                return Err(RouteEditError::DifferentClass);
            }
            counts.push((a, b));
            // One swap changes the horizontal count at exactly one tick by one.
            // This sum is a lower bound until connectivity is established.
            edits = edits
                .checked_add(a.abs_diff(b))
                .ok_or(RouteEditError::DistanceOverflow)?;
        }
        if edits > limits.edits {
            return Err(RouteEditError::Limit);
        }
        Ok(Self {
            grid,
            before,
            after,
            x,
            y,
            counts,
            edits,
            max_bookings: limits.bookings,
        })
    }

    fn lift(&self, t: usize, h: usize) -> Point {
        Point::new(self.x[h], self.y[t - h])
    }

    // Common tails can reverse on either axis. They cannot affect a straight
    // sweep between the two unchanged anchors if they stay outside its box.
    // Only called for a nonempty set of edits.
    fn straight_changes(&self) -> bool {
        let start = self.counts.iter().position(|&(a, b)| a != b).unwrap() - 1;
        let end = self.counts.iter().rposition(|&(a, b)| a != b).unwrap() + 1;
        let p = self.before[start];
        let q = self.before[end];
        distance(p, q) == end - start
            && self.before[..start]
                .iter()
                .chain(&self.before[end + 1..])
                .all(|v| {
                    !(p.x.min(q.x)..=p.x.max(q.x)).contains(&v.x)
                        || !(p.y.min(q.y)..=p.y.max(q.y)).contains(&v.y)
                })
    }

    // A shortest script crosses each differing labeled pair exactly once.
    // At rank t every count between a and b is forced, even on longer scripts.
    // At least one signed track is straight on this span: otherwise both
    // contain an inverse pair and the two routes reverse their locked order.
    // Thus Chebyshev distance fixes the only possible offset. Check the other
    // coordinate too; that track can double back. The same counts identify
    // hits on the original and replacement walks.
    fn forced(&self, booking: Booking) -> Option<(bool, bool)> {
        let t = booking.tick;
        if t >= self.before.len() - 1 || self.edits == 0 {
            return booking.hits(self.before).then_some((true, true));
        }
        if booking.hits(self.before) {
            return Some((true, booking.hits(self.after)));
        }
        let p = match booking.block {
            BookingBlock::Cell(p) | BookingBlock::Step(p, _) => p,
        };
        let (a, b) = self.counts[t];
        let start = self.before[t];
        let offset = start.x.abs_diff(p.x).max(start.y.abs_diff(p.y));
        if offset > a.abs_diff(b) {
            return None;
        }
        let h = if a <= b { a + offset } else { a - offset };
        if self.lift(t, h) != p {
            return None;
        }
        match booking.block {
            BookingBlock::Cell(_) => Some((false, h == b)),
            BookingBlock::Step(_, q) => {
                // The adjacent progress sum crosses every intermediate integer.
                // Its two halves are forced by increments of zero or one. So
                // the compatible successor need only lie in the next span.
                let next = h + usize::from(p.x != q.x);
                let (c, d) = self.counts[t + 1];
                ((c.min(d)..=c.max(d)).contains(&next) && self.lift(t + 1, next) == q)
                    .then_some((false, h == b && next == d))
            }
        }
    }

    /// Computes the tickets needed for any shortest script without retaining
    /// the batch or pausing tickets. Pause `required` before playback and keep
    /// `replacement` paused afterward. An empty batch gives just the edit count.
    ///
    /// Each record takes constant time, plus sorting the hits. Storage scales
    /// with hits before deduplication, including up to three IDs per record.
    ///
    /// # Errors
    /// Returns [`RouteEditError::InvalidBooking`] even for a malformed event
    /// after arrival, `Limit` for too many records or `Capacity` on allocation
    /// failure. No partial answer is returned. The pair remains reusable.
    pub fn clearance(&self, bookings: &[Booking]) -> Result<Clearance, RouteEditError> {
        if bookings.len() > self.max_bookings {
            return Err(RouteEditError::Limit);
        }
        let mut out = Clearance {
            edits: self.edits,
            ..Clearance::default()
        };
        for &booking in bookings {
            let valid = match booking.block {
                BookingBlock::Cell(p) => walkable(self.grid, p),
                BookingBlock::Step(p, q) => {
                    walkable(self.grid, p) && walkable(self.grid, q) && distance(p, q) == 1
                }
            };
            if !valid {
                return Err(RouteEditError::InvalidBooking);
            }
            let Some((first, last)) = self.forced(booking) else {
                continue;
            };
            for (hit, ids) in [
                (first, &mut out.original),
                (last, &mut out.replacement),
                (true, &mut out.required),
            ] {
                if hit && ids.last() != Some(&booking.ticket) {
                    ids.try_reserve(1).map_err(|_| RouteEditError::Capacity)?;
                    ids.push(booking.ticket);
                }
            }
        }
        // Each endpoint is a subsequence of required. If required is ordered,
        // so are both endpoints, and adjacent duplicates never enter a list.
        if !out.required.is_sorted() {
            let len = out.required.len();
            out.required.sort_unstable();
            out.required.dedup();
            for ids in [&mut out.original, &mut out.replacement] {
                // An equal-length subsequence was the same list. Reuse its sort.
                if ids.len() == len {
                    ids.truncate(out.required.len());
                    ids.copy_from_slice(&out.required);
                } else if !ids.is_sorted() {
                    ids.sort_unstable();
                    ids.dedup();
                }
            }
        }
        Ok(out)
    }

    /// Return one shortest script in playback order. For each zero-based index
    /// `t`, replace the current walk's `walk[t]` by the other common four-way
    /// neighbor of `walk[t - 1]` and `walk[t + 1]`. Indices may repeat.
    /// Identical walks give an empty script. This method checks no bookings.
    /// Storage is linear in the walk length plus one `usize` per edit.
    ///
    /// # Errors
    /// [`RouteEditError::Capacity`] can prevent script construction even if
    /// clearance succeeded. The pair remains usable; no partial script is returned.
    pub fn script(&self) -> Result<Vec<usize>, RouteEditError> {
        let mut ranks = buffer(self.edits)?;
        if self.edits == 0 {
            return Ok(ranks);
        }
        if self.edits == 1 {
            let t = self.counts.iter().position(|&(a, b)| a != b).unwrap();
            ranks.push(t);
            return Ok(ranks);
        }
        let straight_x = straight(&self.x);
        let straight_y = straight(&self.y);
        if (straight_x && straight_y) || self.straight_changes() {
            // Each cell in the sweep belongs to one rank, so occupancy cannot
            // block a swap. Matching moves from the end lets each move that
            // shifts later cross all intervening perpendicular moves in one run.
            let targets = self.after.windows(2).enumerate().rev();
            let mut horizontal = targets.clone().filter(|(_, w)| w[0].x != w[1].x);
            let mut vertical = targets.filter(|(_, w)| w[0].x == w[1].x);
            for (i, w) in self.before.windows(2).enumerate().rev() {
                let (j, _) = if w[0].x != w[1].x {
                    horizontal.next()
                } else {
                    vertical.next()
                }
                .expect("matching signed moves");
                ranks.extend(i + 1..=j);
            }
        } else if straight_x || straight_y {
            // Each move on the reversing axis has a position in each walk.
            // Positions stay ordered, with a separator between inverse moves.
            let horizontal = straight_y;
            let axis = if horizontal { &self.x } else { &self.y };
            let moves = |walk: &'a [Point]| {
                walk.windows(2)
                    .enumerate()
                    .filter_map(move |(i, w)| ((w[0].x != w[1].x) == horizontal).then_some(i + 1))
            };
            let mut positions = buffer(axis.len() - 1)?;
            positions.extend(moves(self.before).zip(moves(self.after)));
            for i in (0..positions.len()).rev() {
                let (here, goal) = positions[i];
                if here <= goal {
                    // The suffix has already made room for all later shifts.
                    ranks.extend(here..goal);
                    continue;
                }
                let mut stop = goal;
                if i > 0 {
                    let gap = 1 + usize::from(axis[i - 1] == axis[i + 1]);
                    stop = stop.max(positions[i - 1].0 + gap);
                }
                // Each earlier shift frees the next packed move. Shift the
                // packed suffix together to preserve the spacing at reversals.
                for _ in stop..here {
                    for (at, target) in &mut positions[i..] {
                        if *at <= *target {
                            break;
                        }
                        *at -= 1;
                        ranks.push(*at);
                    }
                }
            }
        } else {
            self.play(|t| ranks.push(t))?;
        }
        debug_assert_eq!(ranks.len(), self.edits);
        Ok(ranks)
    }

    // Each accepted swap reduces the remaining distance bound by one.
    // Only neighboring ranks and corners targeting the newly vacant cell
    // can become eligible after a swap.
    fn play(&self, mut emit: impl FnMut(usize)) -> Result<(), RouteEditError> {
        let n = self.before.len();
        let index = |p| index(self.grid, p);
        let mut owner = HashMap::new();
        owner.try_reserve(n).map_err(|_| RouteEditError::Capacity)?;
        owner.extend(self.before.iter().enumerate().map(|(i, &p)| (index(p), i)));
        let mut h = buffer(n)?;
        h.extend(self.counts.iter().map(|&(a, _)| a));
        let mut stack = buffer(n)?;
        let mut pending = buffer(n)?;
        pending.resize(n, false);
        for t in 1..n - 1 {
            if h[t] != self.counts[t].1 {
                pending[t] = true;
                stack.push(t);
            }
        }
        let mut left = self.edits;
        while let Some(t) = stack.pop() {
            pending[t] = false;
            let goal = self.counts[t].1;
            let here = h[t];
            let next = if here < goal && h[t - 1] == here && h[t + 1] > here {
                here + 1
            } else if here > goal && h[t - 1] < here && h[t + 1] == here {
                here - 1
            } else {
                continue;
            };
            let old = self.lift(t, here);
            let new = index(self.lift(t, next));
            if self.grid.traversal_cost_at_index(new)
                != self.grid.traversal_cost_at_index(index(old))
                || owner.contains_key(&new)
            {
                continue;
            }
            owner.remove(&index(old));
            owner.try_reserve(1).map_err(|_| RouteEditError::Capacity)?;
            owner.insert(new, t);
            h[t] = next;
            emit(t);
            left -= 1;
            if left == 0 {
                return Ok(());
            }
            let mut changed_flank = |s: usize| {
                for i in [s.saturating_sub(1), s + 1] {
                    if i > 0 && i < n - 1 && !pending[i] && h[i] != self.counts[i].1 {
                        stack.push(i);
                        pending[i] = true;
                    }
                }
            };
            changed_flank(t);
            // The two adjacent ranks still touch the vacancy. Keep the grid's
            // visit order, but look up only the other neighbors.
            let prev = index(self.lift(t - 1, h[t - 1]));
            let following = index(self.lift(t + 1, h[t + 1]));
            self.grid.for_each_neighbor4(old, |_, index| {
                if index == prev {
                    changed_flank(t - 1);
                } else if index == following {
                    changed_flank(t + 1);
                } else if let Some(&s) = owner.get(&index) {
                    changed_flank(s);
                }
            });
        }
        Err(RouteEditError::DifferentClass)
    }
}

#[cfg(test)]
mod tests;
