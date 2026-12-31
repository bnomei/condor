//! Four-way routing across runs of identical rows or columns.
//!
//! The search keeps both sides of each change in walkability or entry cost,
//! plus the rows and columns of the endpoints. Runs between intersections
//! expand back into individual steps when reconstructing the path.

use std::{
    ops::Range,
    sync::{
        OnceLock,
        atomic::{AtomicUsize, Ordering::Relaxed},
    },
};

use super::jps_cardinal::manhattan_distance as distance;
use crate::{
    AStar, Cell, Grid, GridSearchError, Path, Pathfinder, Point, SearchOutcome, SearchRequest,
};

/// Borrows a static grid for repeated queries with varying endpoints.
///
/// Long runs of identical rows or columns let the search skip cells while
/// preserving the exact walk of unlimited [`AStar`], including ties. The view
/// indexes changes in walls and entry costs lazily and can fall back to A*
/// when little can be skipped. Prefer A* for short detours, scattered costs,
/// visit counts or search budgets.
pub struct TerrainSkeleton<'a> {
    grid: &'a Grid,
    /// Grid-wide breaks, initialized when neither a direct walk nor a local window suffices.
    faces: OnceLock<[Vec<usize>; 2]>,
    /// Cumulative area of local windows, not the number of cells expanded.
    spent: AtomicUsize,
}

const BLOCK: usize = 64;

/// Equal blocks need no further checks. Different stored costs behind walls
/// can trigger a closer comparison but do not themselves create a break.
#[inline(always)]
fn same(grid: &Grid, a: Range<usize>, b: Range<usize>) -> bool {
    let (cells, costs) = (grid.cells(), grid.traversal_costs());
    let costs = costs[a.clone()].iter().zip(&costs[b.clone()]);
    let cells = cells[a].iter().zip(&cells[b]);
    (grid.is_unit_cost() || costs.fold(0, |all, (a, b)| all | (a ^ b)) == 0)
        && (grid.is_all_open() || !cells.fold(false, |any, (a, b)| any | (a != b)))
}

/// Both sides of every break between neighboring columns, and between rows, in a
/// part of the board. A single differing cell breaks the whole profile, and walls
/// count too: a run must never jump across one.
fn find_faces(grid: &Grid, [xs, ys]: [Range<usize>; 2]) -> [Vec<usize>; 2] {
    let stride = grid.width();
    let (width, height) = (xs.len(), ys.len());
    let toll = |i: usize| grid.traversal_cost_at_index(i);
    let same = |a: Range<usize>, b: Range<usize>| same(grid, a, b);
    let mut marks = vec![false; width + height];
    let (columns, rows) = marks.split_at_mut(width);
    let mut unmarked = width;
    let mut repeated = true;
    let scanned = if grid.is_unit_cost() && grid.is_all_open() {
        0
    } else {
        height
    };
    for y in 0..scanned {
        let row = (ys.start + y) * stride + xs.start;
        // A repeated row adds neither a row break nor any new column breaks.
        if y > 0 && repeated {
            repeated = same(row..row + width, row - stride..row - stride + width);
            if repeated {
                continue;
            }
        }
        repeated = true;
        for first in (row..row + width).step_by(BLOCK) {
            let last = (first + BLOCK).min(row + width);
            if y > 0 {
                // An equal block repeats the column breaks above it.
                if same(first..last, first - stride..last - stride) {
                    continue;
                }
                repeated = false;
                if !(rows[y - 1] && rows[y]) && (first..last).any(|i| toll(i) != toll(i - stride)) {
                    rows[y - 1] = true;
                    rows[y] = true;
                }
            }
            if unmarked == 0 {
                // Only this row's own break is left to find.
                if y == 0 || rows[y - 1] && rows[y] {
                    break;
                }
                continue;
            }
            // Include the break before the next block, which may be skipped.
            let (from, to) = (first.max(row + 1), (last + 1).min(row + width));
            if from < to && !same(from..to, from - 1..to - 1) {
                let mut before = toll(from - 1);
                for i in from..to {
                    let next = toll(i);
                    if next != before {
                        for column in &mut columns[i - row - 1..=i - row] {
                            unmarked -= usize::from(!*column);
                            *column = true;
                        }
                    }
                    before = next;
                }
            }
        }
    }
    let faces = |marks: &[bool], start: usize| {
        let mut faces = Vec::with_capacity(marks.iter().filter(|&&mark| mark).count());
        faces.extend((0..marks.len()).filter(|&i| marks[i]).map(|i| start + i));
        faces
    };
    [faces(columns, xs.start), faces(rows, ys.start)]
}

/// Returns a window containing all cheapest routes, including ties, if one
/// can be established within an eighth of the grid. `None` means search globally.
fn window(grid: &Grid, start: Point, goal: Point) -> Option<[Range<usize>; 2]> {
    let small = |xs: &Range<usize>, ys: &Range<usize>| xs.len() * ys.len() <= grid.cell_count() / 8;
    let mut xs = start.x.min(goal.x)..start.x.max(goal.x) + 1;
    let mut ys = start.y.min(goal.y)..start.y.max(goal.y) + 1;
    if !small(&xs, &ys) {
        return None;
    }
    // Either walkable one-turn route supplies an upper bound on the cost.
    let turn = |y: usize, x: usize| {
        let level = xs.clone().map(|x| Point::new(x, y));
        let plumb = ys.clone().map(|y| Point::new(x, y));
        let mut sum = 0;
        for p in level.chain(plumb) {
            sum += grid.traversal_cost(p)?;
        }
        // The turn counts twice and the start is free.
        Some(sum - grid.traversal_cost(Point::new(x, y))? - grid.traversal_cost(start)?)
    };
    let routes = [turn(start.y, goal.x), turn(goal.y, start.x)];
    let price = routes.into_iter().flatten().min()?;
    // A detour enters each inner ring at least twice and the outermost once.
    // Even after paying those entries it needs at least Manhattan distance
    // plus one unit step. Keep rings that could still tie the upper bound.
    let mut left = price - distance(start, goal);
    let wider = |xs: &Range<usize>, ys: &Range<usize>, by: usize| {
        [(xs, grid.width()), (ys, grid.height())]
            .map(|(r, size)| r.start.saturating_sub(by)..(r.end + by).min(size))
    };
    loop {
        let [outer_xs, outer_ys] = wider(&xs, &ys, 1);
        let mut low = usize::MAX;
        for y in [outer_ys.start, outer_ys.end - 1] {
            if !ys.contains(&y) {
                let tolls = outer_xs
                    .clone()
                    .filter_map(|x| grid.traversal_cost(Point::new(x, y)));
                low = tolls.fold(low, usize::min);
            }
        }
        for x in [outer_xs.start, outer_xs.end - 1] {
            if !xs.contains(&x) {
                let tolls = ys
                    .clone()
                    .filter_map(|y| grid.traversal_cost(Point::new(x, y)));
                low = tolls.fold(low, usize::min);
            }
        }
        if low >= left {
            return Some([xs, ys]);
        }
        // If the projected area exceeds the cap, switch to the grid-wide index.
        let [far_xs, far_ys] = wider(&xs, &ys, left / (2 * low));
        if !small(&far_xs, &far_ys) {
            return None;
        }
        left = left.saturating_sub(2 * low);
        (xs, ys) = (outer_xs, outer_ys);
    }
}

impl<'a> TerrainSkeleton<'a> {
    /// Borrows the grid without copying or scanning it. Reuse this view until
    /// the next edit, then make a new one on the edited grid.
    #[must_use]
    pub fn new(grid: &'a Grid) -> Self {
        Self {
            grid,
            faces: OnceLock::new(),
            spent: AtomicUsize::new(0),
        }
    }

    /// Returns an owned path, charging for each cell entered after the start.
    /// `Ok(None)` means no route exists or every route costs more than `usize::MAX`.
    /// A blocked or out-of-bounds endpoint is an error, checked start first.
    pub fn query(&self, start: Point, goal: Point) -> Result<Option<Path>, GridSearchError> {
        let grid = self.grid;
        let request = SearchRequest::new(start, goal);
        crate::search::validate_request(grid, request)?;
        if !grid.is_reachable(start, goal) {
            return Ok(None);
        }
        // At unit price a step toward the goal keeps the initial estimate and
        // beats every waiting cell on distance. A* breaks the remaining tie by
        // row, then column. Only allocate if this first descent reaches the goal.
        let descent = std::iter::successors(Some(start), |&p| {
            let unit = |to| (grid.traversal_cost(to) == Some(1)).then_some(to);
            if p.y > goal.y
                && let Some(up) = unit(Point::new(p.x, p.y - 1))
            {
                return Some(up);
            }
            if p.x != goal.x {
                let x = if p.x < goal.x { p.x + 1 } else { p.x - 1 };
                if let Some(side) = unit(Point::new(x, p.y)) {
                    return Some(side);
                }
            }
            if p.y < goal.y {
                unit(Point::new(p.x, p.y + 1))
            } else {
                None
            }
        });
        if grid.is_all_open() && grid.is_unit_cost() || descent.clone().last() == Some(goal) {
            let mut steps = Vec::with_capacity(distance(start, goal) + 1);
            steps.extend(descent);
            return Ok(Some(Path::from_steps(steps).expect("includes start")));
        }
        let digits = packed_digits(grid);
        // Use local breaks only while the accumulated window area is below
        // a quarter of the grid. This threshold affects indexing, not ties.
        if self.faces.get().is_none()
            && digits.is_some()
            && self.spent.load(Relaxed) < grid.cell_count() / 4
            && let Some([xs, ys]) = window(grid, start, goal)
        {
            self.spent.fetch_add(xs.len() * ys.len(), Relaxed);
            let faces = find_faces(grid, [xs.clone(), ys.clone()]);
            return Ok(self.search([xs, ys], &faces, start, goal, digits));
        }
        let all = [0..grid.width(), 0..grid.height()];
        let faces = self.faces.get_or_init(|| find_faces(grid, all.clone()));
        // Use ordinary A* if every row and column is a break, a grid edge
        // or within one line of an endpoint on that axis.
        let near = |p: usize, a: usize, b: usize| p.abs_diff(a) <= 1 || p.abs_diff(b) <= 1;
        let full = |faces: &[usize], size: usize, a: usize, b: usize| {
            faces.len() == size
                || faces.len() + 8 >= size
                    && (1..size - 1).all(|p| near(p, a, b) || faces.binary_search(&p).is_ok())
        };
        if full(&faces[0], grid.width(), start.x, goal.x)
            && full(&faces[1], grid.height(), start.y, goal.y)
        {
            return Ok(match AStar.search(grid, request)? {
                SearchOutcome::Found { path, .. } => Some(path),
                _ => None,
            });
        }
        Ok(self.search(all, faces, start, goal, digits))
    }

    fn search(
        &self,
        part: [Range<usize>; 2],
        faces: &[Vec<usize>; 2],
        start: Point,
        goal: Point,
        digits: Option<usize>,
    ) -> Option<Path> {
        let grid = self.grid;
        // A cheapest route can enter an expensive region on the goal's row
        // or column, away from any break. Add both endpoints. Between lines,
        // identical costs and direction to the goal give the same A* tie order.
        // A turn at an unmarked outer edge would be cheaper one line inward.
        let split = |faces: &[usize], part: Range<usize>, a: usize, b: usize| {
            // Lines count from one. The outer two are walls.
            let mut lines = Vec::with_capacity(faces.len() + 4);
            lines.push(part.start.wrapping_sub(1));
            lines.extend_from_slice(faces);
            lines.push(part.end);
            for p in [a, b] {
                if let Err(at) = lines[1..].binary_search(&p) {
                    lines.insert(at + 1, p);
                }
            }
            lines
        };
        let [xs, ys] = part;
        let xs = split(&faces[0], xs, start.x, goal.x);
        let ys = split(&faces[1], ys, start.y, goal.y);
        let span = grid.width() + grid.height();
        let lines = xs.len().max(ys.len());
        // Each axis needs two slots per line. The remaining bits must hold
        // the Manhattan distance; otherwise use a wider key.
        let fits = |bits: u32, line: u32| 2 * lines <= 1 << line && span < 1 << (bits - 2 * line);
        match digits {
            Some(n) if fits(u32::BITS, SHORT) => {
                // Four base-64 digits bound every price below the 25-bit unseen limit.
                if n <= 4 && grid.max_assigned_cost() <= Compact::TOLL_MASK as usize {
                    Search::<u32, Compact>::run(grid, &xs, &ys, start, goal, n)
                } else {
                    Search::<u32, Packed>::run(grid, &xs, &ys, start, goal, n)
                }
            }
            Some(n) if fits(u64::BITS, LONG) => {
                Search::<u64, Packed>::run(grid, &xs, &ys, start, goal, n)
            }
            _ => Search::<(usize, [usize; 2]), Wide>::run(grid, &xs, &ys, start, goal, DIGITS),
        }
    }
}

/// Directions in the order of the cells they lead to. `3 - way` turns back.
const UP: usize = 0;
const LEFT: usize = 1;
const RIGHT: usize = 2;
const DOWN: usize = 3;

/// Orders events of one estimate like A* orders cells: by distance to the goal,
/// row and column. Lines are two slots apart, which leaves room for the cells
/// between them.
trait Key: Copy + Default + Ord {
    fn new(distance: usize, slot: [usize; 2]) -> Self;
    fn read(self) -> (usize, [usize; 2]);
}

/// Bits for each of the two slots in a key of one word.
const SHORT: u32 = 11;
const LONG: u32 = 20;

impl Key for u32 {
    #[inline(always)]
    fn new(distance: usize, [row, column]: [usize; 2]) -> u32 {
        ((distance << SHORT | row) << SHORT | column) as u32
    }

    #[inline(always)]
    fn read(self) -> (usize, [usize; 2]) {
        let slot = |key: u32| key as usize & ((1 << SHORT) - 1);
        let row = self >> SHORT;
        ((row >> SHORT) as usize, [slot(row), slot(self)])
    }
}

impl Key for u64 {
    #[inline(always)]
    fn new(distance: usize, [row, column]: [usize; 2]) -> u64 {
        (distance as u64) << (2 * LONG) | (row as u64) << LONG | column as u64
    }

    #[inline(always)]
    fn read(self) -> (usize, [usize; 2]) {
        let slot = |key: u64| key as usize & ((1 << LONG) - 1);
        let row = self >> LONG;
        ((row >> LONG) as usize, [slot(row), slot(self)])
    }
}

impl Key for (usize, [usize; 2]) {
    fn new(distance: usize, slot: [usize; 2]) -> Self {
        (distance, slot)
    }

    fn read(self) -> Self {
        self
    }
}

/// Storage and arithmetic for corner costs, parent directions and event indices.
trait Words {
    /// An estimate or the number of an event.
    type Word: Copy + Default;
    /// Crossing of a row and a column. The default is a wall.
    type Corner: Copy + Default;
    /// Encodes an estimate or event index. Apart from the start, each settled
    /// corner can enqueue at most three successors: its parent cannot improve.
    fn word(number: usize) -> Self::Word;
    fn number(word: Self::Word) -> usize;
    fn open(toll: usize) -> Self::Corner;
    fn toll(corner: Self::Corner) -> usize;
    /// Best path cost so far minus one, or a sentinel for an unseen corner.
    fn limit(corner: Self::Corner) -> usize;
    /// Way to the previous corner of the best route.
    fn back(corner: Self::Corner) -> usize;
    fn enter(corner: &mut Self::Corner, limit: usize, back: usize);
    fn add(a: usize, b: usize) -> Option<usize>;
    fn mul(a: usize, b: usize) -> Option<usize>;
}

struct Packed;

/// Limit before the first offer, with two bits left for the way back.
const UNSEEN: u32 = u32::MAX >> 2;

/// Base-64 digits of the highest estimate, if every price fits `Packed`.
fn packed_digits(grid: &Grid) -> Option<usize> {
    // A cheapest path cannot repeat a cell because every entry cost is positive.
    let price = grid.cell_count().checked_mul(grid.max_assigned_cost())?;
    let span = grid.width() + grid.height();
    (price < UNSEEN as usize).then(|| (price + span).ilog2() as usize / 6 + 1)
}

impl Words for Packed {
    type Word = u32;
    type Corner = (u32, u32);

    #[inline(always)]
    fn word(number: usize) -> u32 {
        number as u32
    }

    #[inline(always)]
    fn number(word: u32) -> usize {
        word as usize
    }

    #[inline(always)]
    fn open(toll: usize) -> (u32, u32) {
        (UNSEEN << 2, toll as u32)
    }

    #[inline(always)]
    fn toll((_, toll): (u32, u32)) -> usize {
        toll as usize
    }

    #[inline(always)]
    fn limit((best, _): (u32, u32)) -> usize {
        (best >> 2) as usize
    }

    #[inline(always)]
    fn back((best, _): (u32, u32)) -> usize {
        best as usize % 4
    }

    #[inline(always)]
    fn enter((best, _): &mut (u32, u32), limit: usize, back: usize) {
        *best = (limit as u32) << 2 | back as u32;
    }

    #[inline(always)]
    fn add(a: usize, b: usize) -> Option<usize> {
        Some(a + b)
    }

    #[inline(always)]
    fn mul(a: usize, b: usize) -> Option<usize> {
        Some(a * b)
    }
}

/// From low to high: five toll bits, two for the way back, then the limit.
/// A zero word is a wall. Only open corners start with all limit bits set.
struct Compact;

impl Compact {
    const TOLL_MASK: u32 = 31;
}

impl Words for Compact {
    type Word = u32;
    type Corner = u32;

    fn word(number: usize) -> u32 {
        Packed::word(number)
    }

    fn number(word: u32) -> usize {
        Packed::number(word)
    }

    fn open(toll: usize) -> u32 {
        (u32::MAX << 7) | toll as u32
    }

    fn toll(corner: u32) -> usize {
        (corner & Self::TOLL_MASK) as usize
    }

    fn limit(corner: u32) -> usize {
        (corner >> 7) as usize
    }

    fn back(corner: u32) -> usize {
        (corner >> 5) as usize % 4
    }

    fn enter(corner: &mut u32, limit: usize, back: usize) {
        *corner = (limit as u32) << 7 | (back as u32) << 5 | (*corner & Self::TOLL_MASK);
    }

    fn add(a: usize, b: usize) -> Option<usize> {
        Packed::add(a, b)
    }

    fn mul(a: usize, b: usize) -> Option<usize> {
        Packed::mul(a, b)
    }
}

/// Any price up to `usize::MAX`.
struct Wide;

const DIGITS: usize = usize::BITS.div_ceil(6) as usize;

impl Words for Wide {
    type Word = usize;
    type Corner = (usize, usize, usize);

    fn word(number: usize) -> usize {
        number
    }

    fn number(word: usize) -> usize {
        word
    }

    fn open(toll: usize) -> Self::Corner {
        (usize::MAX, toll, 0)
    }

    fn toll((_, toll, _): Self::Corner) -> usize {
        toll
    }

    fn limit((limit, _, _): Self::Corner) -> usize {
        limit
    }

    fn back((_, _, back): Self::Corner) -> usize {
        back
    }

    fn enter(corner: &mut Self::Corner, limit: usize, back: usize) {
        (corner.0, corner.2) = (limit, back);
    }

    fn add(a: usize, b: usize) -> Option<usize> {
        a.checked_add(b)
    }

    fn mul(a: usize, b: usize) -> Option<usize> {
        a.checked_mul(b)
    }
}

/// An event of a later estimate, and the number of the next one in its list.
struct Link<K, W: Words> {
    key: K,
    estimate: W::Word,
    next: W::Word,
}

struct Search<'a, K, W: Words> {
    grid: &'a Grid,
    /// Columns and rows with lines, between the walls.
    xs: &'a [usize],
    ys: &'a [usize],
    goal: [usize; 2],
    corners: Vec<W::Corner>,
    /// Rows set up so far, from the first to the last. The others look like walls.
    rows: [usize; 2],
    /// Current estimate (`g + h`), which never decreases.
    now: usize,
    /// Events at `now` in reverse tie order, with the next event at the end.
    level: Vec<K>,
    /// Later events wait in a list by the highest base-64 digit in which their
    /// estimate differs from `now`. Numbers count from one, and zero ends a list.
    lists: Vec<[W::Word; 64]>,
    occupied: [u64; DIGITS],
    links: Vec<Link<K, W>>,
    free: W::Word,
}

#[inline(always)]
fn beside([r, c]: [usize; 2], way: usize) -> [usize; 2] {
    match way {
        UP => [r - 1, c],
        LEFT => [r, c - 1],
        RIGHT => [r, c + 1],
        _ => [r + 1, c],
    }
}

#[inline(always)]
fn slot([r, c]: [usize; 2]) -> [usize; 2] {
    [2 * r, 2 * c]
}

impl<'a, K: Key, W: Words> Search<'a, K, W> {
    fn run(
        grid: &'a Grid,
        xs: &'a [usize],
        ys: &'a [usize],
        start: Point,
        goal: Point,
        digits: usize,
    ) -> Option<Path> {
        let find = |p: Point| {
            [(ys, p.y), (xs, p.x)].map(|(lines, p)| lines[1..].binary_search(&p).unwrap() + 1)
        };
        let (first, last) = (find(start), find(goal));
        let h = distance(start, goal);
        let mut search = Search::<K, W> {
            grid,
            xs,
            ys,
            goal: last,
            corners: vec![W::Corner::default(); xs.len() * ys.len()],
            rows: [first[0]; 2],
            now: h,
            level: Vec::with_capacity(64),
            lists: vec![[W::Word::default(); 64]; digits],
            occupied: [0; DIGITS],
            links: Vec::with_capacity(64),
            free: W::Word::default(),
        };
        search.level.push(K::new(h, slot(first)));
        search.set_up(first[0]);
        let id = search.id(first);
        W::enter(&mut search.corners[id], 0, 0);
        let cost = search.settle_goal()?;
        search.level = Vec::new();
        search.links = Vec::new();
        search.lists = Vec::new();

        // Reverse the parent directions in place to emit the path from the start.
        let mut length = 1;
        let mut at = last;
        let mut on = UP;
        while at != first {
            let id = search.id(at);
            let back = W::back(search.corners[id]);
            W::enter(&mut search.corners[id], 0, on);
            length += search.side(at, back).0;
            at = beside(at, back);
            on = 3 - back;
        }
        let mut steps = Vec::with_capacity(length);
        steps.push(start);
        while at != last {
            let to = beside(at, on);
            let [from, end] = [at, to].map(|[r, c]| Point::new(xs[c], ys[r]));
            match on {
                UP => steps.extend((end.y..from.y).rev().map(|y| Point::new(end.x, y))),
                LEFT => steps.extend((end.x..from.x).rev().map(|x| Point::new(x, end.y))),
                RIGHT => steps.extend((from.x + 1..=end.x).map(|x| Point::new(x, end.y))),
                _ => steps.extend((from.y + 1..=end.y).map(|y| Point::new(end.x, y))),
            }
            at = to;
            on = W::back(search.corners[search.id(at)]);
        }
        Some(Path::from_steps_with_cost(steps, cost).expect("nonempty route"))
    }

    #[inline(always)]
    fn id(&self, [r, c]: [usize; 2]) -> usize {
        r * self.xs.len() + c
    }

    /// Length of a run, and whether the goal lies that way. No run passes the
    /// goal, because it has lines.
    #[inline(always)]
    fn side(&self, [r, c]: [usize; 2], way: usize) -> (usize, bool) {
        let step = |lines: &[usize], i: usize| lines[i + 1].wrapping_sub(lines[i]);
        match way {
            UP => (step(self.ys, r - 1), self.goal[0] < r),
            LEFT => (step(self.xs, c - 1), self.goal[1] < c),
            RIGHT => (step(self.xs, c), self.goal[1] > c),
            _ => (step(self.ys, r), self.goal[0] > r),
        }
    }

    fn set_up(&mut self, row: usize) {
        if row == 0 || row + 1 == self.ys.len() {
            return;
        }
        let y = self.ys[row];
        let columns = &self.xs[1..self.xs.len() - 1];
        let line = y * self.grid.width()..(y + 1) * self.grid.width();
        let cells = &self.grid.cells()[line.clone()];
        let costs = &self.grid.traversal_costs()[line];
        for (corner, &x) in self.corners[row * self.xs.len() + 1..]
            .iter_mut()
            .zip(columns)
        {
            if cells[x] == Cell::Open {
                *corner = W::open(costs[x]);
            }
        }
    }

    /// Settles the goal cost or returns `None` when the frontier is exhausted.
    fn settle_goal(&mut self) -> Option<usize> {
        loop {
            while let Some(key) = self.level.pop() {
                let (h, slots) = key.read();
                if h == 0 {
                    return Some(self.now);
                }
                self.visit::<true>(h, slots);
            }
            // Runs that preserve the estimate must follow A* tie order. Other
            // runs can be processed immediately: `offer` compares tied arrivals.
            let mut at = self.advance()?;
            while let Some(link) = self.links.get_mut(W::number(at).wrapping_sub(1)) {
                let key = link.key;
                let next = std::mem::replace(&mut link.next, self.free);
                self.free = at;
                at = next;
                let (h, slots) = key.read();
                // A lower cost recorded since insertion makes this event stale.
                let best = W::limit(self.corners[self.id(slots.map(|slot| slot / 2))]);
                if best != self.now - h - 1 {
                    continue;
                }
                if h == 0 {
                    return Some(self.now);
                }
                if self.visit::<false>(h, slots) {
                    self.level.push(key);
                }
            }
            if self.level.len() > 1 {
                self.level.sort_unstable_by(|a, b| b.cmp(a));
            }
        }
    }

    /// Relaxes outgoing runs. An unordered visit defers runs that preserve the
    /// estimate and returns `true` if the corner needs an ordered visit.
    #[inline(always)]
    fn visit<const ORDERED: bool>(&mut self, h: usize, slots: [usize; 2]) -> bool {
        let g = self.now - h;
        let at = slots.map(|slot| slot / 2);
        let id = self.id(at);
        // Rows next to a corner have to be set up before it makes offers.
        if at[0] == self.rows[0] {
            self.rows[0] -= 1;
            self.set_up(at[0] - 1);
        }
        if at[0] == self.rows[1] {
            self.rows[1] += 1;
            self.set_up(at[0] + 1);
        }
        // Push in reverse row-major order because `level` is a stack.
        self.offer::<DOWN, ORDERED>(at, id, g, h)
            | self.offer::<RIGHT, ORDERED>(at, id, g, h)
            | self.offer::<LEFT, ORDERED>(at, id, g, h)
            | self.offer::<UP, ORDERED>(at, id, g, h)
    }

    /// Offers the corner at the end of a run from `at`, which costs `g`. Tells
    /// whether the offer has to wait for its turn within this estimate.
    #[inline(always)]
    fn offer<const WAY: usize, const ORDERED: bool>(
        &mut self,
        at: [usize; 2],
        id: usize,
        g: usize,
        h: usize,
    ) -> bool {
        let id = match WAY {
            UP => id - self.xs.len(),
            LEFT => id - 1,
            RIGHT => id + 1,
            _ => id + self.xs.len(),
        };
        let corner = self.corners[id];
        // Even one step costs at least one. Equality can still win a tie.
        if g > W::limit(corner) {
            return false;
        }
        let (len, closer) = self.side(at, WAY);
        // A multi-step edge stays in one constant run. One-step edges
        // can cross a price boundary and always pay the destination.
        let toll = W::toll(corner);
        let Some(price) = W::mul(len, toll).and_then(|cost| W::add(g, cost)) else {
            return false;
        };
        // Only a wall beside the start wraps.
        let limit = price.wrapping_sub(1);
        if limit > W::limit(corner) {
            return false;
        }
        let to = beside(at, WAY);
        let to_h = if closer { h - len } else { h + len };
        // A path with a representable total can't have an overflowing lower bound.
        let Some(estimate) = W::add(price, to_h) else {
            return false;
        };
        if limit == W::limit(corner) {
            // On equal cost, compare the cells immediately before the corner.
            // A predecessor closer to the goal has an estimate two lower than
            // one farther away. Direction breaks the remaining tie by row, then column.
            let held = W::back(corner);
            let held_away = self.side(to, held).1;
            let first = (closer, 3 - WAY) < (!held_away, held);
            // An ordered visit cannot displace an earlier arrival at this estimate.
            let arrived = || price - toll + to_h + 1 - 2 * usize::from(held_away) == self.now;
            if first && !(ORDERED && arrived()) {
                W::enter(&mut self.corners[id], limit, 3 - WAY);
            }
            return false;
        }
        let far = K::new(to_h, slot(to));
        if !closer || toll != 1 {
            self.wait(estimate, far);
        } else {
            // Unit steps toward the goal keep the estimate and reduce h.
            // Process the run on the current stack in A* tie order.
            if !ORDERED {
                return true;
            }
            self.level.push(far);
        }
        W::enter(&mut self.corners[id], limit, 3 - WAY);
        false
    }

    /// Digit and list of a later estimate.
    #[inline(always)]
    fn list(&self, estimate: usize) -> [usize; 2] {
        let digit = (estimate ^ self.now | 1).ilog2() as usize / 6;
        [digit, estimate >> (6 * digit) & 63]
    }

    #[inline(always)]
    fn wait(&mut self, estimate: usize, key: K) {
        let [digit, list] = self.list(estimate);
        self.occupied[digit] |= 1 << list;
        let head = &mut self.lists[digit][list];
        let link = Link {
            key,
            estimate: W::word(estimate),
            next: *head,
        };
        if let Some(old) = self.links.get_mut(W::number(self.free).wrapping_sub(1)) {
            *head = self.free;
            self.free = old.next;
            *old = link;
        } else {
            self.links.push(link);
            *head = W::word(self.links.len());
        }
    }

    /// Moves on to the next estimate, if there is one, and takes its events.
    #[inline(never)]
    fn advance(&mut self) -> Option<W::Word> {
        while self.occupied[0] == 0 {
            let digit = self.occupied.iter().position(|&lists| lists != 0)?;
            let list = self.occupied[digit].trailing_zeros() as usize;
            self.occupied[digit] &= self.occupied[digit] - 1;
            let low = 6 * digit;
            self.now = (self.now >> low & !63 | list) << low;
            let mut at = std::mem::take(&mut self.lists[digit][list]);
            while let Some(link) = self.links.get(W::number(at).wrapping_sub(1)) {
                let next = link.next;
                let [digit, list] = self.list(W::number(link.estimate));
                self.occupied[digit] |= 1 << list;
                let head = std::mem::replace(&mut self.lists[digit][list], at);
                self.links[W::number(at) - 1].next = head;
                at = next;
            }
        }
        let list = self.occupied[0].trailing_zeros() as usize;
        self.occupied[0] &= self.occupied[0] - 1;
        self.now = self.now & !63 | list;
        Some(std::mem::take(&mut self.lists[0][list]))
    }
}

#[cfg(test)]
mod tests;
