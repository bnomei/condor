//! Reverse index of cheapest four-way walks grouped by equal-toll corner swaps.
//!
//! The index counts and ranks one representative per class for many starts
//! and one goal, without enumerating the walks. Ranks apply only to the same
//! endpoints and grid snapshot. Preparation and queries take no search budget.
//!
//! ## Why one representative suffices
//!
//! Orient swaps away from clockwise turns (rows increase downwards). Each
//! rewrite changes signed area in the same direction, so it terminates. Two
//! clockwise turns cannot share an edge on a cheapest walk: a direct step
//! across the resulting U would avoid two positive tolls. Disjoint rewrites
//! commute, so each class has one normal route with no swappable clockwise turn.
//!
//! An arrival can forbid only the clockwise exit. Since that exit cannot
//! start another clockwise turn, excluding it removes all normal completions
//! from its destination. Per-exit counts avoid subtracting from saturated totals.

use std::collections::TryReserveError;

use crate::{Grid, GridSearchError, Path, Point, SearchRequest, search::validate_request};

/// Why a [`RouteClasses`] index or query could not be completed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum RouteClassError {
    /// Blocked or out-of-bounds goal at build time, or start at query time.
    #[error(transparent)]
    Endpoint(GridSearchError),
    /// Index or path storage exceeded the platform limit or allocation failed.
    #[error("could not reserve space for route classes or the selected path")]
    Capacity,
}

impl From<TryReserveError> for RouteClassError {
    fn from(_: TryReserveError) -> Self {
        Self::Capacity
    }
}

fn reserved<T>(len: usize) -> Result<Vec<T>, RouteClassError> {
    let mut out = Vec::new();
    out.try_reserve_exact(len)?;
    Ok(out)
}

/// Cheapest price and the number of corner-swap classes at that price.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RouteClassCount {
    /// Sum of entry tolls, excluding the start.
    pub cost: usize,
    /// Saturates at `u64::MAX`, which may also be the exact count.
    pub classes: u64,
}

/// Cheapest four-way route choices from many starts to one goal.
///
/// Two cheapest walks share a class exactly when a sequence of corner swaps
/// connects them. A swap takes the other two-step turn around a unit square
/// when the alternative middle cell is open and has the same toll. Routes in
/// different classes may overlap. Rebuild after edits or a change of goal.
pub struct RouteClasses<'a>(Storage<'a>);

enum Storage<'a> {
    /// Eight-byte labels, excluding the separate storage for large counts.
    Narrow(Index<'a, u32>),
    Wide(Index<'a, u64>),
}

impl<'a> RouteClasses<'a> {
    /// Borrow the grid and prepare all starts. A blocked or out-of-bounds
    /// goal returns [`RouteClassError::Endpoint`] before any allocation.
    /// If cell labels or extra counts cannot fit, returns [`RouteClassError::Capacity`].
    pub fn build(grid: &'a Grid, goal: Point) -> Result<Self, RouteClassError> {
        if !grid.is_walkable(goal) {
            return Err(RouteClassError::Endpoint(GridSearchError::InvalidGoal {
                point: goal,
            }));
        }
        // `large` has at most one total per cell and one part per grid edge.
        let cells = grid.cell_count();
        let highest = grid.max_assigned_cost().checked_mul(cells);
        Ok(Self(
            if cells <= 1 << 21 && highest.is_some_and(|price| u32::try_from(price).is_ok()) {
                Storage::Narrow(Index::build(grid, goal)?)
            } else {
                Storage::Wide(Index::build(grid, goal)?)
            },
        ))
    }

    /// Counts corner-swap classes without allocating. A blocked or out-of-bounds
    /// start returns [`RouteClassError::Endpoint`]. `None` means disconnection
    /// or a minimum price above `usize::MAX`. At the goal the count is one
    /// and the cost is zero.
    pub fn count(&self, start: Point) -> Result<Option<RouteClassCount>, RouteClassError> {
        match &self.0 {
            Storage::Narrow(index) => index.count(start),
            Storage::Wide(index) => index.count(start),
        }
    }

    /// Select the unique representative with no swappable clockwise turn
    /// (rows increase downward). Rank starts at zero in lexicographic `(x, y)`
    /// point order: left, up, down, right. Uses the same start and price rules
    /// as [`Self::count`]. Ranks at or above the reported count give `None`.
    /// Checks the start before the rank. Only a valid selection needs storage;
    /// after [`RouteClassError::Capacity`], retry on the same index.
    pub fn select(&self, start: Point, rank: u64) -> Result<Option<Path>, RouteClassError> {
        match &self.0 {
            Storage::Narrow(index) => index.select(start, rank),
            Storage::Wide(index) => index.select(start, rank),
        }
    }
}

/// Half a label. Counts leave eight bits for flags and one for `LARGE`.
trait Word: Copy + Default + Into<u64> {
    const LARGE: u64;
    fn new(value: u64) -> Self;
}

impl Word for u32 {
    const LARGE: u64 = 1 << 23;
    fn new(value: u64) -> Self {
        value as Self
    }
}

impl Word for u64 {
    const LARGE: u64 = 1 << 55;
    fn new(value: u64) -> Self {
        value
    }
}

struct Index<'a, W> {
    grid: &'a Grid,
    goal: Point,
    // Price including the cell's own toll, then `count << 8 | swaps << 4 | steps`.
    // Bit `k` of `steps` is a first step with normal completions; bit `k` of
    // `swaps` forbids the clockwise turn right after it. Price zero is a blocked
    // or unreached cell, or a start whose own toll overflows: never a way through.
    labels: Vec<(W, W)>,
    // A count of `LARGE + n` refers to `large[n]`. For a saturated total,
    // the following entries store one count per set bit of `steps`.
    large: Vec<u64>,
}

/// Monotone radix queue, linked through the unused counts of queued labels.
/// Bucket zero holds `floor`; bucket `b > 0` holds prices whose highest bit
/// differing from `floor` is `b - 1`.
struct Queue {
    // One past the first cell of each bucket; zero is an empty bucket.
    heads: [u64; usize::BITS as usize + 1],
    floor: u64,
}

impl Queue {
    /// Returns the link to store in the count of cell `i`.
    fn push(&mut self, price: u64, i: usize) -> u64 {
        // Only prices that fit a Path reach the queue, even with wide labels.
        let bucket = usize::BITS - ((price ^ self.floor) as usize).leading_zeros();
        std::mem::replace(&mut self.heads[bucket as usize], i as u64 + 1)
    }

    fn pop<W: Word>(&mut self, labels: &mut [(W, W)]) -> Option<usize> {
        if self.heads[0] == 0 {
            if self.heads[1] == 0 {
                self.refill(labels)?;
            } else {
                // Only one price differs from the floor in just the last bit.
                self.floor ^= 1;
                self.heads.swap(0, 1);
            }
        }
        let i = self.heads[0] as usize - 1;
        self.heads[0] = labels[i].1.into();
        Some(i)
    }

    /// Moves the lowest filled bucket down to a floor at its lowest price.
    fn refill<W: Word>(&mut self, labels: &mut [(W, W)]) -> Option<()> {
        let first = std::mem::take(self.heads[2..].iter_mut().find(|head| **head != 0)?);
        let (price, link) = labels[first as usize - 1];
        let mut lowest = price.into();
        let mut highest = lowest;
        let mut next = link.into();
        while next != 0 {
            let (price, link) = labels[next as usize - 1];
            lowest = lowest.min(price.into());
            highest = highest.max(price.into());
            next = link.into();
        }
        self.floor = lowest;
        if lowest == highest {
            self.heads[0] = first;
            return Some(());
        }
        next = first;
        while next != 0 {
            let i = next as usize - 1;
            next = labels[i].1.into();
            labels[i].1 = W::new(self.push(labels[i].0.into(), i));
        }
        Some(())
    }
}

impl<'a, W: Word> Index<'a, W> {
    fn build(grid: &'a Grid, goal: Point) -> Result<Self, RouteClassError> {
        let mut labels = reserved(grid.cell_count())?;
        labels.resize(grid.cell_count(), Default::default());
        let mut out = Self {
            grid,
            goal,
            labels,
            large: vec![],
        };
        let root = grid.index_of(goal).unwrap();
        let price = grid.traversal_costs()[root] as u64;
        out.labels[root].0 = W::new(price);
        if grid.is_unit_cost() {
            // Every new label belongs to the next level.
            let mut next = root as u64 + 1;
            while next != 0 {
                let mut head = std::mem::take(&mut next);
                while head != 0 {
                    let i = head as usize - 1;
                    head = out.state(i);
                    out.settle::<true>(i, |_, j| std::mem::replace(&mut next, j as u64 + 1))?;
                }
            }
        } else if grid.max_assigned_cost() < usize::BITS as usize {
            // The maximum toll is smaller than the ring, so newly queued
            // prices cannot alias the slot currently being settled.
            const SLOTS: usize = usize::BITS as usize;
            let mut heads = [0; SLOTS];
            let mut slot = price as usize;
            heads[slot] = root as u64 + 1;
            let mut pending = 1_usize << slot;
            while pending != 0 {
                let delta = pending.rotate_right(slot as u32).trailing_zeros();
                slot = (slot + delta as usize) % SLOTS;
                pending &= !(1 << slot);
                let mut head = std::mem::take(&mut heads[slot]);
                while head != 0 {
                    let i = head as usize - 1;
                    head = out.state(i);
                    out.settle::<false>(i, |price, j| {
                        let bucket = price as usize % SLOTS;
                        pending |= 1 << bucket;
                        std::mem::replace(&mut heads[bucket], j as u64 + 1)
                    })?;
                }
            }
        } else {
            let mut queue = Queue {
                heads: [0; _],
                floor: 0,
            };
            queue.push(price, root);
            while let Some(i) = queue.pop(&mut out.labels) {
                out.settle::<false>(i, |price, j| queue.push(price, j))?;
            }
        }
        Ok(out)
    }

    fn price(&self, i: usize) -> u64 {
        self.labels[i].0.into()
    }

    fn state(&self, i: usize) -> u64 {
        self.labels[i].1.into()
    }

    fn toll(&self, i: usize) -> u64 {
        self.grid.traversal_costs()[i] as u64
    }

    // A neighbour's reverse label adds its own toll to the settled price.
    // The first offer is therefore minimal, so each cell is queued at most once.
    fn settle<const UNIT: bool>(
        &mut self,
        i: usize,
        mut push: impl FnMut(u64, usize) -> u64,
    ) -> Result<(), RouteClassError> {
        let price = self.price(i);
        let cost = price - if UNIT { 1 } else { self.toll(i) };
        let near = self.around(i);
        let tight = self.visit::<UNIT>(near[0], price, cost, &mut push)
            | self.visit::<UNIT>(near[1], price, cost, &mut push) << 1
            | self.visit::<UNIT>(near[2], price, cost, &mut push) << 2
            | self.visit::<UNIT>(near[3], price, cost, &mut push) << 3;
        self.labels[i].1 = W::new(self.finish::<UNIT>(i, near, cost, tight)?);
        Ok(())
    }

    /// Count and flags of a cell whose cheapest exits have settled.
    #[inline(always)]
    fn finish<const UNIT: bool>(
        &mut self,
        i: usize,
        near: [usize; 4],
        cost: u64,
        tight: u64,
    ) -> Result<u64, RouteClassError> {
        if cost == 0 {
            // Only the goal has nothing left to pay, and one empty completion.
            return Ok(1 << 8);
        }
        if tight.is_power_of_two() {
            // A lone exit cannot start a swap. Its count can be shared even
            // when saturated: excluding the only exit always leaves zero.
            let exit = near[tight.trailing_zeros() as usize & 3];
            return Ok(self.state(exit) >> 8 << 8 | tight);
        }
        // Only the first of two clockwise-adjacent exits can start a swap.
        let pair = match tight {
            0b0011 => Some(0),
            0b0110 => Some(1),
            0b1100 => Some(2),
            0b1001 => Some(3),
            _ => None,
        };
        if let Some(k) = pair {
            let (to, other) = (near[k], near[(k + 1) & 3]);
            let (first, second) = (self.state(to) >> 8, self.state(other) >> 8);
            if first + second < W::LARGE {
                let far = if UNIT {
                    let diagonal = to + other - i;
                    (self.price(diagonal) == cost - 1).then_some(diagonal)
                } else {
                    self.swap(i, near, cost, tight, k)
                };
                let forbidden = far.map_or(0, |far| self.state(far) >> 8);
                let steps = tight ^ u64::from(first == forbidden) << k;
                let swaps = u64::from(far.is_some()) << (k + 4);
                return Ok((first + second - forbidden) << 8 | swaps | steps);
            }
        }
        self.finish_any(i, near, cost, tight)
    }

    /// Combines arbitrary exit sets and stores oversized counts separately.
    #[inline(never)]
    fn finish_any(
        &mut self,
        i: usize,
        near: [usize; 4],
        cost: u64,
        tight: u64,
    ) -> Result<u64, RouteClassError> {
        let (total, flags) = self.first_steps(i, near, cost, tight);
        if total < W::LARGE {
            return Ok(total << 8 | flags);
        }
        let count = W::LARGE + self.large.len() as u64;
        let parts = if total == u64::MAX {
            (flags & 15).count_ones() as usize
        } else {
            0
        };
        self.large.try_reserve(1 + parts)?;
        self.large.push(total);
        if total == u64::MAX {
            for k in (0..4).filter(|k| flags >> k & 1 == 1) {
                let (part, _) = self.first_step(i, near, cost, tight, k);
                self.large.push(part);
            }
        }
        Ok(count << 8 | flags)
    }

    /// Labels a new neighbour; returns one if it lies on a cheapest route.
    #[inline(always)]
    fn visit<const UNIT: bool>(
        &mut self,
        n: usize,
        price: u64,
        cost: u64,
        push: &mut impl FnMut(u64, usize) -> u64,
    ) -> u64 {
        let Some(label) = self.labels.get_mut(n) else {
            return 0;
        };
        let entered = label.0.into();
        if entered == 0 && self.grid.cells()[n] == crate::Cell::Open {
            let next = if UNIT {
                price + 1
            } else {
                let Some(next) = (price as usize).checked_add(self.grid.traversal_costs()[n])
                else {
                    return 0;
                };
                next as u64
            };
            *label = (W::new(next), W::new(push(next, n)));
        }
        u64::from(entered == cost)
    }

    // Up, right, down, left: step `k` turns clockwise into `k + 1`.
    // Missing neighbours are out of range for every cell array.
    fn around(&self, i: usize) -> [usize; 4] {
        let width = self.grid.width();
        let x = i % width;
        [
            i.wrapping_sub(width),
            if x + 1 < width { i + 1 } else { usize::MAX },
            i + width,
            if x > 0 { i - 1 } else { usize::MAX },
        ]
    }

    /// Normal completions and flags of a cell, given which neighbours lie on
    /// a cheapest route.
    fn first_steps(&self, i: usize, near: [usize; 4], cost: u64, tight: u64) -> (u64, u64) {
        let (mut total, mut flags) = (0_u64, 0);
        for k in 0..4 {
            if tight >> k & 1 == 1 {
                let (count, swaps) = self.first_step(i, near, cost, tight, k);
                total = total.saturating_add(count);
                flags |= (u64::from(swaps) << 4 | u64::from(count != 0)) << k;
            }
        }
        (total, flags)
    }

    fn first_step(
        &self,
        i: usize,
        near: [usize; 4],
        cost: u64,
        tight: u64,
        k: usize,
    ) -> (u64, bool) {
        let far = self.swap(i, near, cost, tight, k);
        (self.completions(near[k], (k + 1) & 3, far), far.is_some())
    }

    /// Where the clockwise turn after step `k` leads, if it is swappable.
    fn swap(&self, i: usize, near: [usize; 4], cost: u64, tight: u64, k: usize) -> Option<usize> {
        // A swap needs the square's other corner to be an equal first step.
        let (to, other) = (near[k], near[(k + 1) & 3]);
        if tight >> ((k + 1) & 3) & 1 == 0 || self.toll(to) != self.toll(other) {
            return None;
        }
        let far = to + other - i;
        (self.price(far) == cost - self.toll(to)).then_some(far)
    }

    /// Normal completions from `to`, without a swappable `turn` into `far`.
    fn completions(&self, to: usize, turn: usize, far: Option<usize>) -> u64 {
        let count = self.state(to) >> 8;
        if count < W::LARGE {
            count - far.map_or(0, |far| self.state(far) >> 8)
        } else {
            self.large_completions((count - W::LARGE) as usize, to, turn, far)
        }
    }

    #[cold]
    fn large_completions(&self, at: usize, to: usize, turn: usize, far: Option<usize>) -> u64 {
        match (self.large[at], far) {
            (total, None) => total,
            (u64::MAX, Some(_)) => (0..4)
                .filter(|k| self.state(to) >> k & 1 == 1)
                .zip(&self.large[at + 1..])
                .filter(|&(k, _)| k != turn)
                .fold(0, |sum, (_, &part)| part.saturating_add(sum)),
            (total, Some(far)) => total - self.completions(far, 0, None),
        }
    }

    /// Cost, class count and flags of a start, or `None` when unreachable.
    fn start(&self, start: Point) -> Result<Option<(RouteClassCount, u64)>, RouteClassError> {
        validate_request(self.grid, SearchRequest::new(start, self.goal))
            .map_err(RouteClassError::Endpoint)?;
        let i = self.grid.index_of(start).unwrap();
        let (cost, classes, flags) = if self.price(i) != 0 {
            let cost = self.price(i) - self.toll(i);
            (cost, self.completions(i, 0, None), self.state(i))
        } else {
            // The reverse label includes the start's toll and may overflow
            // even when the free-start price fits. Recover it from the exits.
            let near = self.around(i);
            let prices = near.map(|n| self.labels.get(n).map_or(0, |label| label.0.into()));
            let Some(cost) = prices.into_iter().filter(|&price| price != 0).min() else {
                return Ok(None);
            };
            let tight = (0..4).map(|k| u64::from(prices[k] == cost) << k).sum();
            let (classes, flags) = self.first_steps(i, near, cost, tight);
            (cost, classes, flags)
        };
        let cost = cost as usize;
        Ok(Some((RouteClassCount { cost, classes }, flags)))
    }

    fn count(&self, start: Point) -> Result<Option<RouteClassCount>, RouteClassError> {
        Ok(self.start(start)?.map(|(summary, _)| summary))
    }

    // Clipped blocks can never be skipped by a valid rank, so subtraction
    // below is always exact.
    fn select(&self, start: Point, mut rank: u64) -> Result<Option<Path>, RouteClassError> {
        let Some((summary, mut flags)) = self.start(start)? else {
            return Ok(None);
        };
        if rank >= summary.classes {
            return Ok(None);
        }
        let width = self.grid.width();
        let moves = [width.wrapping_neg(), 1, width, usize::MAX];
        // Manhattan distance and cost divided by the maximum toll both
        // lower-bound the move count; the latter is exact for a unit bound.
        let direct = start.x.abs_diff(self.goal.x) + start.y.abs_diff(self.goal.y);
        let least = summary.cost / self.grid.max_assigned_cost();
        let mut steps = reserved(direct.max(least) + 1)?;
        steps.push(start);
        let mut at = start;
        let mut allowed = 15;
        while flags & 15 != 0 {
            // A normal route always continues, so a lone step is never forbidden.
            let mut k = (flags & 15).trailing_zeros() as usize;
            if !(flags & 15).is_power_of_two() {
                let options = flags & allowed;
                let i = at.y * width + at.x;
                // Left, up, down, right is lexicographic point order.
                for option in [3, 0, 2, 1] {
                    if options >> option & 1 == 0 {
                        continue;
                    }
                    let (to, turn) = (i.wrapping_add(moves[option]), (option + 1) & 3);
                    let swaps = flags >> (option + 4) & 1 == 1;
                    let far = swaps.then(|| to.wrapping_add(moves[turn]));
                    let count = self.completions(to, turn, far);
                    if rank < count {
                        k = option;
                        break;
                    }
                    rank -= count;
                }
            }
            allowed = 15 ^ ((flags >> (k + 4) & 1) << ((k + 1) & 3));
            match k {
                0 => at.y -= 1,
                1 => at.x += 1,
                2 => at.y += 1,
                _ => at.x -= 1,
            }
            flags = self.state(at.y * width + at.x);
            steps.try_reserve(1)?;
            steps.push(at);
        }
        Ok(Some(
            Path::from_steps_with_cost(steps, summary.cost).unwrap(),
        ))
    }
}

#[cfg(test)]
mod tests;
