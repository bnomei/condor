//! Play and identify a simple route exactly two moves late.
//!
//! One unit grid, start and goal per index. Rank the actual move strings in
//! `Grid::neighbors4` order (left, right, up, down), starting at zero. Rebuild
//! after edits. `Some(k)` indexes the first k paths, `None` every u64 rank
//! (including MAX if the count exceeds MAX). Counts report at most k or MAX,
//! with a separate strict excess bit. No work budget or sampling guarantee.
//!
//! Let d be distance to the goal. Each step changes d by one on this bipartite
//! grid. Exactly one step goes farther. The two decreasing runs share only the
//! levels at that step, so the only possible repeats are immediate reversals
//! on its two sides. Never enter the goal with a detour still to spend.
//!
//! A reverse BFS stores two counts per cell: shortest completions, and detours
//! beginning with a closer step. For each arrival add the allowed farther
//! steps separately. Counts are exact below 2^64, with a carry bit from there
//! on. Turning back is excluded by subtracting one exact term from an exact
//! sum, or by adding up the other terms once that sum has carried. Bounded
//! degree gives linear build time and space; either lookup takes linear route
//! time and constant scratch beyond the output.
//!
//! One byte per cell holds the directions that go farther, both carry bits and
//! the walls. A neighbor is closer exactly when its byte points back here. Only
//! the part of the map that such a route can enter is labeled. A closed border
//! around it replaces the edge tests.

use crate::{Cell, Grid, GridSearchError, Path, Point, SearchRequest, search::validate_request};

/// Why [`TwoStepDetours::build`] could not prepare the trip.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum DetourError {
    /// The start or goal is blocked or outside the grid.
    #[error(transparent)]
    Endpoint(GridSearchError),
    /// An open tile has a non-unit entry cost.
    #[error("two-step detours require a unit-cost grid")]
    Weighted,
    /// The index size overflowed or storage could not be reserved.
    #[error("not enough capacity for the detour index")]
    Capacity,
}

/// The number of two-step detours, limited by the requested prefix and `u64::MAX`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DetourCount {
    /// The exact count unless [`Self::clipped`] is true.
    pub value: u64,
    /// True exactly when more than `value` routes exist, even at `u64::MAX`.
    pub clipped: bool,
}

/// Result of identifying a played walk with [`TwoStepDetours::rank`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DetourRank {
    /// Zero-based position in left, right, up, down move order.
    At(u64),
    /// A valid detour beyond the requested prefix or the largest `u64` rank.
    OutsideCap,
    /// The walk is not a simple two-step detour for this trip.
    Invalid,
}

const REACHED: u8 = 1;
const SHORTEST_CARRY: u8 = 1 << 1;
const LATER_CARRY: u8 = 1 << 2;
const WALL: u8 = 1 << 3;
/// The first of one bit per farther neighbor: left, right, up, down.
const LEFT: u8 = 1 << 4;

/// Exact unless it carried. After that only the carry is meaningful.
#[derive(Clone, Copy)]
struct Sum {
    value: u64,
    carry: bool,
}

impl Sum {
    const ZERO: Self = Self {
        value: 0,
        carry: false,
    };

    fn plus(self, other: Self) -> Self {
        let (value, carry) = self.value.overflowing_add(other.value);
        Self {
            value,
            carry: self.carry | other.carry | carry,
        }
    }
}

#[derive(Clone, Copy)]
struct Cursor {
    previous: usize,
    here: usize,
    point: Point,
    spare: bool,
}

/// Simple four-way routes exactly two moves longer than a shortest walk.
///
/// No tile can repeat. Ranks start at zero and compare moves in left, right,
/// up, down order. The index borrows one unit grid for one trip. Rebuild after
/// edits: even a walk that stays valid can change rank.
pub struct TwoStepDetours<'g> {
    // Borrowed so that no edit can outdate the labels.
    _grid: &'g Grid,
    from: Point,
    start: usize,
    goal: usize,
    optimum: usize,
    // First excluded rank, if the caller set one.
    cap: Option<u64>,
    labels: Labels,
}

struct Labels {
    // Top left of the labeled part of the grid.
    low: Point,
    // One closed column between rows, one closed row above and below.
    stride: usize,
    tags: Vec<u8>,
    // Low 64 bits: every shortest count, then every later one. Both halves
    // start at the first real cell.
    counts: Vec<u64>,
    cells: usize,
}

fn filled<T: Clone>(len: usize, value: T) -> Result<Vec<T>, DetourError> {
    let mut all = Vec::new();
    all.try_reserve_exact(len)
        .map_err(|_| DetourError::Capacity)?;
    all.resize(len, value);
    Ok(all)
}

impl Labels {
    /// Nothing reached yet. Both corners belong to the labeled part.
    fn new(grid: &Grid, low: Point, high: Point) -> Result<Self, DetourError> {
        let height = high.y - low.y + 1;
        let stride = high.x - low.x + 2;
        let size = height
            .checked_add(2)
            .and_then(|rows| rows.checked_mul(stride))
            .ok_or(DetourError::Capacity)?;
        let mut tags = filled(size, WALL)?;
        for (row, y) in tags[stride..].chunks_exact_mut(stride).zip(low.y..=high.y) {
            for (tag, cell) in row[1..].iter_mut().zip(&grid.row(y)[low.x..]) {
                *tag = if *cell == Cell::Open { 0 } else { WALL };
            }
        }
        let cells = stride * height - 1;
        let counts = filled(cells.checked_mul(2).ok_or(DetourError::Capacity)?, 0)?;
        Ok(Self {
            low,
            stride,
            tags,
            counts,
            cells,
        })
    }

    fn index_of(&self, point: Point) -> usize {
        (point.y - self.low.y + 1) * self.stride + point.x - self.low.x + 1
    }

    /// Left, right, up, down. Opposites differ in the last bit of the position.
    fn around(&self, at: usize) -> [usize; 4] {
        [at - 1, at + 1, at - self.stride, at + self.stride]
    }

    /// Whether `at` is one step closer than its neighbor in direction `i`.
    fn descends(&self, i: usize, next: usize) -> bool {
        self.tags[next] & LEFT << (i ^ 1) != 0
    }

    fn shortest(&self, at: usize) -> Sum {
        Sum {
            value: self.counts[at - self.stride - 1],
            carry: self.tags[at] & SHORTEST_CARRY != 0,
        }
    }

    fn later(&self, at: usize) -> Sum {
        Sum {
            value: self.counts[self.cells + at - self.stride - 1],
            carry: self.tags[at] & LATER_CARRY != 0,
        }
    }

    /// Reverse BFS until the start's level is complete. Its number, or `None`.
    fn flood(&mut self, start: usize, goal: usize) -> Result<Option<usize>, DetourError> {
        let stride = self.stride;
        let base = stride + 1;
        // Two levels fit unless walls bend them. Slide or grow when they do not.
        // Small maps need no allocation.
        let room = 2 * (stride + self.tags.len() / stride);
        let mut few = [0; 64];
        let mut many;
        let mut queue = &mut few[..];
        if room > queue.len() {
            many = filled(room, 0)?;
            queue = &mut many;
        }
        self.tags[goal] = REACHED;
        self.counts[goal - base] = 1;
        queue[0] = goal;
        let mut level = 0..1;
        let mut optimum = 0;
        while self.tags[start] == 0 {
            if level.is_empty() {
                return Ok(None);
            }
            // At most three new cells each, or four around the goal.
            let most = 3 * level.len() + 1;
            if queue.len() - level.end < most {
                queue.copy_within(level.clone(), 0);
                level = 0..level.len();
                let need = level.end + most;
                if queue.len() < need {
                    let mut more = filled(2 * need, 0)?;
                    more[..level.end].copy_from_slice(&queue[..level.end]);
                    many = more;
                    queue = &mut many;
                }
            }
            let (known, next) = queue.split_at_mut(level.end);
            let known = &known[level.start..];
            let found = self.widen(known, next);
            // Every detour at the goal has nowhere left to go.
            if optimum > 0 {
                self.delay(known);
            }
            level = level.end..level.end + found;
            optimum += 1;
        }
        self.surround(start);
        Ok(Some(optimum))
    }

    /// Label the next level and count its shortest completions.
    fn widen(&mut self, level: &[usize], next: &mut [usize]) -> usize {
        let stride = self.stride;
        let tags = &mut self.tags[..];
        let (shortest, _) = self.counts.split_at_mut(self.cells);
        let mut found = 0;
        for &at in level {
            let here = tags[at];
            // Farther cells inherit both carries: they have at least as many ways.
            let carry = here & (SHORTEST_CARRY | LATER_CARRY);
            let slot = at - stride - 1;
            let ways = shortest[slot];
            let mut away = 0;
            // Written out four times: a loop here costs a third of the build.
            macro_rules! look {
                ($to:expr, $slot:expr, $bit:expr) => {
                    let tag = tags[$to];
                    // Walls and closer cells have a higher bit set.
                    if tag < WALL {
                        away |= $bit;
                        if tag == 0 {
                            shortest[$slot] = ways;
                            tags[$to] = REACHED | carry;
                            next[found] = $to;
                            found += 1;
                        } else if carry == SHORTEST_CARRY | LATER_CARRY {
                            tags[$to] = tag | carry;
                        } else {
                            let (sum, over) = shortest[$slot].overflowing_add(ways);
                            shortest[$slot] = sum;
                            if carry != 0 || over {
                                tags[$to] = tag | carry | u8::from(over) * SHORTEST_CARRY;
                            }
                        }
                    }
                };
            }
            look!(at - 1, slot - 1, LEFT);
            look!(at + 1, slot + 1, LEFT << 1);
            look!(at - stride, slot - stride, LEFT << 2);
            look!(at + stride, slot + stride, LEFT << 3);
            tags[at] = here | away;
        }
        found
    }

    /// Give each farther neighbor every detour that does not turn back to it.
    /// Where that already carried, `widen` has passed the carry on.
    fn delay(&mut self, level: &[usize]) {
        for &at in level {
            let around = self.around(at);
            let tag = self.tags[at];
            let tags = &mut self.tags[..];
            if tag & LATER_CARRY != 0 {
                continue;
            }
            let base = self.stride + 1;
            let (shortest, laters) = self.counts.split_at_mut(self.cells);
            let ways = shortest[at - base];
            let mut total = laters[at - base];
            // With one farther neighbor per axis, each receives the other's
            // contribution. No need to scan all directions twice.
            let exits = tag >> 4;
            if matches!(exits, 0b0101 | 0b0110 | 0b1001 | 0b1010) {
                let x = if tag & LEFT != 0 { at - 1 } else { at + 1 };
                let y = if tag & (LEFT << 2) != 0 {
                    at - self.stride
                } else {
                    at + self.stride
                };
                if (tags[x] | tags[y]) & SHORTEST_CARRY != 0 {
                    self.delay_clipped(at);
                    continue;
                }
                for (to, other) in [(x, y), (y, x)] {
                    let (add, carry) = total.overflowing_add(shortest[other - base] - ways);
                    let (sum, over) = laters[to - base].overflowing_add(add);
                    laters[to - base] = sum;
                    if carry || over {
                        tags[to] |= LATER_CARRY;
                    }
                }
                continue;
            }
            if exits.is_power_of_two() {
                // The only farther step would turn back to the recipient.
                let to = around[exits.trailing_zeros() as usize];
                let (sum, over) = laters[to - base].overflowing_add(total);
                laters[to - base] = sum;
                if over {
                    tags[to] |= LATER_CARRY;
                }
                continue;
            }
            let mut carry = false;
            for (i, to) in around.into_iter().enumerate() {
                if tag & LEFT << i != 0 {
                    let others = shortest[to - base].wrapping_sub(ways);
                    let (sum, over) = total.overflowing_add(others);
                    total = sum;
                    carry |= over | (tags[to] & SHORTEST_CARRY != 0);
                }
            }
            if carry {
                self.delay_clipped(at);
                continue;
            }
            for (i, to) in around.into_iter().enumerate() {
                if tag & LEFT << i != 0 {
                    let others = shortest[to - base] - ways;
                    let (sum, over) = laters[to - base].overflowing_add(total - others);
                    laters[to - base] = sum;
                    if over {
                        tags[to] |= LATER_CARRY;
                    }
                }
            }
        }
    }

    /// The same sums term by term, once some total has carried.
    fn delay_clipped(&mut self, at: usize) {
        for (i, to) in self.around(at).into_iter().enumerate() {
            if self.tags[at] & LEFT << i == 0 {
                continue;
            }
            let sum = self.later(to).plus(self.pending(at, to));
            self.tags[to] |= u8::from(sum.carry) * LATER_CARRY;
            self.counts[self.cells + to - self.stride - 1] = sum.value;
        }
    }

    /// The farther step is still owed. The previous cell cannot be its head.
    fn pending(&self, at: usize, previous: usize) -> Sum {
        let mut count = self.later(at);
        for (i, to) in self.around(at).into_iter().enumerate() {
            if to != previous && self.tags[at] & LEFT << i != 0 {
                count = count.plus(self.away(at, to));
            }
        }
        count
    }

    /// After going farther, the first return to this level must be elsewhere.
    fn away(&self, from: usize, to: usize) -> Sum {
        let all = self.shortest(to);
        if !all.carry {
            return Sum {
                value: all.value - self.shortest(from).value,
                carry: false,
            };
        }
        let mut others = Sum::ZERO;
        for (i, back) in self.around(to).into_iter().enumerate() {
            if back != from && self.descends(i, back) {
                others = others.plus(self.shortest(back));
            }
        }
        others
    }

    /// Count the cells one step farther than the start. Only a route that
    /// leaves the start the wrong way needs them, so nothing else is widened.
    fn surround(&mut self, start: usize) {
        for (i, to) in self.around(start).into_iter().enumerate() {
            if self.tags[to] != 0 {
                continue;
            }
            self.tags[start] |= LEFT << i;
            let mut sum = Sum::ZERO;
            for (i, back) in self.around(to).into_iter().enumerate() {
                if self.tags[back] & REACHED != 0 {
                    self.tags[back] |= LEFT << (i ^ 1);
                    sum = sum.plus(self.shortest(back));
                }
            }
            self.tags[to] = REACHED | (u8::from(sum.carry) * SHORTEST_CARRY);
            self.counts[to - self.stride - 1] = sum.value;
        }
    }
}

// A monotone walk proves the Manhattan bound tight. Getting stuck proves
// nothing: use the usual window and grow it if necessary.
fn monotone(grid: &Grid, mut at: Point, goal: Point) -> bool {
    while at != goal {
        if at.x != goal.x {
            let next = Point::new(if at.x < goal.x { at.x + 1 } else { at.x - 1 }, at.y);
            if grid.is_walkable(next) {
                at = next;
                continue;
            }
        }
        if at.y == goal.y {
            return false;
        }
        at.y = if at.y < goal.y { at.y + 1 } else { at.y - 1 };
        if !grid.is_walkable(at) {
            return false;
        }
    }
    true
}

impl<'g> TwoStepDetours<'g> {
    /// Validate the endpoints, then require unit costs on all open cells.
    /// `Ok(None)` means disconnected. Connected endpoints can have zero
    /// detours, including when start equals goal.
    ///
    /// `Some(k)` admits ranks below `k`, not a work or memory budget. `None`
    /// permits every `u64` rank, including `u64::MAX` if enough walks exist.
    pub fn build(
        grid: &'g Grid,
        start: Point,
        goal: Point,
        cap: Option<u64>,
    ) -> Result<Option<Self>, DetourError> {
        validate_request(grid, SearchRequest::new(start, goal)).map_err(DetourError::Endpoint)?;
        if !grid.is_unit_cost() {
            return Err(DetourError::Weighted);
        }
        // A route of `nearest + 2 * r` steps strays at most r cells beyond the
        // rectangle between its ends. Guess r, and label again if it was low.
        let nearest = start.x.abs_diff(goal.x) + start.y.abs_diff(goal.y);
        let last = Point::new(grid.width() - 1, grid.height() - 1);
        let mut margin = if grid.is_all_open() || monotone(grid, start, goal) {
            1
        } else {
            2 + nearest / 8
        };
        loop {
            let low = Point::new(
                start.x.min(goal.x).saturating_sub(margin),
                start.y.min(goal.y).saturating_sub(margin),
            );
            let high = Point::new(
                start.x.max(goal.x).saturating_add(margin).min(last.x),
                start.y.max(goal.y).saturating_add(margin).min(last.y),
            );
            let whole = low == Point::new(0, 0) && high == last;
            let mut labels = Labels::new(grid, low, high)?;
            let from = labels.index_of(start);
            let to = labels.index_of(goal);
            margin = match labels.flood(from, to)? {
                Some(optimum) if whole || (optimum - nearest) / 2 < margin => {
                    return Ok(Some(Self {
                        _grid: grid,
                        from: start,
                        start: from,
                        goal: to,
                        optimum,
                        cap,
                        labels,
                    }));
                }
                Some(longer) => (longer - nearest) / 2 + 1,
                None if whole => return Ok(None),
                None => usize::MAX,
            };
        }
    }

    /// Number of moves on a shortest route, before adding the two extra moves.
    pub fn optimum(&self) -> usize {
        self.optimum
    }

    /// Count without constructing paths. `Some(0)` still reports whether any exist.
    pub fn count(&self) -> DetourCount {
        let total = self.pending(self.start, self.start);
        let most = self.cap.unwrap_or(u64::MAX);
        DetourCount {
            value: if total.carry {
                most
            } else {
                total.value.min(most)
            },
            clipped: total.carry || total.value > most,
        }
    }

    fn pending(&self, at: usize, previous: usize) -> Sum {
        if at == self.goal {
            Sum::ZERO
        } else {
            self.labels.pending(at, previous)
        }
    }

    fn begin(&self) -> Cursor {
        Cursor {
            previous: self.start,
            here: self.start,
            point: self.from,
            spare: true,
        }
    }

    /// Count completions of an already checked next move, only when needed.
    fn block(&self, cursor: Cursor, next: Cursor) -> Sum {
        match (cursor.spare, next.spare) {
            (true, true) => self.pending(next.here, cursor.here),
            (true, false) => self.labels.away(cursor.here, next.here),
            (false, _) => self.labels.shortest(next.here),
        }
    }

    /// Visit structurally legal next moves in rank order, taking the first match.
    /// A move may have no completions; the caller counts or validates its suffix.
    fn advance(&self, cursor: Cursor, mut take: impl FnMut(Cursor) -> bool) -> Option<Cursor> {
        let Cursor {
            previous,
            here,
            point: Point { x, y },
            spare,
        } = cursor;
        if here == self.goal {
            return None;
        }
        let away = self.labels.tags[here];
        for (i, next) in self.labels.around(here).into_iter().enumerate() {
            let closer = self.labels.descends(i, next);
            if next == previous || !closer && (!spare || away & LEFT << i == 0) {
                continue;
            }
            let point = match i {
                0 => Point::new(x - 1, y),
                1 => Point::new(x + 1, y),
                2 => Point::new(x, y - 1),
                _ => Point::new(x, y + 1),
            };
            let next = Cursor {
                previous: here,
                here: next,
                point,
                spare: spare && closer,
            };
            if take(next) {
                return Some(next);
            }
        }
        None
    }

    /// Absent or capped ranks return `Ok(None)` without allocating. If reserving
    /// the output fails, the caller can retry on this same index.
    pub fn select(&self, rank: u64) -> Result<Option<Path>, std::collections::TryReserveError> {
        if self.cap.is_some_and(|cap| rank >= cap) {
            return Ok(None);
        }
        let total = self.pending(self.start, self.start);
        if !total.carry && rank >= total.value {
            return Ok(None);
        }
        let mut remaining = rank;
        let mut cursor = self.begin();
        let mut steps = Vec::new();
        steps.try_reserve_exact(self.optimum + 3)?;
        steps.push(self.from);
        while cursor.here != self.goal {
            let Some(next) = self.advance(cursor, |next| {
                let size = self.block(cursor, next);
                if size.carry || remaining < size.value {
                    steps.push(next.point);
                    true
                } else {
                    // A skipped block is necessarily exact.
                    remaining -= size.value;
                    false
                }
            }) else {
                return Ok(None);
            };
            cursor = next;
        }
        Ok(Path::from_steps(steps).ok())
    }

    /// Identify a complete point sequence including both endpoints. An invalid
    /// suffix still gives [`DetourRank::Invalid`] after the prefix cap is crossed.
    pub fn rank(&self, steps: &[Point]) -> DetourRank {
        if steps.len() != self.optimum + 3 || steps[0] != self.from {
            return DetourRank::Invalid;
        }
        let mut rank = Sum::ZERO;
        let mut cursor = self.begin();
        for &wanted in &steps[1..] {
            let Some(next) = self.advance(cursor, |next| {
                if wanted == next.point {
                    true
                } else {
                    rank = rank.plus(self.block(cursor, next));
                    false
                }
            }) else {
                return DetourRank::Invalid;
            };
            // Even after passing the cap the rest of the walk must be legal.
            cursor = next;
        }
        if cursor.here != self.goal || cursor.spare {
            DetourRank::Invalid
        } else if rank.carry || self.cap.is_some_and(|cap| rank.value >= cap) {
            DetourRank::OutsideCap
        } else {
            DetourRank::At(rank.value)
        }
    }
}

#[cfg(test)]
mod tests;
