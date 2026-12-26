//! Private candidate: eager repair of a canonical A* field.
//!
//! Local edits can cost less to repair than to rebuild for many starts sharing
//! one goal. Own the tolls and finish each batch before read-only queries.
//! Reconsider routes even at unchanged prices: a new tie winner can change
//! steps farther back. Rebuild when damage spreads too far.
//!
//! Match fresh uncapped four-way A* on steps, cost, misses (including overflow)
//! and endpoint errors, not visits or budgets. The fixed goal must be in bounds
//! but can close and reopen. While closed, queries reject invalid starts first,
//! then report an invalid goal. Moving the goal requires a new field.
//!
//! Next: replay captured requests and edits on target hardware. Require parity
//! after every batch (`just test-grid-lib astar_arrow_repair`, family
//! `just test-fast grid_preprocessing`). Promote only for repeatable wins over
//! fresh A* and rebuilt `astar_arrows` including setup, fallback and output,
//! within frame and peak memory limits.

use std::{
    cmp::Reverse,
    collections::{BinaryHeap, binary_heap::PeekMut},
    num::NonZeroUsize,
};

use super::jps_cardinal::manhattan_distance;
use crate::{Cell, Grid, GridEditError, GridSearchError, Path, Point};

pub(super) struct ArrowRepair {
    height: usize,
    // Every nontrivial path pays the goal exactly once. The tables count it as
    // one, so a goal reprice never changes a comparison. Zero while blocked.
    goal_toll: usize,
    tables: Tables,
}

enum Tables {
    Narrow(Field<u32>),
    Wide(Field<usize>),
}

impl ArrowRepair {
    pub const CANDIDATE_ID: &str = "replanning-grid/canonical-astar-repair";

    pub(super) fn new(grid: &Grid, goal: Point) -> Result<Self, GridSearchError> {
        let root = grid
            .index_of(goal)
            .ok_or(GridSearchError::InvalidGoal { point: goal })?;
        let goal_toll = grid.traversal_cost_at_index(root).unwrap_or(0);
        let tolls = || {
            let cells = grid.cells().iter().zip(grid.traversal_costs());
            cells.map(|(&cell, &toll)| if cell == Cell::Open { toll } else { 0 })
        };
        let width = grid.width();
        let tables = if fits_narrow(grid.cell_count(), grid.max_assigned_cost()) {
            Tables::Narrow(Field::new(tolls(), width, goal, goal_toll > 0))
        } else {
            Tables::Wide(Field::new(tolls(), width, goal, goal_toll > 0))
        };
        Ok(Self {
            height: grid.height(),
            goal_toll,
            tables,
        })
    }

    pub(super) fn query(&self, start: Point) -> Result<Option<Path>, GridSearchError> {
        match &self.tables {
            Tables::Narrow(field) => field.query(start, self.goal_toll),
            Tables::Wide(field) => field.query(start, self.goal_toll),
        }
    }

    /// Last write wins. `None` closes; a positive price opens or reprices.
    /// Reject out-of-bounds edits before changing any cell or cached route.
    pub(super) fn apply(
        &mut self,
        edits: &[(Point, Option<NonZeroUsize>)],
    ) -> Result<(), GridEditError> {
        let (width, goal) = match &self.tables {
            Tables::Narrow(field) => (field.width, field.goal),
            Tables::Wide(field) => (field.width, field.goal),
        };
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
        if let Tables::Narrow(field) = &self.tables
            && !fits_narrow(field.rows.len(), max_toll)
        {
            let tolls = field.rows.iter().map(|row| row.toll.get());
            self.tables = Tables::Wide(Field::new(tolls, width, goal, false));
            was_open = false;
        }
        let open = goal_toll > 0;
        match &mut self.tables {
            Tables::Narrow(field) => field.apply(edits, was_open, open),
            Tables::Wide(field) => field.apply(edits, was_open, open),
        }
        Ok(())
    }
}

// A path enters each cell at most once, which bounds every price.
fn fits_narrow(cells: usize, max_toll: usize) -> bool {
    cells
        .checked_mul(max_toll)
        .is_some_and(|bound| bound < u32::MAX as usize)
}

// Table entries for prices and cell indices.
trait Word: Copy + Ord {
    const MAX: Self;
    // Whether MAX can be a price.
    const WIDE: bool;
    fn pack(value: usize) -> Self;
    fn get(self) -> usize;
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

struct Field<W> {
    width: usize,
    goal: Point,
    rows: Vec<Row<W>>,
    arrows: Vec<u8>,
}

#[derive(Clone, Copy)]
struct Row<W> {
    // Zero is a wall.
    toll: W,
    // Price without the cell's own toll. MAX until a route is known. Zero at walls
    // and the goal, which no offer matches. A free start can cost MAX even when
    // entering it would overflow; such a cell makes no offers.
    cost: W,
    // The cell where the current run of constant cost - h branched off.
    anchor: W,
}

impl<W: Word> Row<W> {
    fn forget(&mut self) {
        self.cost = if self.toll.get() == 0 {
            W::pack(0)
        } else {
            W::MAX
        };
    }
}

impl<W: Word> Field<W> {
    fn new(tolls: impl Iterator<Item = usize>, width: usize, goal: Point, open: bool) -> Self {
        let root = goal.y * width + goal.x;
        let rows = tolls.map(|toll| Row {
            toll: W::pack(toll),
            cost: W::MAX,
            anchor: W::pack(root),
        });
        let mut rows: Vec<_> = rows.collect();
        rows[root].toll = W::pack(1);
        let mut field = Self {
            width,
            goal,
            arrows: vec![UNSEEN; rows.len()],
            rows,
        };
        if open {
            field.rebuild();
        }
        field
    }

    fn query(&self, start: Point, goal_toll: usize) -> Result<Option<Path>, GridSearchError> {
        let mut index = start.y.saturating_mul(self.width).saturating_add(start.x);
        let toll = self.rows.get(index).map_or(0, |row| row.toll.get());
        if start.x >= self.width || toll == 0 || (start == self.goal && goal_toll == 0) {
            return Err(GridSearchError::InvalidStart { point: start });
        }
        if goal_toll == 0 {
            return Err(GridSearchError::InvalidGoal { point: self.goal });
        }
        if self.arrows[index] == UNSEEN {
            return Ok(None);
        }
        let cost = match self.rows[index].cost.get() {
            0 => 0,
            cost => match (cost - 1).checked_add(goal_toll) {
                Some(cost) => cost,
                None => return Ok(None),
            },
        };
        // Only a detour outgrows this.
        let mut steps = Vec::with_capacity(manhattan_distance(start, self.goal) + 1);
        let mut point = start;
        steps.push(point);
        loop {
            let arrow = self.arrows[index];
            let (offset, dx, dy) = match arrow {
                LEFT => (-1, -1, 0),
                RIGHT => (1, 1, 0),
                UP => (-(self.width as isize), 0, -1),
                DOWN => (self.width as isize, 0, 1),
                _ => break,
            };
            // Measure each straight run before writing it out.
            let mut run = 0;
            while self.arrows[index] == arrow {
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
        // A cell written twice leaves two entries. The first holds its old toll, and
        // the others at worst repeat an offer or renew a route.
        let mut written = Vec::with_capacity(edits.len());
        for &(point, toll) in edits {
            let index = point.y * self.width + point.x;
            let toll = W::pack(toll.map_or(0, NonZeroUsize::get));
            let row = &mut self.rows[index];
            if point != self.goal && row.toll != toll {
                written.push((index, std::mem::replace(&mut row.toll, toll)));
            }
        }
        if !open {
            return;
        }
        if !was_open {
            self.rebuild();
            return;
        }

        // A rebuild costs less than a repair that touches much of the board. Count the
        // work in cells: six per written cell, one per orphan, two per seed and four
        // per renewed choice. The slack lets tiny boards repair too.
        let limit = self.rows.len() / 2 + 256;
        let mut orphans = Vec::new();
        for &(index, old) in &written {
            let toll = self.rows[index].toll;
            if self.arrows[index] == UNSEEN || toll.get() == 0 {
                if self.arrows[index] != UNSEEN {
                    orphans.push(index);
                }
                self.forget(index);
            } else if toll > old {
                self.orphan(index, &mut orphans);
            }
        }
        let mut cursor = 0;
        loop {
            if orphans.len() + 6 * written.len() > limit {
                self.rebuild();
                return;
            }
            let Some(&index) = orphans.get(cursor) else {
                break;
            };
            self.orphan(index, &mut orphans);
            cursor += 1;
        }

        // Surviving routes avoid every increase, so their prices are upper bounds.
        // Let the survivors around the damage and at discounts repeat their offers.
        let mut spent = orphans.len();
        let mut flood = Flood::new(self);
        for index in orphans.into_iter().chain(written.iter().map(|&(i, _)| i)) {
            if flood.field.arrows[index] != UNSEEN {
                flood.repeat(index);
            } else if flood.field.rows[index].toll.get() > 0 {
                for arrow in [LEFT, RIGHT, UP, DOWN] {
                    if let Some(next) = flood.field.step(index, index % flood.field.width, arrow)
                        && flood.field.arrows[next] != UNSEEN
                    {
                        flood.repeat(next);
                    }
                }
            }
        }
        spent += 2 * flood.seeds.len();
        flood.choices = limit.saturating_sub(spent) / 4;
        if flood.choices == 0 {
            self.rebuild();
        } else if let Some(price) = flood.settle::<false>() {
            self.resume(price);
        }
    }

    fn rebuild(&mut self) {
        self.rows.iter_mut().for_each(Row::forget);
        self.arrows.fill(UNSEEN);
        let root = self.goal.y * self.width + self.goal.x;
        self.rows[root].cost = W::pack(0);
        self.arrows[root] = ROOT;
        self.flood(vec![Reverse((W::pack(1), W::pack(root)))]);
    }

    // Only strictly cheaper routes are final. A tie at the interrupted price
    // can still change the first step, so discard that entire level too.
    fn resume(&mut self, price: usize) {
        let mut edge = Vec::new();
        for (index, (row, arrow)) in self.rows.iter_mut().zip(&mut self.arrows).enumerate() {
            let (toll, cost) = (row.toll.get(), row.cost.get());
            *arrow &= ARROW;
            if cost >= price {
                row.forget();
                *arrow = UNSEEN;
            } else if *arrow != UNSEEN
                && let Some(next) = cost.checked_add(toll)
                && next >= price
            {
                edge.push(Reverse((W::pack(next), W::pack(index))));
            }
        }
        self.flood(edge);
    }

    // Settles every forgotten cell once.
    #[inline(never)]
    fn flood(&mut self, edge: Vec<Reverse<(W, W)>>) {
        let mut flood = Flood::new(self);
        flood.later = edge.into();
        flood.settle::<true>();
    }

    fn forget(&mut self, index: usize) {
        self.arrows[index] = UNSEEN;
        self.rows[index].forget();
    }

    // Forgets the cells that step to `index`. No arrow leaves the grid, so a match
    // is always a neighbor.
    fn orphan(&mut self, index: usize, orphans: &mut Vec<usize>) {
        for (next, arrow) in [
            (index.wrapping_sub(1), RIGHT),
            (index + 1, LEFT),
            (index.wrapping_sub(self.width), DOWN),
            (index + self.width, UP),
        ] {
            if self.arrows.get(next) == Some(&arrow) {
                self.forget(next);
                orphans.push(next);
            }
        }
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
        match self.arrows[index] & ARROW {
            LEFT => index - 1,
            RIGHT => index + 1,
            UP => index - self.width,
            DOWN => index + self.width,
            _ => index,
        }
    }

    // The anchor for a step from `index` away from the goal. A unit cell keeps cost - h.
    // Every other step raises it.
    fn run(&self, index: usize) -> W {
        let row = self.rows[index];
        if row.toll.get() == 1 {
            row.anchor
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

// Settle cells by price including their own toll. Every neighbor receives the
// same offer, so the first offer fixes its cost.
//
// Later equal offers can still take over the arrow. On a cheapest path of price
// U, A* orders by U - (cost - h), then h, then cell index. The order is
// independent of U. Between two common vertices the branch containing the
// worst-ranked interior vertex loses: until the other branch finishes, it always
// exposes a better vertex. All offers to a cell arrive before it settles, so
// its arrow is final before any other cell depends on it.
struct Flood<'a, W> {
    field: &'a mut Field<W>,
    // Depth and a far ancestor along the anchors. Stays empty until a climb needs it.
    jumps: Vec<(W, W)>,
    path: Vec<usize>,
    // Anchors followed one by one so far.
    walked: usize,
    // How many more cells may choose again before a rebuild is cheaper.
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

impl<'a, W: Word> Flood<'a, W> {
    fn new(field: &'a mut Field<W>) -> Self {
        Self {
            field,
            jumps: Vec::new(),
            path: Vec::new(),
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

    // Queues a cell whose route still stands.
    fn repeat(&mut self, index: usize) {
        let field = &mut *self.field;
        let row = field.rows[index];
        if field.arrows[index] & QUEUED == 0
            && let Some(price) = row.cost.get().checked_add(row.toll.get())
        {
            field.arrows[index] |= QUEUED;
            self.seeds.push((W::pack(price), W::pack(index)));
        }
    }

    // A first flood settles every cell once, so it needs no flags. A repair that
    // runs out of choices returns the lowest price it has not settled.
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
                let mut changed = false;
                if !FIRST {
                    let arrow = self.field.arrows[index];
                    if arrow & QUEUED == 0 {
                        // Already settled for less.
                        continue;
                    }
                    self.field.arrows[index] = arrow & ARROW;
                    changed = arrow & CHANGED != 0;
                }
                let from = Settled {
                    index,
                    price,
                    changed,
                    run: self.field.run(index),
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

    // Keep the four probes in the level loop, not behind a call per edge.
    #[inline(always)]
    fn offer<const FIRST: bool>(
        &mut self,
        from: Settled<W>,
        (next, x): (usize, usize),
        arrow: u8,
        farther: bool,
    ) {
        let price = from.price;
        // Past the first and last rows there is nothing to offer to.
        let Some(row) = self.field.rows.get_mut(next) else {
            return;
        };
        let known = row.cost.get();
        if price > known {
            return;
        }
        let mut flags = QUEUED | CHANGED;
        let unseen_max = || self.field.arrows[next] & ARROW == UNSEEN;
        if price < known || (W::WIDE && price == usize::MAX && unseen_max()) {
            row.cost = W::pack(price);
            row.anchor = from.anchor(farther);
            let toll = row.toll.get();
            if !self.queue(next, x, price, toll) {
                flags = 0;
            }
        } else {
            let old = self.field.arrows[next];
            if !FIRST && old & ARROW == arrow {
                // The route behind this arrow changed. A rival it used to beat may win now.
                if from.changed {
                    row.anchor = from.anchor(farther);
                    self.choose(price, (next, x));
                }
                return;
            }
            let toll = row.toll.get();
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
        self.field.arrows[next] = if FIRST { arrow } else { arrow | flags };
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
        let old = self.field.arrows[next];
        for arrow in [UP, LEFT, RIGHT, DOWN] {
            if arrow == old & ARROW {
                continue;
            }
            let Some(index) = self.field.step(next, x, arrow) else {
                continue;
            };
            let row = self.field.rows[index];
            if row.cost.get().checked_add(row.toll.get()) == Some(price) {
                let farther = self.field.nearer(next, x, arrow);
                let anchor = if farther {
                    self.field.run(index)
                } else {
                    W::pack(index)
                };
                if self.beats((index, anchor), (next, x), arrow, farther) {
                    self.field.arrows[next] = arrow | old & QUEUED;
                    self.field.rows[next].anchor = anchor;
                }
            }
        }
        let toll = self.field.rows[next].toll.get();
        if old & QUEUED != 0 || self.queue(next, x, price, toll) {
            self.field.arrows[next] |= QUEUED | CHANGED;
        }
    }

    // Most ties stay within one run, where the lower index ranks first.
    #[inline(always)]
    fn beats(
        &mut self,
        (index, anchor): (usize, W),
        (next, x): (usize, usize),
        arrow: u8,
        farther: bool,
    ) -> bool {
        if anchor == self.field.rows[next].anchor {
            arrow < self.field.arrows[next] & ARROW
        } else {
            self.takes_over(index, (next, x), farther)
        }
    }

    // Whether A* expands `index` before the cell that `next` already points to,
    // given that both offered it the same price.
    fn takes_over(&mut self, index: usize, (next, x): (usize, usize), farther: bool) -> bool {
        let Self {
            field,
            jumps,
            path,
            walked,
            ..
        } = self;
        let rows = &field.rows[..];
        let rival = field.follow(next);
        let mut favorite = None;
        if rows[index].cost == rows[rival].cost {
            if rows[index].anchor == rows[rival].anchor {
                // At equal cost the nearer cell ranks first, then the lower index.
                let nearer = field.nearer(next, x, field.arrows[next] & ARROW);
                return if farther == nearer {
                    index < rival
                } else {
                    farther
                };
            }
            // Rivals on a corner share a diagonal cell, which offered both the same price.
            // If just one took it, the other found a better branch. That branch still goes
            // first unless its last step extended the run that decides this tie too.
            let shared = index + rival - next;
            let (mine, other) = (field.follow(index), field.follow(rival));
            if other == shared && mine != shared {
                if rows[index].anchor.get() == mine {
                    return true;
                }
                favorite = Some(index);
            } else if mine == shared && other != shared {
                if rows[rival].anchor.get() == other {
                    return false;
                }
                favorite = Some(rival);
            }
        }
        // Cost - h never falls away from the goal, so each branch is worst in its first
        // run after the two split. Lift both cells until their runs share an anchor.
        let (mut a, mut b) = (index, rival);
        // Jumps need a table, so wait until single steps add up to one per cell.
        let limit = if *walked < rows.len() { usize::MAX } else { 32 };
        let mut steps = 0;
        while rows[a].anchor != rows[b].anchor {
            if steps == limit {
                (a, b) = climb(rows, jumps, path, a, b);
                break;
            }
            steps += 1;
            let (up_a, up_b) = (rows[a].anchor.get(), rows[b].anchor.get());
            let (branch, up) = if rows[up_a].cost >= rows[up_b].cost {
                (&mut a, up_a)
            } else {
                (&mut b, up_b)
            };
            if Some(*branch) == favorite {
                // The branches split below its first run.
                *walked += steps;
                return *branch == index;
            }
            *branch = up;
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

// Finishes a long climb in logarithmic steps. Uniform heavy ground with scattered
// walls has many ties between branches that split near the goal. A jump's length
// depends only on its depth, so cells at equal depth can compare jumps.
fn climb<W: Word>(
    rows: &[Row<W>],
    jumps: &mut Vec<(W, W)>,
    path: &mut Vec<usize>,
    a: usize,
    b: usize,
) -> (usize, usize) {
    // Zero depth marks a cell without a jump. The goal is its own anchor.
    jumps.resize(rows.len(), (W::pack(0), W::pack(0)));
    let up = |cell: usize| rows[cell].anchor.get();
    for mut cell in [a, b] {
        while jumps[cell].0.get() == 0 && up(cell) != cell {
            path.push(cell);
            cell = up(cell);
        }
        if jumps[cell].0.get() == 0 {
            jumps[cell] = (W::pack(1), W::pack(cell));
        }
        while let Some(cell) = path.pop() {
            let (depth, far) = jumps[up(cell)];
            let (far_depth, farther) = jumps[far.get()];
            let even = depth.get() + jumps[farther.get()].0.get() == 2 * far_depth.get();
            let jump = if even { farther } else { rows[cell].anchor };
            jumps[cell] = (W::pack(depth.get() + 1), jump);
        }
    }
    let lift = |mut cell: usize, depth| {
        while jumps[cell].0 > depth {
            let far = jumps[cell].1.get();
            cell = if jumps[far].0 >= depth { far } else { up(cell) };
        }
        cell
    };
    let (mut a, mut b) = (lift(a, jumps[b].0), lift(b, jumps[a].0));
    while up(a) != up(b) {
        let (x, y) = (jumps[a].1.get(), jumps[b].1.get());
        (a, b) = if x != y { (x, y) } else { (up(a), up(b)) };
    }
    (a, b)
}

#[cfg(test)]
mod tests;
