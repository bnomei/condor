//! Minimum ticket clearance for changing one fixed, simple four-way delivery to another.
//! A tick is a route rank, not an animation frame. A swap replaces one corner by
//! an unused open corner of equal entry toll. No waits before arrival or map edits.
//! The prepared pair borrows the unchanged inputs, never the changing bookings.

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

/// Ticket IDs in ascending order without duplicates. The two endpoint sets may overlap.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Clearance {
    /// Minimum number of corner edits from the original to the replacement.
    pub edits: usize,
    /// All IDs hit on the original walk, including IDs also hit on the replacement.
    pub original: Vec<usize>,
    /// All IDs hit on the replacement. Keep these paused after the last edit.
    pub replacement: Vec<usize>,
    /// Least set to pause through the whole edit, including both walks.
    /// Every script needs these IDs. Every shortest script needs only these IDs.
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

impl<'a> RouteEdit<'a> {
    /// Check two nonempty simple four-way walks, including their starts. Neither
    /// needs to be cheapest. Each edit swaps consecutive perpendicular moves,
    /// replacing their middle cell with an unused open cell of equal entry toll.
    /// No waits or repeated cells are allowed. A singleton walk is valid.
    ///
    /// For N cells and D edits, preparation uses O(N) space and expected O(N + D)
    /// time. D can be quadratic. With reversals on both axes this may simulate
    /// all edits but never stores the script. Prepare again if the grid or walks change.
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
        if pair.edits == 0 {
            return Ok(pair);
        }

        // With one non-reversing axis, simplicity just requires a separator
        // between consecutive inverse steps of the other axis. The separator
        // counts are nondecreasing, strictly so at reversals. Decrement to
        // the pointwise minimum from each side, left to right. This realizes
        // exactly the corridor if all its interior cells have the right toll.
        let straight = |axis: &[usize]| axis[0].abs_diff(axis[axis.len() - 1]) == axis.len() - 1;
        if straight(&pair.x) || straight(&pair.y) {
            if !(grid.is_all_open() && grid.is_unit_cost()) {
                for (t, &(a, b)) in pair.counts.iter().enumerate() {
                    for h in a.min(b) + 1..a.max(b) {
                        if grid.traversal_cost(pair.lift(t, h)) != grid.traversal_cost(before[t]) {
                            return Err(RouteEditError::DifferentClass);
                        }
                    }
                }
            }
        } else {
            // Signed lists and matching tolls alone do not certify a detour.
            pair.play(|_| {})?;
        }
        Ok(pair)
    }

    // Parse the two words. Only prepare returns a certified index to the caller.
    fn read(
        grid: &'a Grid,
        before: &'a [Point],
        after: &'a [Point],
        limits: RouteEditLimits,
    ) -> Result<Self, RouteEditError> {
        if before.len().max(after.len()) > limits.ranks {
            return Err(RouteEditError::Limit);
        }
        for route in [before, after] {
            if route.is_empty()
                || !grid.path_is_walkable(route)
                || route.windows(2).any(|w| w[0] == w[1])
            {
                return Err(RouteEditError::InvalidRoute);
            }
            let p = route[0];
            let q = route[route.len() - 1];
            if p.x.abs_diff(q.x) + p.y.abs_diff(q.y) != route.len() - 1 {
                let mut occupied = HashSet::new();
                occupied
                    .try_reserve(route.len())
                    .map_err(|_| RouteEditError::Capacity)?;
                if !route.iter().all(|&p| occupied.insert(p)) {
                    return Err(RouteEditError::InvalidRoute);
                }
            }
        }
        if before.len() != after.len() || before[0] != after[0] || before.last() != after.last() {
            return Err(RouteEditError::DifferentClass);
        }
        let n = before.len();
        let mut x = buffer(n)?;
        let mut y = buffer(n)?;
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
                || grid.traversal_cost(before[t]) != grid.traversal_cost(after[t])
            {
                return Err(RouteEditError::DifferentClass);
            }
            counts.push((a, b));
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

    // A shortest script crosses each differing labeled pair exactly once.
    // At rank t every count between a and b is forced, even on longer scripts.
    // At least one signed track is straight on this span: otherwise both
    // contain an inverse pair and the two routes reverse their locked order.
    // Thus Chebyshev distance fixes the only possible offset. Check the other
    // coordinate too; that track can double back.
    fn forced(&self, booking: Booking) -> bool {
        let t = booking.tick;
        if t >= self.before.len() - 1 {
            return booking.hits(self.before);
        }
        let p = match booking.block {
            BookingBlock::Cell(p) | BookingBlock::Step(p, _) => p,
        };
        let (a, b) = self.counts[t];
        let start = self.before[t];
        let offset = start.x.abs_diff(p.x).max(start.y.abs_diff(p.y));
        if offset > a.abs_diff(b) {
            return false;
        }
        let h = if a <= b { a + offset } else { a - offset };
        if self.lift(t, h) != p {
            return false;
        }
        match booking.block {
            BookingBlock::Cell(_) => true,
            BookingBlock::Step(_, q) => {
                // The adjacent progress sum crosses every intermediate integer.
                // Its two halves are forced by increments of zero or one. So
                // the compatible successor need only lie in the next span.
                let next = h + usize::from(p.x != q.x);
                let (c, d) = self.counts[t + 1];
                (c.min(d)..=c.max(d)).contains(&next) && self.lift(t + 1, next) == q
            }
        }
    }

    /// Check one complete batch without retaining it or pausing anything.
    /// Pause `required` before playback. After a shortest script, restore all
    /// paused IDs except `replacement`. Longer scripts may need more tickets.
    /// Pass an empty slice for just the minimum edit count.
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
                BookingBlock::Cell(p) => self.grid.is_walkable(p),
                BookingBlock::Step(p, q) => {
                    p != q
                        && self.grid.contains(p)
                        && self.grid.contains(q)
                        && self.grid.segment_is_walkable(p, q)
                }
            };
            if !valid {
                return Err(RouteEditError::InvalidBooking);
            }
            let first = booking.hits(self.before);
            let last = booking.hits(self.after);
            for (hit, ids) in [
                (first, &mut out.original),
                (last, &mut out.replacement),
                (first || last || self.forced(booking), &mut out.required),
            ] {
                if hit {
                    ids.try_reserve(1).map_err(|_| RouteEditError::Capacity)?;
                    ids.push(booking.ticket);
                }
            }
        }
        for ids in [&mut out.original, &mut out.replacement, &mut out.required] {
            ids.sort_unstable();
            ids.dedup();
        }
        Ok(out)
    }

    /// Return one shortest script in playback order. For each zero-based index
    /// `t`, replace the current walk's `walk[t]` by the other common four-way
    /// neighbor of `walk[t - 1]` and `walk[t + 1]`. Indices may repeat.
    /// Identical walks give an empty script. This method checks no bookings.
    ///
    /// # Errors
    /// Uses linear scratch in the walk length plus one `usize` per edit.
    /// [`RouteEditError::Capacity`] can prevent playback even if clearance
    /// succeeded. No partial script escapes; retry or keep querying the pair.
    pub fn script(&self) -> Result<Vec<usize>, RouteEditError> {
        let mut ranks = buffer(self.edits)?;
        self.play(|t| ranks.push(t))?;
        Ok(ranks)
    }

    // If connected, any legal improvement can go
    // first. Revisit only changed flanks and corners targeting the vacancy.
    // No history of routes or edits is retained by the connectivity pass.
    fn play(&self, mut emit: impl FnMut(usize)) -> Result<(), RouteEditError> {
        if self.edits == 0 {
            return Ok(());
        }
        let n = self.before.len();
        let mut owner = HashMap::new();
        owner.try_reserve(n).map_err(|_| RouteEditError::Capacity)?;
        owner.extend(self.before.iter().enumerate().map(|(i, &p)| (p, i)));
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
            let new = self.lift(t, next);
            if self.grid.traversal_cost(new) != self.grid.traversal_cost(old)
                || owner.contains_key(&new)
            {
                continue;
            }
            owner.remove(&old);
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
            self.grid.for_each_neighbor4(old, |p, _| {
                if let Some(&s) = owner.get(&p) {
                    changed_flank(s);
                }
            });
        }
        Err(RouteEditError::DifferentClass)
    }
}

#[cfg(test)]
mod tests;
