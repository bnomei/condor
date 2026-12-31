//! Batch repair of four-way A* routes to a fixed goal.
//!
//! A change to an equal-cost suffix can change which first step A* chooses
//! farther from the goal. Repair propagates changes to both costs and ties.

use std::{
    cmp::Reverse,
    collections::{BinaryHeap, binary_heap::PeekMut},
    hint::select_unpredictable,
    num::NonZeroUsize,
};

use super::jps_cardinal::manhattan_distance;
use crate::{Cell, Grid, GridEditError, GridSearchError, Path, Point};

/// An owned snapshot of uncapped four-way [`crate::AStar`] walks to one fixed goal.
///
/// [`Self::apply`] updates the snapshot before returning and may rebuild the
/// whole field. Use [`crate::CanonicalAStarField`] for a static map or fresh
/// A* for search budgets and visit counts.
pub struct RepairableAStarField {
    height: usize,
    // Every nontrivial route pays the goal once. The tables use a unit toll;
    // queries restore the actual toll and check for overflow. Zero means closed.
    goal_toll: usize,
    tables: Tables,
}

enum Tables {
    Small(Field<u32, u8>),
    Medium(Field<u32, u16>),
    Narrow(Field<u32, u32>),
    Wide(Field<usize, usize>),
}

macro_rules! each {
    ($tables:expr, $field:ident => $body:expr) => {
        match $tables {
            Tables::Small($field) => $body,
            Tables::Medium($field) => $body,
            Tables::Narrow($field) => $body,
            Tables::Wide($field) => $body,
        }
    };
}

impl RepairableAStarField {
    /// Copies the map for one goal, which may be blocked. An out-of-bounds
    /// goal gives [`GridSearchError::InvalidGoal`]. Build a new field to move
    /// the goal. Later edits to `grid` have no effect on this snapshot.
    pub fn new(grid: &Grid, goal: Point) -> Result<Self, GridSearchError> {
        let root = grid
            .index_of(goal)
            .ok_or(GridSearchError::InvalidGoal { point: goal })?;
        let goal_toll = grid.traversal_cost_at_index(root).unwrap_or(0);
        let tolls = || {
            let cells = grid.cells().iter().zip(grid.traversal_costs());
            cells.map(|(&cell, &toll)| if cell == Cell::Open { toll } else { 0 })
        };
        let width = grid.width();
        let max_toll = grid.max_assigned_cost();
        let tables = if !fits_narrow(grid.cell_count(), max_toll) {
            Tables::Wide(Field::new(tolls(), width, goal, goal_toll > 0))
        } else if max_toll > u16::MAX.into() {
            Tables::Narrow(Field::new(tolls(), width, goal, goal_toll > 0))
        } else if max_toll > u8::MAX.into() {
            Tables::Medium(Field::new(tolls(), width, goal, goal_toll > 0))
        } else {
            Tables::Small(Field::new(tolls(), width, goal, goal_toll > 0))
        };
        Ok(Self {
            height: grid.height(),
            goal_toll,
            tables,
        })
    }

    /// Returns the same ordered steps and cost as fresh uncapped [`crate::AStar`].
    /// Each step pays the entered cell's toll. The start is free. A total of
    /// `usize::MAX` is valid; higher costs and disconnection give `Ok(None)`.
    ///
    /// A blocked or out-of-bounds start gives [`GridSearchError::InvalidStart`]
    /// even if the goal is closed. Otherwise a closed goal gives
    /// [`GridSearchError::InvalidGoal`].
    pub fn query(&self, start: Point) -> Result<Option<Path>, GridSearchError> {
        each!(&self.tables, field => field.query(start, self.goal_toll))
    }

    /// Applies an ordered batch atomically. The last write to each cell wins.
    /// `None` closes a cell; a positive entry cost opens or reprices it.
    /// While the goal is closed, edits still affect start validation.
    /// Reopening the goal rebuilds routes from the updated snapshot.
    ///
    /// The first out-of-bounds edit returns [`GridEditError::OutOfBounds`]
    /// without changing the field.
    pub fn apply(&mut self, edits: &[(Point, Option<NonZeroUsize>)]) -> Result<(), GridEditError> {
        let (width, goal) = each!(&self.tables, field => (field.width, field.goal));
        let height = self.height;
        let mut max_toll = 1;
        let mut goal_toll = self.goal_toll;
        for &(point, toll) in edits {
            if point.x >= width || point.y >= height {
                return Err(GridEditError::OutOfBounds {
                    point,
                    width,
                    height,
                });
            }
            let toll = toll.map_or(0, NonZeroUsize::get);
            if point == goal {
                goal_toll = toll;
            } else {
                max_toll = max_toll.max(toll);
            }
        }
        let mut was_open = std::mem::replace(&mut self.goal_toll, goal_toll) > 0;
        let cells = each!(&self.tables, field => field.cells.len());
        if !matches!(self.tables, Tables::Wide(_)) && !fits_narrow(cells, max_toll) {
            self.tables = Tables::Wide(each!(&self.tables, field => {
                Field::new(field.cells.iter().map(|cell| cell.toll.get()), width, goal, false)
            }));
            was_open = false;
        } else {
            // Widening tolls alone preserves the rows needed for incremental repair.
            let (medium, narrow) = (max_toll > u8::MAX.into(), max_toll > u16::MAX.into());
            match &mut self.tables {
                Tables::Small(field) if narrow => self.tables = Tables::Narrow(field.widen()),
                Tables::Small(field) if medium => self.tables = Tables::Medium(field.widen()),
                Tables::Medium(field) if narrow => self.tables = Tables::Narrow(field.widen()),
                _ => {}
            }
        }
        let open = goal_toll > 0;
        each!(&mut self.tables, field => field.apply(edits, was_open, open));
        Ok(())
    }
}

// Positive tolls make cheapest paths simple. Reserve u32::MAX for unseen cells.
fn fits_narrow(cells: usize, max_toll: usize) -> bool {
    cells
        .checked_mul(max_toll)
        .is_some_and(|bound| bound < u32::MAX as usize)
}

// Table entries for tolls, prices and cell indices.
trait Word: Copy + Ord {
    const MAX: Self;
    // Whether MAX can be a price.
    const WIDE: bool;
    fn pack(value: usize) -> Self;
    fn get(self) -> usize;
}

impl Word for u8 {
    const MAX: Self = u8::MAX;
    const WIDE: bool = false;
    fn pack(value: usize) -> Self {
        value as u8
    }
    fn get(self) -> usize {
        self as usize
    }
}

impl Word for u16 {
    const MAX: Self = u16::MAX;
    const WIDE: bool = false;
    fn pack(value: usize) -> Self {
        value as u16
    }
    fn get(self) -> usize {
        self as usize
    }
}

impl Word for u32 {
    const MAX: Self = u32::MAX;
    const WIDE: bool = false;
    fn pack(value: usize) -> Self {
        value as u32
    }
    fn get(self) -> usize {
        self as usize
    }
}

impl Word for usize {
    const MAX: Self = usize::MAX;
    const WIDE: bool = true;
    fn pack(value: usize) -> Self {
        value
    }
    fn get(self) -> usize {
        self
    }
}

// Where a cell's route goes next, in order of the next cell's index.
const UNSEEN: u8 = 0;
const UP: u8 = 1;
const LEFT: u8 = 2;
const RIGHT: u8 = 3;
const DOWN: u8 = 4;
const ROOT: u8 = 5;
const ARROW: u8 = 7;
// The cell waits at its current price to offer it to its neighbors.
const QUEUED: u8 = 8;
// Its route changed, so cells that already point to it must choose again.
const CHANGED: u8 = 16;

struct Field<W, T> {
    width: usize,
    goal: Point,
    cells: Vec<Ground<T>>,
    // Empty until the goal first opens.
    rows: Vec<Row<W>>,
}

// Packed, so that a wide toll does not pad the arrow.
#[derive(Clone, Copy)]
#[repr(Rust, packed)]
struct Ground<T> {
    // Zero is a wall.
    toll: T,
    arrow: u8,
}

#[derive(Clone, Copy)]
struct Row<W> {
    // Remaining cost excludes this cell's toll. Walls and the goal store zero.
    // In wide tables MAX is also a valid cost; the arrow distinguishes it from
    // an unseen cell. Entering a cell at that cost would overflow.
    cost: W,
    // The cell where the current run of constant cost - h branched off.
    anchor: W,
}

// The price of a cell without a route.
fn unseen<W: Word>(toll: impl Word) -> W {
    if toll.get() == 0 { W::pack(0) } else { W::MAX }
}

impl<W: Word, T: Word> Field<W, T> {
    fn new(tolls: impl Iterator<Item = usize>, width: usize, goal: Point, open: bool) -> Self {
        let root = goal.y * width + goal.x;
        let cells = tolls.map(|toll| Ground {
            toll: T::pack(toll),
            arrow: UNSEEN,
        });
        let mut cells: Vec<_> = cells.collect();
        cells[root].toll = T::pack(1);
        let mut field = Self {
            width,
            goal,
            rows: Vec::new(),
            cells,
        };
        if open {
            field.rebuild();
        }
        field
    }

    fn widen<U: Word>(&mut self) -> Field<W, U> {
        let cells = self.cells.iter().map(|cell| Ground {
            toll: U::pack(cell.toll.get()),
            arrow: cell.arrow,
        });
        Field {
            width: self.width,
            goal: self.goal,
            cells: cells.collect(),
            rows: std::mem::take(&mut self.rows),
        }
    }

    fn query(&self, start: Point, goal_toll: usize) -> Result<Option<Path>, GridSearchError> {
        let mut index = start.y.saturating_mul(self.width).saturating_add(start.x);
        let toll = self.cells.get(index).map_or(0, |cell| cell.toll.get());
        if start.x >= self.width || toll == 0 || (start == self.goal && goal_toll == 0) {
            return Err(GridSearchError::InvalidStart { point: start });
        }
        if goal_toll == 0 {
            return Err(GridSearchError::InvalidGoal { point: self.goal });
        }
        if self.cells[index].arrow == UNSEEN {
            return Ok(None);
        }
        let cost = match self.rows[index].cost.get() {
            0 => 0,
            cost => match (cost - 1).checked_add(goal_toll) {
                Some(cost) => cost,
                None => return Ok(None),
            },
        };
        let mut steps = Vec::with_capacity(manhattan_distance(start, self.goal) + 1);
        let mut point = start;
        let cells = &self.cells[..];
        steps.push(point);
        loop {
            let arrow = cells[index].arrow;
            let (offset, dx, dy) = match arrow {
                LEFT => (-1, -1, 0),
                RIGHT => (1, 1, 0),
                UP => (-(self.width as isize), 0, -1),
                DOWN => (self.width as isize, 0, 1),
                _ => break,
            };
            let mut run = 0;
            while cells[index].arrow == arrow {
                index = index.wrapping_add_signed(offset);
                run += 1;
            }
            let walk = std::iter::repeat_with(|| {
                point.x = point.x.wrapping_add_signed(dx);
                point.y = point.y.wrapping_add_signed(dy);
                point
            });
            steps.extend(walk.take(run));
        }
        Ok(Some(
            Path::from_steps_with_cost(steps, cost).expect("path includes the start"),
        ))
    }

    fn apply(&mut self, edits: &[(Point, Option<NonZeroUsize>)], was_open: bool, open: bool) {
        // The first write records the pre-batch toll. All comparisons below
        // use the final toll, even for cells written more than once.
        let mut written = Vec::with_capacity(edits.len());
        for &(point, toll) in edits {
            let index = point.y * self.width + point.x;
            let toll = T::pack(toll.map_or(0, NonZeroUsize::get));
            let old = self.cells[index].toll;
            if point != self.goal && old != toll {
                self.cells[index].toll = toll;
                written.push((W::pack(index), old));
            }
        }
        if !open {
            // Queries validate starts against `cells` but never read stale rows
            // while the goal is closed. Reopening rebuilds from all pending edits.
            return;
        }
        if !was_open {
            self.rebuild();
            return;
        }

        // Separate work estimates bound invalidation (writes and orphans)
        // and propagation (orphans, seeds and repeated tie comparisons).
        let limit = self.rows.len() / 2 + 256;
        let root = self.root();
        let mut orphans = Orphans {
            last: root,
            count: 0,
        };
        for &(index, old) in &written {
            let index = index.get();
            let toll = self.cells[index].toll;
            if toll.get() == 0 {
                let seen = self.cells[index].arrow != UNSEEN;
                self.cells[index].arrow = UNSEEN;
                self.link(index, seen, &mut orphans);
            }
            if self.cells[index].arrow == UNSEEN {
                self.rows[index].cost = unseen(toll);
            } else if toll > old {
                self.orphan(index, &mut orphans);
            }
        }
        let mut index = root;
        for cursor in 0.. {
            if orphans.count + 6 * written.len() > limit {
                drop(written);
                self.rebuild();
                return;
            }
            if cursor == orphans.count {
                break;
            }
            index = self.rows[index].anchor.get();
            self.rows[index].cost = unseen(self.cells[index].toll);
            self.orphan(index, &mut orphans);
        }

        // Surviving routes pay no increased tolls, so their costs are upper
        // bounds. Seed the flood at the invalidated region's boundary and at edits.
        let mut flood = Flood::new(self);
        let choices = |flood: &Flood<W, T>| {
            let spent = orphans.count + 2 * flood.seeds.len();
            limit.saturating_sub(spent) / 4
        };
        let mut index = root;
        for _ in 0..orphans.count {
            if choices(&flood) == 0 {
                break;
            }
            index = flood.field.rows[index].anchor.get();
            flood.surround(index);
        }
        flood.field.rows[root].anchor = W::pack(root);
        for (index, _) in written {
            flood.surround(index.get());
        }
        flood.choices = choices(&flood);
        if flood.choices == 0 {
            drop(flood);
            self.rebuild();
        } else if let Some(price) = flood.settle::<false>() {
            drop(flood);
            self.resume(price);
        }
    }

    fn root(&self) -> usize {
        self.goal.y * self.width + self.goal.x
    }

    fn rebuild(&mut self) {
        let root = self.root();
        self.rows.clear();
        self.rows.extend(self.cells.iter().map(|cell| Row {
            cost: unseen(cell.toll),
            anchor: W::pack(root),
        }));
        self.cells.iter_mut().for_each(|cell| cell.arrow = UNSEEN);
        self.rows[root].cost = W::pack(0);
        self.cells[root].arrow = ROOT;
        self.flood(vec![Reverse((W::pack(1), W::pack(root)))]);
    }

    // Only strictly cheaper routes are final. A tie at the interrupted price
    // can still change the first step, so discard that entire level too.
    fn resume(&mut self, price: usize) {
        let mut edge = Vec::new();
        for (index, (row, cell)) in self.rows.iter_mut().zip(&mut self.cells).enumerate() {
            let cost = row.cost.get();
            cell.arrow &= ARROW;
            if cost >= price {
                row.cost = unseen(cell.toll);
                cell.arrow = UNSEEN;
            } else if cell.arrow != UNSEEN
                && let Some(next) = cost.checked_add(cell.toll.get())
                && next >= price
            {
                edge.push(Reverse((W::pack(next), W::pack(index))));
            }
        }
        self.flood(edge);
    }

    #[inline(never)]
    fn flood(&mut self, edge: Vec<Reverse<(W, W)>>) {
        let mut flood = Flood::new(self);
        flood.later = edge.into();
        flood.settle::<true>();
    }

    // No arrow crosses a row boundary horizontally, so a matching arrow
    // identifies a true predecessor even without column checks.
    #[inline(always)]
    fn orphan(&mut self, index: usize, orphans: &mut Orphans) {
        for (next, arrow) in [
            (index.wrapping_sub(1), RIGHT),
            (index + 1, LEFT),
            (index.wrapping_sub(self.width), DOWN),
            (index + self.width, UP),
        ] {
            if let Some(cell) = self.cells.get_mut(next) {
                let lost = cell.arrow == arrow;
                cell.arrow = select_unpredictable(lost, UNSEEN, cell.arrow);
                self.link(next, lost, orphans);
            }
        }
    }

    #[inline(always)]
    fn link(&mut self, index: usize, lost: bool, orphans: &mut Orphans) {
        self.rows[orphans.last].anchor = W::pack(index);
        orphans.last = select_unpredictable(lost, index, orphans.last);
        orphans.count += usize::from(lost);
    }
}

struct Board<'a, W, T> {
    width: usize,
    goal: Point,
    cells: &'a mut [Ground<T>],
    rows: &'a mut [Row<W>],
}

impl<W: Word, T: Word> Board<'_, W, T> {
    fn seen(&self, index: usize) -> bool {
        self.cells
            .get(index)
            .is_some_and(|cell| cell.arrow != UNSEEN)
    }

    fn step(&self, index: usize, x: usize, arrow: u8) -> Option<usize> {
        match arrow {
            LEFT => (x > 0).then(|| index - 1),
            RIGHT => (x + 1 < self.width).then(|| index + 1),
            UP => index.checked_sub(self.width),
            _ => Some(index + self.width).filter(|&next| next < self.rows.len()),
        }
    }

    fn follow(&self, index: usize) -> usize {
        match self.cells[index].arrow & ARROW {
            LEFT => index - 1,
            RIGHT => index + 1,
            UP => index - self.width,
            DOWN => index + self.width,
            _ => index,
        }
    }

    // The anchor for a step from `index` away from the goal. A unit cell keeps cost - h.
    // Every other step raises it.
    fn run(&self, index: usize, toll: T) -> W {
        if toll.get() == 1 {
            self.rows[index].anchor
        } else {
            W::pack(index)
        }
    }

    // Whether the arrow leads nearer to the goal.
    fn nearer(&self, index: usize, x: usize, arrow: u8) -> bool {
        let row = self.goal.y * self.width;
        match arrow {
            LEFT => x > self.goal.x,
            RIGHT => x < self.goal.x,
            UP => index >= row + self.width,
            _ => index < row,
        }
    }
}

// Invalidated cells form a list threaded through their unused anchors.
// The goal's anchor holds the head until the repair seeds are collected.
struct Orphans {
    last: usize,
    count: usize,
}

// A settled cell offers its remaining cost plus its own toll to each neighbor.
// Positive tolls put all offers at a given cost before the recipient's turn
// to propagate it, including equal-cost offers that change the chosen arrow.
//
// On a cheapest route of total cost U, the forward A* key is
// (U - (remaining cost - h), h, index), where h is Manhattan distance.
// U cancels when comparing branches. The branch with the worst differing
// key loses: the other branch exposes a better key until the paths rejoin.
struct Flood<'a, W, T> {
    field: Board<'a, W, T>,
    // Far ancestors along the anchors. Stays empty until a climb needs it.
    jumps: Jumps<W>,
    // Anchors followed one by one so far.
    walked: usize,
    // Remaining tie reconsiderations before switching to a partial rebuild.
    choices: usize,
    // Survivors that start a repair, by price and index, sorted once with the cheapest last.
    seeds: Vec<(W, W)>,
    // Queued cells with their columns. Unit cells form the next price level.
    next_level: Vec<(W, W)>,
    // Tolls from 2 to 63 wait in a bucket by the low bits of their price: a set bit in
    // `due` marks one in use, and `spare` keeps emptied buffers.
    soon: [Vec<(W, W)>; 64],
    due: u64,
    spare: Vec<Vec<(W, W)>>,
    // Larger tolls wait here, by price and cell.
    later: BinaryHeap<Reverse<(W, W)>>,
}

#[derive(Clone, Copy)]
struct Settled<W> {
    index: usize,
    price: usize,
    changed: bool,
    run: W,
}

impl<W: Word> Settled<W> {
    fn anchor(self, farther: bool) -> W {
        if farther {
            self.run
        } else {
            W::pack(self.index)
        }
    }
}

impl<'a, W: Word, T: Word> Flood<'a, W, T> {
    fn new(field: &'a mut Field<W, T>) -> Self {
        Self {
            field: Board {
                width: field.width,
                goal: field.goal,
                cells: &mut field.cells,
                rows: &mut field.rows,
            },
            jumps: Jumps {
                far: Vec::new(),
                size: Vec::new(),
                path: Vec::new(),
            },
            walked: 0,
            choices: 0,
            seeds: Vec::new(),
            next_level: Vec::new(),
            soon: std::array::from_fn(|_| Vec::new()),
            due: 0,
            spare: Vec::new(),
            later: BinaryHeap::new(),
        }
    }

    // Queues a cell that still has a route, or else the neighbors that do.
    fn surround(&mut self, index: usize) {
        if self.field.seen(index) {
            self.repeat(index);
            return;
        }
        let width = self.field.width;
        let around = [
            index.wrapping_sub(1),
            index + 1,
            index.wrapping_sub(width),
            index + width,
        ];
        if !around.into_iter().any(|next| self.field.seen(next))
            || self.field.cells[index].toll.get() == 0
        {
            return;
        }
        for next in around {
            if self.field.seen(next)
                && (next.abs_diff(index) == width || next / width == index / width)
            {
                self.repeat(next);
            }
        }
    }

    fn repeat(&mut self, index: usize) {
        let field = &mut self.field;
        let row = field.rows[index];
        if field.cells[index].arrow & QUEUED == 0
            && let Some(price) = row.cost.get().checked_add(field.cells[index].toll.get())
        {
            field.cells[index].arrow |= QUEUED;
            self.seeds.push((W::pack(price), W::pack(index)));
        }
    }

    // Only repairs can leave stale queue entries. When the repair budget
    // runs out, return the next price level for `resume`.
    fn settle<const FIRST: bool>(&mut self) -> Option<usize> {
        let width = self.field.width;
        let goal = self.field.goal;
        let row = goal.y * width;
        let mut price = 0;
        let mut level = Vec::new();
        if !FIRST {
            self.seeds.sort_unstable_by(|a, b| b.cmp(a));
        }
        loop {
            level.clear();
            std::mem::swap(&mut level, &mut self.next_level);
            let mut far = self.later.peek().map(|Reverse((price, _))| price.get());
            if !FIRST && let Some((seed, _)) = self.seeds.last() {
                far = Some(far.map_or(seed.get(), |far| far.min(seed.get())));
            }
            let wait = self.due.rotate_right((price % 64) as u32).trailing_zeros() as usize;
            price = match far {
                _ if !level.is_empty() => price + 1,
                _ if wait < 64 && far.is_none_or(|far| far - price > wait) => price + wait,
                Some(far) => far,
                None => return None,
            };
            if !FIRST && self.choices == 0 {
                return Some(price);
            }
            let bucket = price % 64;
            if self.due & (1 << bucket) != 0 {
                self.due ^= 1 << bucket;
                let mut cells = std::mem::take(&mut self.soon[bucket]);
                level.append(&mut cells);
                self.spare.push(cells);
            }
            while !FIRST
                && let Some((_, index)) = self.seeds.pop_if(|(seed, _)| seed.get() == price)
            {
                level.push((index, W::pack(index.get() % width)));
            }
            while let Some(head) = self.later.peek_mut() {
                if head.0.0.get() != price {
                    break;
                }
                let index = PeekMut::pop(head).0.1;
                level.push((index, W::pack(index.get() % width)));
            }
            for &(index, x) in &level {
                let (index, x) = (index.get(), x.get());
                let cell = self.field.cells[index];
                if !FIRST {
                    if cell.arrow & QUEUED == 0 {
                        // Already settled for less.
                        continue;
                    }
                    self.field.cells[index].arrow = cell.arrow & ARROW;
                }
                let from = Settled {
                    index,
                    price,
                    changed: !FIRST && cell.arrow & CHANGED != 0,
                    run: self.field.run(index, cell.toll),
                };
                if x > 0 {
                    self.offer::<FIRST>(from, (index - 1, x - 1), RIGHT, x <= goal.x);
                }
                if x + 1 < width {
                    self.offer::<FIRST>(from, (index + 1, x + 1), LEFT, x >= goal.x);
                }
                let above = index.wrapping_sub(width);
                self.offer::<FIRST>(from, (above, x), DOWN, index < row + width);
                self.offer::<FIRST>(from, (index + width, x), UP, index >= row);
            }
        }
    }

    #[inline(always)]
    fn offer<const FIRST: bool>(
        &mut self,
        from: Settled<W>,
        (next, x): (usize, usize),
        arrow: u8,
        farther: bool,
    ) {
        let price = from.price;
        let Some(row) = self.field.rows.get_mut(next) else {
            return;
        };
        let known = row.cost.get();
        if price > known {
            return;
        }
        let mut flags = QUEUED | CHANGED;
        let cell = self.field.cells[next];
        let (toll, old) = (cell.toll.get(), cell.arrow);
        if price < known || (W::WIDE && price == usize::MAX && old & ARROW == UNSEEN) {
            row.cost = W::pack(price);
            row.anchor = from.anchor(farther);
            if !self.queue(next, x, price, toll) {
                flags = 0;
            }
        } else {
            if !FIRST && old & ARROW == arrow {
                // A changed suffix can lose a tie even when the next step
                // and price are unchanged. Recheck all equal-cost neighbors.
                if from.changed {
                    row.anchor = from.anchor(farther);
                    self.choose(price, (next, x));
                }
                return;
            }
            let wins = self.beats(
                (from.index, from.anchor(farther)),
                (next, x),
                arrow,
                farther,
            );
            if !wins {
                return;
            }
            if !FIRST && old & QUEUED == 0 && !self.queue(next, x, price, toll) {
                flags = 0;
            }
            self.field.rows[next].anchor = from.anchor(farther);
        }
        self.field.cells[next].arrow = if FIRST { arrow } else { arrow | flags };
    }

    // Returns whether the cell can make offers of its own.
    #[inline(always)]
    fn queue(&mut self, index: usize, x: usize, cost: usize, toll: usize) -> bool {
        let Some(price) = cost.checked_add(toll) else {
            return false;
        };
        if toll == 1 {
            self.next_level.push((W::pack(index), W::pack(x)));
        } else if toll < 64 {
            let bucket = price % 64;
            if self.due & (1 << bucket) == 0 {
                self.due |= 1 << bucket;
                self.soon[bucket] = self.spare.pop().unwrap_or_default();
            }
            self.soon[bucket].push((W::pack(index), W::pack(x)));
        } else {
            self.later.push(Reverse((W::pack(price), W::pack(index))));
        }
        true
    }

    fn choose(&mut self, price: usize, (next, x): (usize, usize)) {
        self.choices = self.choices.saturating_sub(1);
        let old = self.field.cells[next].arrow;
        for arrow in [UP, LEFT, RIGHT, DOWN] {
            if arrow == old & ARROW {
                continue;
            }
            let Some(index) = self.field.step(next, x, arrow) else {
                continue;
            };
            let toll = self.field.cells[index].toll;
            if self.field.rows[index].cost.get().checked_add(toll.get()) == Some(price) {
                let farther = self.field.nearer(next, x, arrow);
                let anchor = if farther {
                    self.field.run(index, toll)
                } else {
                    W::pack(index)
                };
                if self.beats((index, anchor), (next, x), arrow, farther) {
                    self.field.cells[next].arrow = arrow | old & QUEUED;
                    self.field.rows[next].anchor = anchor;
                }
            }
        }
        let toll = self.field.cells[next].toll.get();
        if old & QUEUED != 0 || self.queue(next, x, price, toll) {
            self.field.cells[next].arrow |= QUEUED | CHANGED;
        }
    }

    // Within a shared run, arrow order matches the next cells' row-major order.
    #[inline(always)]
    fn beats(
        &mut self,
        (index, anchor): (usize, W),
        (next, x): (usize, usize),
        arrow: u8,
        farther: bool,
    ) -> bool {
        if anchor == self.field.rows[next].anchor {
            arrow < self.field.cells[next].arrow & ARROW
        } else {
            self.takes_over(index, (next, x), arrow, farther)
        }
    }

    // Whether A* expands `index` before the cell that `next` already points to,
    // given that both offered it the same price.
    fn takes_over(
        &mut self,
        index: usize,
        (next, x): (usize, usize),
        arrow: u8,
        farther: bool,
    ) -> bool {
        let Self {
            field,
            jumps,
            walked,
            ..
        } = self;
        let rows = &field.rows[..];
        let rival = field.follow(next);
        let mut favorite = None;
        if rows[index].cost == rows[rival].cost {
            let against = field.cells[next].arrow & ARROW;
            if rows[index].anchor == rows[rival].anchor {
                // At equal cost the nearer cell ranks first, then the lower index.
                let nearer = field.nearer(next, x, against);
                return if farther == nearer {
                    index < rival
                } else {
                    farther
                };
            }
            // If only one rival chose the shared diagonal, the other already
            // beat that offer. This settles the tie unless an extended run
            // can change the comparison at the split.
            let mine = field.cells[index].arrow & ARROW == against;
            let other = field.cells[rival].arrow & ARROW == arrow;
            if mine != other {
                let better = if other { index } else { rival };
                if rows[better].anchor.get() == field.follow(better) {
                    return other;
                }
                favorite = Some(other);
            }
        }
        // Remaining cost - h never decreases in reverse. The worst key on
        // each branch lies in its first run after the split from the goal.
        let (mut a, mut b) = (index, rival);
        let lift = |cell: usize| {
            let up = rows[cell].anchor.get();
            (up, rows[up].cost)
        };
        let (mut up_a, mut up_b) = (lift(a), lift(b));
        // Allocate the jump table only after a grid's worth of anchor steps.
        let limit = if *walked < rows.len() { usize::MAX } else { 32 };
        let mut steps = 0;
        while up_a.0 != up_b.0 {
            if steps == limit {
                (a, b) = jumps.climb(rows, a, b);
                break;
            }
            steps += 1;
            let first = up_a.1 >= up_b.1;
            if favorite == Some(first) {
                // The branches split below its first run.
                *walked += steps;
                return first;
            }
            if first {
                a = up_a.0;
                up_a = lift(a);
            } else {
                b = up_b.0;
                up_b = lift(b);
            }
        }
        *walked += steps;
        let rank = |index: usize| {
            let point = Point::new(index % field.width, index / field.width);
            let h = manhattan_distance(point, field.goal);
            (Reverse(rows[index].cost.get() - h), h, index)
        };
        rank(a) < rank(b)
    }
}

struct Jumps<W> {
    far: Vec<W>,
    // Zero marks a cell without a jump, one the goal, which is its own anchor. Any
    // other size s passes 2^(s - 1) - 1 anchors.
    size: Vec<u8>,
    path: Vec<W>,
}

impl<W: Word> Jumps<W> {
    fn length(&self, cell: usize) -> usize {
        (1 << (self.size[cell] - 1)) - 1
    }

    // Cache jumps along settled anchors. Jump lengths depend only on depth,
    // so after aligning depths both branches can advance in lockstep.
    fn climb(&mut self, rows: &[Row<W>], a: usize, b: usize) -> (usize, usize) {
        if self.far.is_empty() {
            self.far = vec![W::pack(0); rows.len()];
            self.size = vec![0; rows.len()];
        }
        let up = |cell: usize| rows[cell].anchor.get();
        for mut cell in [a, b] {
            while self.size[cell] == 0 && up(cell) != cell {
                self.path.push(W::pack(cell));
                cell = up(cell);
            }
            if self.size[cell] == 0 {
                (self.far[cell], self.size[cell]) = (W::pack(cell), 1);
            }
            while let Some(cell) = self.path.pop() {
                let cell = cell.get();
                let near = up(cell);
                let far = self.far[near].get();
                // Two jumps of one size in a row merge into the next size.
                (self.far[cell], self.size[cell]) = if self.size[near] == self.size[far] {
                    (self.far[far], self.size[near] + 1)
                } else {
                    (W::pack(near), 2)
                };
            }
        }
        // Only the difference in depth matters, so stop where the jumps meet.
        let (mut far_a, mut far_b) = (a, b);
        let (mut above, mut below) = (0, 0);
        while far_a != far_b {
            if rows[far_a].cost >= rows[far_b].cost {
                above += self.length(far_a);
                far_a = self.far[far_a].get();
            } else {
                below += self.length(far_b);
                far_b = self.far[far_b].get();
            }
        }
        let lift = |mut cell: usize, mut extra: usize| {
            while extra > 0 {
                let length = self.length(cell);
                (cell, extra) = if length <= extra {
                    (self.far[cell].get(), extra - length)
                } else {
                    (up(cell), extra - 1)
                };
            }
            cell
        };
        let mut a = lift(a, above.saturating_sub(below));
        let mut b = lift(b, below.saturating_sub(above));
        while up(a) != up(b) {
            let (x, y) = (self.far[a].get(), self.far[b].get());
            (a, b) = if x != y { (x, y) } else { (up(a), up(b)) };
        }
        (a, b)
    }
}

#[cfg(test)]
mod tests;
