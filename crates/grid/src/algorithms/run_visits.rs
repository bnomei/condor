//! Private candidate: predict A* visits for patrols on one immutable grid.
//!
//! Only a goalward route through unit entries certifies the initial Manhattan
//! estimate. Declines (including time limits) run compact A*. Rebuild on edit.
//! Before promotion require exact steps and expansion parity, plus a measured
//! win including setup, failed probes, output and peak space on device traces.

use std::sync::{
    OnceLock,
    atomic::{AtomicUsize, Ordering::Relaxed},
};

use super::astar_memory::AStarMemory;
use crate::{
    BudgetExhausted, Cell, Grid, Path, Pathfinder, Point, SearchRequest, SearchResult, search,
};

const BITS: usize = usize::BITS as usize;

/// Cells read in the time that a separate rectangle costs besides its cells.
const SETUP: usize = 512;

pub(super) struct RunVisits<'g> {
    grid: &'g Grid,
    /// Built once the trips have read a good part of the grid anyway.
    whole: OnceLock<Area>,
    /// Expense so far, in cells, of trips that read only their own rectangle.
    read: AtomicUsize,
}

/// A rectangle of the grid, seen in each direction that A* may prefer.
struct Area {
    corner: Point,
    width: usize,
    height: usize,
    right: Lines,
    left: OnceLock<Lines>,
    up: OnceLock<Lines>,
}

impl Area {
    fn new(grid: &Grid, corner: Point, width: usize, height: usize) -> Self {
        Self {
            corner,
            width,
            height,
            right: Lines::new(grid, corner, width, height),
            left: OnceLock::new(),
            up: OnceLock::new(),
        }
    }

    fn local(&self, p: Point) -> Point {
        Point::new(p.x - self.corner.x, p.y - self.corner.y)
    }
}

/// Bit masks of the cells that are not unit entries, once for each band of
/// equal lines. The preferred step of A* leads from bit `i` to `i + 1`.
struct Lines {
    /// First line of each band.
    at: Vec<usize>,
    gaps: Vec<usize>,
    /// Words in each line.
    stride: usize,
}

impl Lines {
    /// Rows from left to right.
    fn new(grid: &Grid, corner: Point, width: usize, height: usize) -> Self {
        let stride = width.div_ceil(BITS);
        let mut gaps = vec![0; height * stride];
        for (y, line) in gaps.chunks_mut(stride).enumerate() {
            let from = (corner.y + y) * grid.width() + corner.x;
            let cells = &grid.cells()[from..from + width];
            let costs = &grid.traversal_costs()[from..from + width];
            let words = cells.chunks(BITS).zip(costs.chunks(BITS));
            for ((cells, costs), word) in words.zip(line) {
                // Pass open floor without a branch per cell.
                let walls = cells.iter().fold(0, |any, &cell| any | cell as u8);
                let paid = |costs: &[usize]| costs.iter().fold(0, |any, cost| any | cost ^ 1);
                if walls != Cell::Open as u8 || !grid.is_unit_cost() && paid(costs) != 0 {
                    let cells = cells.iter().zip(costs).rev();
                    *word = cells.fold(0, |word, (&cell, &cost)| {
                        word << 1 | usize::from(cell != Cell::Open || cost != 1)
                    });
                }
            }
        }
        Self::banded(gaps, stride)
    }

    fn banded(mut gaps: Vec<usize>, stride: usize) -> Self {
        let mut at = Vec::new();
        for line in 0..gaps.len() / stride {
            let (from, to) = (line * stride, at.len() * stride);
            if line == 0 || (0..stride).any(|k| gaps[from + k] != gaps[to - stride + k]) {
                gaps.copy_within(from..from + stride, to);
                at.push(line);
            }
        }
        gaps.truncate(at.len() * stride);
        gaps.shrink_to_fit();
        Self { at, gaps, stride }
    }

    /// The same rows from the last bit to the first.
    fn mirrored(&self) -> Self {
        let rows = self.gaps.chunks(self.stride);
        let words = rows.flat_map(|row| row.iter().rev().map(|word| word.reverse_bits()));
        Self {
            at: self.at.clone(),
            gaps: words.collect(),
            stride: self.stride,
        }
    }

    /// Columns, with row `y` at the `y`th bit from the last.
    fn transposed(&self, width: usize, height: usize) -> Self {
        let stride = height.div_ceil(BITS);
        let mut gaps = vec![0; width * stride];
        let ends = self.at[1..].iter().copied().chain([height]);
        for ((&y, end), row) in self.at.iter().zip(ends).zip(self.gaps.chunks(self.stride)) {
            for (k, &word) in row.iter().enumerate() {
                let mut rest = word;
                while rest != 0 {
                    let x = k * BITS + rest.trailing_zeros() as usize;
                    for bit in stride * BITS - end..stride * BITS - y {
                        gaps[x * stride + bit / BITS] |= 1 << (bit % BITS);
                    }
                    rest &= rest - 1;
                }
            }
        }
        Self::banded(gaps, stride)
    }
}

/// Highest position up to `x` in a row where one is known to exist.
fn last(row: &[usize], x: usize) -> usize {
    let mut k = x / BITS;
    let mut word = row[k] & (usize::MAX >> (BITS - 1 - x % BITS));
    while word == 0 {
        k -= 1;
        word = row[k];
    }
    k * BITS + word.ilog2() as usize
}

/// Number of positions from `x` on.
fn count(row: &[usize], x: usize) -> usize {
    let first = row[x / BITS] >> (x % BITS);
    let rest = row[x / BITS + 1..]
        .iter()
        .map(|word| word.count_ones() as usize);
    first.count_ones() as usize + rest.sum::<usize>()
}

impl<'g> RunVisits<'g> {
    pub const CANDIDATE_ID: &'static str = "static-weighted-grid/run-visits";

    pub(super) fn new(grid: &'g Grid) -> Self {
        Self {
            grid,
            whole: OnceLock::new(),
            read: AtomicUsize::new(0),
        }
    }

    pub(super) fn search(&self, request: SearchRequest) -> SearchResult {
        self.predict(request)
            .unwrap_or_else(|| AStarMemory.search(self.grid, request))
    }

    /// Whether taking the first kind of step while possible, and otherwise the
    /// second, leads to the goal through unit entries. Each has a count left.
    fn walk(&self, start: Point, mut first: (usize, isize), mut then: (usize, isize)) -> bool {
        let (cells, costs) = (self.grid.cells(), self.grid.traversal_costs());
        let all_unit = self.grid.is_unit_cost();
        let mut at = start.y * self.grid.width() + start.x;
        let mut step = |(left, by): &mut (usize, isize)| {
            let to = at.wrapping_add_signed(*by);
            let open = *left > 0 && cells[to] == Cell::Open && (all_unit || costs[to] == 1);
            if open {
                at = to;
                *left -= 1;
            }
            open
        };
        while step(&mut first) || step(&mut then) {}
        first.0 + then.0 == 0
    }

    // None says nothing about reachability. An exhausted prediction, in
    // contrast, is the exact expansion error and needs no path allocation.
    pub(super) fn predict(&self, request: SearchRequest) -> Option<SearchResult> {
        let SearchRequest {
            start,
            goal,
            budget,
        } = request;
        let grid = self.grid;
        if budget.max_duration.is_some()
            || !grid.is_walkable(start)
            || grid.traversal_cost(goal) != Some(1)
        {
            return None;
        }

        // On the minimum-estimate plateau, deeper children win, then smaller
        // physical index. Up beats horizontal; horizontal beats down. Make
        // that preferred step local +x, and advance lines along local +y.
        let (dx, dy) = (toward(start.x, goal.x), toward(start.y, goal.y));
        let (width, height) = (start.x.abs_diff(goal.x) + 1, start.y.abs_diff(goal.y) + 1);
        let route = width + height - 1;
        let cut = |visits: usize| {
            let limit = budget.max_expansions?;
            (visits > 1 && limit < visits).then(|| {
                Err(search::budget_error(BudgetExhausted::Expansions {
                    limit,
                    expansions: limit.max(1),
                }))
            })
        };

        // A visit to each cell of any route already exceeds a small cap, and a
        // straight trip has one route. Neither needs an index if a walk arrives.
        let early = cut(route);
        let straight = width == 1 || height == 1;
        if straight || early.is_some() {
            let over = (width - 1, dx);
            let down = (height - 1, dy * grid.width() as isize);
            if self.walk(start, down, over) || !straight && self.walk(start, over, down) {
                return early.or_else(|| {
                    let mut steps = Steps::new(start, route);
                    steps.go(route - 1, dx, dy);
                    Some(steps.found(route))
                });
            }
            if straight {
                return None;
            }
        }

        // A few short trips after an edit do not pay for the whole grid. Let
        // them read only their own rectangles, up to about half that expense.
        let part;
        let cells = width * height + SETUP;
        let area = if self.whole.get().is_none()
            && 2 * (self.read.fetch_add(cells, Relaxed) + cells) <= grid.cell_count()
        {
            let corner = Point::new(start.x.min(goal.x), start.y.min(goal.y));
            part = Area::new(grid, corner, width, height);
            &part
        } else {
            let all = || Area::new(grid, Point::new(0, 0), grid.width(), grid.height());
            self.whole.get_or_init(all)
        };

        // The first cell is bit `lo` of line `from`.
        let (a, b) = (area.local(start), area.local(goal));
        let rows = &area.right;
        let (lines, lo, from, to) = if dy < 0 {
            let columns = || rows.transposed(area.width, area.height);
            let lines = area.up.get_or_init(columns);
            (lines, lines.stride * BITS - 1 - a.y, a.x, b.x)
        } else if dx < 0 {
            let lines = area.left.get_or_init(|| rows.mirrored());
            (lines, lines.stride * BITS - 1 - a.x, a.y, b.y)
        } else {
            (rows, a.x, a.y, b.y)
        };
        let (width, height, across, along) = if dy < 0 {
            (height, width, (0, dy), (dx, 0))
        } else {
            (width, height, (dx, 0), (0, dy))
        };
        let band = |line| lines.at.partition_point(|&at| at <= line) - 1;
        let mut i = band(from);
        // A paid departure is a band of its own.
        let most = i.abs_diff(band(to)) + 2;
        let paid = grid.traversal_cost(start) != Some(1);

        // Reached cells of each band from its first line on, below a line above
        // the start. The equal lines that follow in a band reach the same cells.
        let size = width.div_ceil(BITS);
        let mut tops = Vec::with_capacity(most);
        let mut reached = vec![0; (most + 1) * size];
        reached[0] = 1;
        let mut y = 0;
        while y < height {
            let (above, row) = reached[tops.len() * size..].split_at_mut(size);
            let gaps = &lines.gaps[i * lines.stride..][..lines.stride][lo / BITS..];
            let mut arrived = 0;
            let mut carry = false;
            for (k, (&above, word)) in above.iter().zip(row).enumerate() {
                let high = gaps.get(k + 1).map_or(0, |&word| word << 1);
                let mut free = !(gaps[k] >> (lo % BITS) | high << (BITS - 1 - lo % BITS));
                // Only departure is free, even when its stored toll is MAX.
                free |= usize::from(y == 0 && k == 0);
                if k + 1 == size {
                    free &= usize::MAX >> (size * BITS - width);
                }
                // The carry runs from the first entry to the end of its run.
                let entries = above & free;
                let (sum, a) = free.overflowing_add(entries);
                let (sum, b) = sum.overflowing_add(usize::from(carry));
                carry = a || b;
                *word = free & !sum | entries;
                arrived |= *word;
            }
            if arrived == 0 {
                return None;
            }
            tops.push(y);
            let next = if from < to {
                lines.at.get(i + 1).map_or(height, |&at| at - from)
            } else {
                from + 1 - lines.at[i]
            };
            if y == 0 && paid && next > 1 {
                y = 1;
            } else {
                y = next;
                i = if from < to { i + 1 } else { i.wrapping_sub(1) };
            }
        }
        if reached[(tops.len() + 1) * size - 1] >> ((width - 1) % BITS) == 0 {
            return None;
        }
        if early.is_some() {
            return early;
        }

        // Each exit is reachable. The latest predecessor at or before it
        // must therefore be in its run. All reachable suffixes to the right
        // of that entry, even detached dead ends, have priority over descent.
        let mut exit = width - 1;
        let mut visits = 0;
        let mut turns = Vec::with_capacity(16);
        let mut below = height;
        for (i, &top) in tops.iter().enumerate().rev() {
            let (above, row) = reached[i * size..][..2 * size].split_at(size);
            if below - top > 1 {
                visits += (below - top - 1) * count(row, exit);
            }
            let entry = last(above, exit);
            if entry < exit {
                turns.push((top, exit - entry));
                exit = entry;
            }
            visits += count(row, exit);
            below = top;
        }
        if let Some(cut) = cut(visits) {
            return Some(cut);
        }
        let mut steps = Steps::new(start, route);
        let mut y = 0;
        for &(turn, run) in turns.iter().rev() {
            steps.go(turn - y, along.0, along.1);
            steps.go(run, across.0, across.1);
            y = turn;
        }
        steps.go(height - 1 - y, along.0, along.1);
        Some(steps.found(visits))
    }
}

fn toward(from: usize, to: usize) -> isize {
    (to > from) as isize - (to < from) as isize
}

struct Steps(Vec<Point>);

impl Steps {
    fn new(start: Point, len: usize) -> Self {
        let mut steps = Vec::with_capacity(len);
        steps.push(start);
        Self(steps)
    }

    fn go(&mut self, n: usize, dx: isize, dy: isize) {
        let mut p = self.0[self.0.len() - 1];
        self.0.extend((0..n).map(|_| {
            p = Point::new(p.x.wrapping_add_signed(dx), p.y.wrapping_add_signed(dy));
            p
        }));
    }

    fn found(self, visits: usize) -> SearchResult {
        search::found(Path::from_steps(self.0).expect("includes start"), visits)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AStar, SearchBudget};
    use std::time::Duration;

    #[test]
    fn prediction_counts_dead_ends_before_the_goal() {
        let mut grid = Grid::new(5, 4).unwrap();
        for (x, y) in [(3, 1), (3, 2), (4, 2)] {
            grid.set_cell(Point::new(x, y), Cell::Blocked).unwrap();
        }
        let patrol = RunVisits::new(&grid);
        let trip = SearchRequest::new(Point::new(0, 0), Point::new(4, 3));
        // Eight route cells, plus three dead ends. An eight-visit cap fails.
        for limit in [0, 8, 10, 11] {
            let request = trip.with_budget(SearchBudget::max_expansions(limit));
            let expected = AStar.search(&grid, request);
            assert_eq!(expected.is_ok(), limit == 11);
            assert_eq!(patrol.predict(request), Some(expected));
        }
    }

    #[test]
    fn timed_and_paid_trips_use_search_even_on_a_straight_lane() {
        let mut grid = Grid::new(3, 1).unwrap();
        let trip = SearchRequest::new(Point::new(0, 0), Point::new(2, 0));
        let expired = trip.with_budget(SearchBudget::max_duration(Duration::ZERO));
        let patrol = RunVisits::new(&grid);
        assert_eq!(patrol.predict(expired), None);
        assert_eq!(patrol.search(expired), AStar.search(&grid, expired));

        grid.set_traversal_cost(trip.goal, usize::MAX - 1).unwrap();
        let patrol = RunVisits::new(&grid);
        assert_eq!(patrol.predict(trip), None);
        assert_eq!(patrol.search(trip), AStar.search(&grid, trip));
    }
}
