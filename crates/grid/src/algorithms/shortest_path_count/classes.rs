//! Private candidate: distinct cheapest routes to one fixed goal.
//!
//! A reverse index can count and rank choices for many starts without listing
//! every cheapest path. Four-way steps pay positive entry tolls; the start is
//! free. Two cheapest routes share a class exactly when a sequence of swaps
//! connects them. A swap replaces a two-step corner around a unit square with
//! the other corner, whose middle cell must be open and equally priced.
//!
//! Count one representative per class, saturating at `u64::MAX`. Select only
//! ranks below that count. Invalid endpoints are errors; an invalid rank,
//! disconnection or a cheapest price above `usize::MAX` gives `None`. Rebuild
//! after edits or a goal change. Ranks identify choices only for this request
//! on this snapshot. No disjointness, persistent aisle identity or search budget.
//!
//! Next: replay captured batches on target hardware, including rebuilds and
//! one nearby start. Promote only for a caller needing these swap classes,
//! with exact counts up to saturation and ordered paths checked against the
//! swap graph (`just test-grid-lib shortest_path_count::classes`, family
//! `just test-fast grid_core`). Require a repeatable win over pruning search
//! including construction and output, within frame and peak memory limits.
//!
//! ## Why one representative suffices
//!
//! Orient swaps away from clockwise turns (rows increase downwards). Each
//! rewrite changes signed area in the same direction, so it terminates. Two
//! such turns cannot share an edge: that U would skip two positive tolls
//! by taking the direct step. Disjoint rewrites commute, hence every swap
//! component has exactly one normal route.
//!
//! One count per cell is enough. Arriving at a cell forbids at most its
//! clockwise exit. Turns cannot share an edge, so nothing restricts the routes
//! behind that exit: the forbidden block is the whole count of the exit cell.

use crate::{Grid, GridSearchError, Path, Point, SearchRequest, search::validate_request};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Summary {
    cost: usize,
    classes: u64,
}

/// One immutable snapshot and goal. Only representable `usize` prices count.
enum RouteClasses<'a> {
    /// Eight bytes per cell, when every index and price is known to fit.
    Narrow(Index<'a, u32>),
    Wide(Index<'a, u64>),
}

impl<'a> RouteClasses<'a> {
    const CANDIDATE_ID: &'static str = "static-weighted-grid/distinct-cheapest-route-classes";

    fn build(grid: &'a Grid, goal: Point) -> Result<Self, GridSearchError> {
        if !grid.is_walkable(goal) {
            return Err(GridSearchError::InvalidGoal { point: goal });
        }
        // `large` has at most one total per cell and one part per grid edge.
        let cells = grid.cell_count();
        let highest = grid.max_assigned_cost().checked_mul(cells);
        Ok(
            if cells <= 1 << 21 && highest.is_some_and(|price| u32::try_from(price).is_ok()) {
                Self::Narrow(Index::build(grid, goal))
            } else {
                Self::Wide(Index::build(grid, goal))
            },
        )
    }

    fn count(&self, start: Point) -> Result<Option<Summary>, GridSearchError> {
        match self {
            Self::Narrow(index) => index.count(start),
            Self::Wide(index) => index.count(start),
        }
    }

    /// Zero-based lexicographic (x, y) rank among normal representatives.
    /// Only the first `u64::MAX` are indexed.
    fn select(&self, start: Point, rank: u64) -> Result<Option<Path>, GridSearchError> {
        match self {
            Self::Narrow(index) => index.select(start, rank),
            Self::Wide(index) => index.select(start, rank),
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
    // A count of `LARGE + n` stands for the total in `large[n]`. A clipped
    // total cannot give back a forbidden block, so its parts follow it, one per
    // set bit of `steps`.
    large: Vec<u64>,
}

/// Monotone radix queue, linked through the unused counts of queued labels.
/// Bucket `b` holds prices whose highest bit differing from `floor` is `b - 1`.
struct Queue {
    // One past the first cell of each bucket; zero is an empty bucket.
    heads: [u64; 65],
    floor: u64,
}

impl Queue {
    /// Returns the link to store in the count of cell `i`.
    fn push(&mut self, price: u64, i: usize) -> u64 {
        let bucket = u64::BITS - (price ^ self.floor).leading_zeros();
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
        let first = std::mem::take(self.heads.iter_mut().find(|head| **head != 0)?);
        let (mut lowest, mut highest) = (u64::MAX, 0);
        let mut next = first;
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
    fn build(grid: &'a Grid, goal: Point) -> Self {
        let mut out = Self {
            grid,
            goal,
            labels: vec![Default::default(); grid.cell_count()],
            large: vec![],
        };
        let root = grid.index_of(goal).unwrap();
        let price = grid.traversal_costs()[root] as u64;
        let mut queue = Queue {
            heads: [0; _],
            floor: 0,
        };
        out.labels[root] = (W::new(price), W::new(queue.push(price, root)));
        while let Some(i) = queue.pop(&mut out.labels) {
            out.settle(i, &mut queue);
        }
        out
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

    // Every neighbour is entered at this cell's price, so taking cells in
    // price order makes each first label final and queues each cell once.
    fn settle(&mut self, i: usize, queue: &mut Queue) {
        let price = self.price(i);
        let cost = price - self.toll(i);
        let near = self.around(i);
        // Spelled out: as a loop, this hot path is not reliably unrolled.
        let tight = self.visit(near[0], price, cost, queue)
            | self.visit(near[1], price, cost, queue) << 1
            | self.visit(near[2], price, cost, queue) << 2
            | self.visit(near[3], price, cost, queue) << 3;
        self.labels[i].1 = W::new(self.finish(i, near, cost, tight));
    }

    /// Count and flags of a cell whose cheapest exits have settled.
    fn finish(&mut self, i: usize, near: [usize; 4], cost: u64, tight: u64) -> u64 {
        if cost == 0 {
            // Only the goal has nothing left to pay, and one empty completion.
            return 1 << 8;
        }
        if tight.is_power_of_two() {
            // A lone exit forbids nothing, so its count carries over. Forbidding
            // it later leaves zero, even of a clipped total split elsewhere.
            let exit = near[tight.trailing_zeros() as usize & 3];
            return self.state(exit) >> 8 << 8 | tight;
        }
        // Open floor: two adjacent exits, where only the first can swap.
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
                let far = self.swap(i, near, cost, tight, k);
                let forbidden = far.map_or(0, |far| self.state(far) >> 8);
                let steps = tight ^ u64::from(first == forbidden) << k;
                let swaps = u64::from(far.is_some()) << (k + 4);
                return (first + second - forbidden) << 8 | swaps | steps;
            }
        }
        self.finish_any(i, near, cost, tight)
    }

    /// The general case, kept out of the loop that settles cells.
    #[inline(never)]
    fn finish_any(&mut self, i: usize, near: [usize; 4], cost: u64, tight: u64) -> u64 {
        let (total, flags) = self.first_steps(i, near, cost, tight);
        if total < W::LARGE {
            return total << 8 | flags;
        }
        let count = W::LARGE + self.large.len() as u64;
        self.large.push(total);
        if total == u64::MAX {
            for k in (0..4).filter(|k| flags >> k & 1 == 1) {
                let (part, _) = self.first_step(i, near, cost, tight, k);
                self.large.push(part);
            }
        }
        count << 8 | flags
    }

    /// Labels a new neighbour; returns one if it lies on a cheapest route.
    #[inline(always)]
    fn visit(&mut self, n: usize, price: u64, cost: u64, queue: &mut Queue) -> u64 {
        let Some(label) = self.labels.get_mut(n) else {
            return 0;
        };
        let entered = label.0.into();
        if entered == 0
            && let Some(toll) = self.grid.traversal_cost_at_index(n)
            // A wide label can hold prices that a 32-bit Path cannot return.
            && let Some(next) = (price as usize).checked_add(toll)
        {
            *label = (W::new(next as u64), W::new(queue.push(next as u64, n)));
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
    fn start(&self, start: Point) -> Result<Option<(Summary, u64)>, GridSearchError> {
        validate_request(self.grid, SearchRequest::new(start, self.goal))?;
        let i = self.grid.index_of(start).unwrap();
        let (cost, classes, flags) = if self.price(i) != 0 {
            let cost = self.price(i) - self.toll(i);
            (cost, self.completions(i, 0, None), self.state(i))
        } else {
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
        Ok(Some((Summary { cost, classes }, flags)))
    }

    fn count(&self, start: Point) -> Result<Option<Summary>, GridSearchError> {
        Ok(self.start(start)?.map(|(summary, _)| summary))
    }

    // Clipped blocks can never be skipped by a valid rank, so subtraction
    // below is always exact.
    fn select(&self, start: Point, mut rank: u64) -> Result<Option<Path>, GridSearchError> {
        let Some((summary, mut flags)) = self.start(start)? else {
            return Ok(None);
        };
        if rank >= summary.classes {
            return Ok(None);
        }
        let width = self.grid.width();
        let moves = [width.wrapping_neg(), 1, width, usize::MAX];
        // Neither bound exceeds the route's length. They are exact for direct
        // routes and for maps that never had a toll above one.
        let direct = start.x.abs_diff(self.goal.x) + start.y.abs_diff(self.goal.y);
        let least = summary.cost / self.grid.max_assigned_cost();
        let mut steps = Vec::with_capacity(direct.max(least) + 1);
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
            steps.push(at);
        }
        Ok(Some(
            Path::from_steps_with_cost(steps, summary.cost).unwrap(),
        ))
    }
}

#[cfg(test)]
mod tests;
