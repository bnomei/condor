//! Reverse search for four-way routes that preserve forward A* tie choices.

use std::{cmp::Reverse, collections::BinaryHeap, hint::select_unpredictable, ops::Range};

use super::{bfs::bfs_stride, jps_cardinal::manhattan_distance};
use crate::{Cell, Grid, GridSearchError, Path, Point};

pub(crate) mod load_split;
pub(crate) mod toll_windows;

/// An owned snapshot of uncapped four-way [`crate::AStar`] routes to one goal.
///
/// The field keeps its original routes even if the grid changes or is dropped.
/// Rebuild to use new costs, obstacles or a different goal. For batches of
/// edits to a fixed-goal map, see [`crate::RepairableAStarField`]. Use fresh
/// A* for search budgets and visit counts.
pub struct CanonicalAStarField {
    width: usize,
    height: usize,
    goal: Point,
    costs: Costs,
    arrows: Arrows,
}

enum Costs {
    // With one non-goal toll, the step count and goal toll determine the cost.
    Uniform { goal: usize, toll: usize },
    Narrow(Vec<u32>),
    Wide(Vec<usize>),
}

impl CanonicalAStarField {
    /// Prepares all starts. A blocked or out-of-bounds goal gives
    /// [`GridSearchError::InvalidGoal`].
    pub fn new(grid: &Grid, goal: Point) -> Result<Self, GridSearchError> {
        if !grid.is_walkable(goal) {
            return Err(GridSearchError::InvalidGoal { point: goal });
        }
        let mut arrows = Arrows::unseen(grid, goal);
        // Positive tolls make cheapest paths simple. One toll per cell bounds
        // the total cost even when an offer includes the start's toll.
        let bound = arrows.codes.len().checked_mul(grid.max_assigned_cost());
        let costs = match uniform_toll(grid, goal) {
            Some(toll) if bound.is_some() => {
                let (_, offers) = arrows.settle_straight(grid, goal);
                flood_uniform(&mut arrows, &offers, toll);
                let goal = grid.traversal_cost(goal).expect("walkable goal");
                Costs::Uniform { goal, toll }
            }
            _ if bound.is_some_and(|bound| bound < u32::MAX as usize) => {
                Costs::Narrow(flood_priced(grid, goal, &mut arrows))
            }
            _ => Costs::Wide(flood_priced(grid, goal, &mut arrows)),
        };
        Ok(Self {
            width: grid.width(),
            height: grid.height(),
            goal,
            costs,
            arrows,
        })
    }

    /// Returns the same ordered steps and cost as uncapped [`crate::AStar`],
    /// including ties on weighted grids. Each step pays the entered cell's
    /// toll; starting at the goal costs zero. A total of `usize::MAX` is valid.
    /// Higher costs and disconnection give `Ok(None)`. A blocked or out-of-bounds
    /// start gives [`GridSearchError::InvalidStart`].
    pub fn query(&self, start: Point) -> Result<Option<Path>, GridSearchError> {
        if start.x >= self.width || start.y >= self.height {
            return Err(GridSearchError::InvalidStart { point: start });
        }
        let index = start.y * self.arrows.stride + start.x;
        match self.arrows.codes[index] & ARROW {
            BLOCKED => return Err(GridSearchError::InvalidStart { point: start }),
            UNSEEN => return Ok(None),
            _ => {}
        }
        let direct = manhattan_distance(start, self.goal);
        let slack = match self.costs {
            Costs::Uniform { .. } => 0,
            _ => direct / 4,
        };
        let mut steps = Vec::with_capacity(direct + slack + 1);
        steps.push(start);
        self.arrows.append_route(index, &mut steps);
        let cost = match &self.costs {
            Costs::Uniform { goal, toll } => match steps.len() {
                1 => 0,
                len => goal + (len - 2) * toll,
            },
            Costs::Narrow(costs) => costs[index] as usize,
            Costs::Wide(costs) => costs[index],
        };
        let path = Path::from_steps_with_cost(steps, cost);
        Ok(Some(path.expect("path includes the start")))
    }
}

// All nontrivial routes pay the goal once, so its toll need not match the rest.
fn uniform_toll(grid: &Grid, goal: Point) -> Option<usize> {
    if grid.is_unit_cost() {
        return Some(1);
    }
    let goal = grid.index_of(goal);
    let mut tolls = (grid.cells().iter().zip(grid.traversal_costs()).enumerate())
        .filter(|&(index, (cell, _))| *cell == Cell::Open && Some(index) != goal)
        .map(|(_, (_, &toll))| toll);
    let toll = tolls.next()?;
    tolls.all(|other| other == toll).then_some(toll)
}

// The low nibble holds a direction bit or a blocked, goal or unseen marker.
const LEFT: u8 = 1;
const RIGHT: u8 = 2;
const UP: u8 = 4;
const DOWN: u8 = 8;
const BLOCKED: u8 = 0;
const ROOT: u8 = 5;
const UNSEEN: u8 = 10;
const ARROW: u8 = 15;

// High bits mark directions that reduce Manhattan distance to the goal.
// A reverse step against such an arrow moves away from the goal.
const fn away(arrow: u8) -> u8 {
    arrow << 4
}

// Boundary between the sweep and the flood. `arrow` leads from `cell` to
// the swept neighbor whose Manhattan distance determines the offer.
#[derive(Clone, Copy)]
struct Offer {
    distance: usize,
    cell: usize,
    arrow: u8,
}

// Eight cells of a row, outward from the goal's column on one side. The lowest bit is the
// nearest cell.
#[derive(Clone, Copy, Default)]
struct Group {
    // Cells with a straight way to the goal.
    straight: u8,
    // Open cells without a straight neighbor on the way in.
    shadow: u8,
}

// The states of the last row swept.
#[derive(Clone)]
struct States {
    left: Vec<Group>,
    middle: Group,
    right: Vec<Group>,
    // Whether every cell is straight.
    full: bool,
}

const ONES: u64 = u64::MAX / 255;

// Gathers the lowest bit of each byte.
fn gather(bytes: u64) -> u32 {
    ((bytes & ONES).wrapping_mul(0x0102_0408_1020_4080) >> 56) as u32
}

// Spreads eight bits to the lowest bit of each byte.
fn spread(bits: u32) -> u64 {
    let bytes = (u64::from(bits) * ONES) & 0x8040_2010_0804_0201;
    ((bytes + 0x7f * ONES) >> 7) & ONES
}

// Packs up to eight cells with the one nearest the goal's column in the lowest byte.
#[inline(always)]
fn load(cells: &[u8], leftward: bool) -> u64 {
    let push = |word: u64, code: &u8| word << 8 | u64::from(*code);
    match (<[u8; 8]>::try_from(cells), leftward) {
        (Ok(cells), true) => u64::from_be_bytes(cells),
        (Ok(cells), false) => u64::from_le_bytes(cells),
        (_, true) => cells.iter().fold(0, push),
        (_, false) => cells.iter().rev().fold(0, push),
    }
}

#[inline(always)]
fn store(cells: &mut [u8], word: u64, leftward: bool) {
    let count = cells.len();
    if let Ok(cells) = <&mut [u8; 8]>::try_from(&mut *cells) {
        *cells = if leftward {
            word.to_be_bytes()
        } else {
            word.to_le_bytes()
        };
        return;
    }
    for (i, code) in cells.iter_mut().enumerate() {
        let near = if leftward { count - 1 - i } else { i };
        *code = (word >> (8 * near)) as u8;
    }
}

// A straight route decreases Manhattan distance h at every step and uses
// unit-cost cells except for the goal. It may turn. Its non-goal cells have
// remaining cost h - 1 + goal toll, the lower bound for any such start.
// Among tied steps the lower row-major index wins: horizontal above the
// goal's row, up below it.
struct Sweep<'a> {
    grid: &'a Grid,
    goal: Point,
    stride: usize,
    // Whether every open cell is a unit cell, and whether every straight price fits.
    unit: bool,
    fits: bool,
    // Offers to cells not settled by the sweep.
    offers: Vec<Offer>,
}

impl Sweep<'_> {
    // One side of a row. `ACROSS` leads back along it, `VERTICAL` to the row before.
    // `ahead` is the state of the cell in the goal's column. Returns whether any cell here
    // is straight, and whether all are.
    #[inline(never)]
    fn side<const ACROSS: u8, const VERTICAL: u8>(
        &mut self,
        y: usize,
        codes: &mut [u8],
        tolls: &[usize],
        groups: &mut [Group],
        ahead: Group,
    ) -> (bool, bool) {
        let leftward = ACROSS == RIGHT;
        let aside = y.abs_diff(self.goal.y);
        let center = y * self.stride + self.goal.x;
        let cells = codes.len();
        let mut ahead = (u32::from(ahead.straight), u32::from(ahead.shadow));
        let (mut any, mut all) = (false, true);
        for (at, group) in (0..cells).step_by(8).zip(groups) {
            let count = (cells - at).min(8);
            let range = if leftward {
                cells - at - count..cells - at
            } else {
                at..at + count
            };
            let codes = &mut codes[range.clone()];
            let word = load(codes, leftward);
            // Rows not swept yet hold only unseen and blocked cells.
            let open = gather(word >> 1);
            let behind = (u32::from(group.straight), u32::from(group.shadow));
            if behind.0 | ahead.0 == 0 {
                group.shadow = open as u8;
                ahead.1 = open >> 7;
                all = false;
                continue;
            }
            let plain = if self.unit {
                open
            } else {
                let unit = |sum: u32, (i, toll): (usize, &usize)| sum | u32::from(*toll == 1) << i;
                let tolls = tolls[range].iter();
                let units = if leftward {
                    tolls.rev().enumerate().fold(0, unit)
                } else {
                    tolls.enumerate().fold(0, unit)
                };
                if self.fits { open & units } else { 0 }
            };
            // The carries of a sum run outward from each straight neighbor through plain cells.
            let seeds = plain & (behind.0 | ahead.0);
            let straight = (((plain + seeds) ^ plain) | seeds) & plain;
            let inner = (straight << 1 | ahead.0) & 255;
            let reached = open & (inner | behind.0);
            let shadow = open & !reached;
            let inner_shadow = (shadow << 1 | ahead.1) & 255;
            let along = if VERTICAL == DOWN { inner } else { !behind.0 };
            let (across, vertical) = (spread(straight & along), spread(straight & !along));
            let arrows = (across * u64::from(ACROSS)) | (vertical * u64::from(VERTICAL));
            store(
                codes,
                word & !((across | vertical) * 255) | arrows,
                leftward,
            );

            let heavy = reached & !plain;
            let mut givers = heavy | (straight & (inner_shadow | behind.1));
            while givers != 0 {
                let bit = givers.trailing_zeros() as usize;
                givers &= givers - 1;
                let has = |set: u32| set >> bit & 1 != 0;
                let off = at + bit + 1;
                let index = if leftward { center - off } else { center + off };
                self.offers.push(if has(heavy) {
                    Offer {
                        distance: aside + off - 1,
                        cell: index,
                        arrow: if has(along) { ACROSS } else { VERTICAL },
                    }
                } else {
                    // The arrow back out has the other bit of its pair.
                    let (inward, pair) = if has(inner_shadow) {
                        (ACROSS, LEFT | RIGHT)
                    } else {
                        (VERTICAL, UP | DOWN)
                    };
                    Offer {
                        distance: aside + off,
                        cell: index.wrapping_add(offset(inward, self.stride)),
                        arrow: inward ^ pair,
                    }
                });
            }
            *group = Group {
                straight: straight as u8,
                shadow: shadow as u8,
            };
            ahead = (straight >> 7, shadow >> 7);
            any |= straight != 0;
            all &= straight == 255 >> (8 - count);
        }
        (any, all)
    }

    // Returns whether any cell of the row is straight.
    #[inline(always)]
    fn row<const VERTICAL: u8>(&mut self, y: usize, codes: &mut [u8], states: &mut States) -> bool {
        let (width, x) = (self.grid.width(), self.goal.x);
        let row = &mut codes[y * self.stride..][..width];
        let tolls = &self.grid.traversal_costs()[y * width..][..width];
        if states.full
            && row.iter().fold(UNSEEN, |all, code| all & code) == UNSEEN
            && (self.unit || tolls.iter().fold(0, |any, toll| any | (toll ^ 1)) == 0)
        {
            if VERTICAL == UP {
                row.fill(UP);
            } else {
                row[..x].fill(RIGHT);
                row[x] = DOWN;
                row[x + 1..].fill(LEFT);
            }
            return true;
        }
        let (left, rest) = row.split_at_mut(x);
        let (middle, right) = rest.split_first_mut().expect("goal column");
        if y != self.goal.y {
            let open = *middle & ARROW == UNSEEN;
            let reached = open & (states.middle.straight != 0);
            let straight = reached & self.fits & (tolls[x] == 1);
            if straight {
                *middle = VERTICAL;
            } else if reached {
                self.offers.push(Offer {
                    distance: y.abs_diff(self.goal.y) - 1,
                    cell: y * self.stride + x,
                    arrow: VERTICAL,
                });
            }
            states.middle = Group {
                straight: straight.into(),
                shadow: (open & !reached).into(),
            };
        }
        let middle = states.middle;
        // Above the goal the sweep runs bottom up. Visiting the right side
        // first lets the uniform flood reverse the sweep's tie order.
        let mut right = |sweep: &mut Self| {
            sweep.side::<LEFT, VERTICAL>(y, right, &tolls[x + 1..], &mut states.right, middle)
        };
        let first = (VERTICAL == DOWN).then(|| right(self));
        let left = self.side::<RIGHT, VERTICAL>(y, left, &tolls[..x], &mut states.left, middle);
        let right = first.unwrap_or_else(|| right(self));
        let middle = middle.straight != 0;
        states.full = self.fits & middle & left.1 & right.1;
        middle | left.0 | right.0
    }
}

struct Arrows {
    // Distance between vertical neighbors. A blocked gap ends each row, so probes need no
    // column checks.
    stride: usize,
    codes: Vec<u8>,
}

impl Arrows {
    fn unseen(grid: &Grid, goal: Point) -> Self {
        let (width, stride) = (grid.width(), bfs_stride(grid));
        let mut codes = vec![BLOCKED; stride * grid.height()];
        for (y, (codes, cells)) in codes
            .chunks_exact_mut(stride)
            .zip(grid.cells().chunks_exact(width))
            .enumerate()
        {
            let vertical = match y.cmp(&goal.y) {
                std::cmp::Ordering::Less => away(DOWN),
                std::cmp::Ordering::Equal => 0,
                std::cmp::Ordering::Greater => away(UP),
            };
            for (columns, horizontal) in [
                (0..goal.x, away(RIGHT)),
                (goal.x..goal.x + 1, 0),
                (goal.x + 1..width, away(LEFT)),
            ] {
                let open = UNSEEN | vertical | horizontal;
                for (code, cell) in codes[columns.clone()].iter_mut().zip(&cells[columns]) {
                    *code = if *cell == Cell::Open { open } else { BLOCKED };
                }
            }
        }
        codes[goal.y * stride + goal.x] = ROOT;
        Self { stride, codes }
    }

    // Boundary offers are grouped by distance. On unit ground, ties follow
    // the offering cells' row-major order for the first-offer flood.
    #[inline(never)]
    fn settle_straight(&mut self, grid: &Grid, goal: Point) -> (Range<usize>, Vec<Offer>) {
        let toll = grid.traversal_cost(goal).expect("walkable goal");
        let mut sweep = Sweep {
            grid,
            goal,
            stride: self.stride,
            unit: grid.is_unit_cost(),
            fits: toll.checked_add(self.codes.len()).is_some(),
            offers: Vec::new(),
        };
        let mut below = States {
            left: vec![Group::default(); goal.x.div_ceil(8)],
            middle: Group {
                straight: 1,
                shadow: 0,
            },
            right: vec![Group::default(); (grid.width() - goal.x - 1).div_ceil(8)],
            full: false,
        };
        sweep.row::<DOWN>(goal.y, &mut self.codes, &mut below);
        let mut above = below.clone();
        let mut rows = goal.y..goal.y + 1;
        while rows.start > 0 && sweep.row::<DOWN>(rows.start - 1, &mut self.codes, &mut above) {
            rows.start -= 1;
        }
        sweep.offers.reverse();
        while rows.end < grid.height() && sweep.row::<UP>(rows.end, &mut self.codes, &mut below) {
            rows.end += 1;
        }
        (
            rows,
            by_distance(sweep.offers, grid.width() + grid.height()),
        )
    }

    #[inline(never)]
    fn append_route(&self, mut index: usize, steps: &mut Vec<Point>) {
        let (stride, codes) = (self.stride, &self.codes[..]);
        let mut point = steps[steps.len() - 1];
        loop {
            let code = codes[index];
            let (offset, dx, dy) = match code & ARROW {
                LEFT => (usize::MAX, usize::MAX, 0),
                RIGHT => (1, 1, 0),
                UP => (stride.wrapping_neg(), 0, usize::MAX),
                DOWN => (stride, 0, 1),
                _ => return,
            };
            while codes[index] == code {
                index = index.wrapping_add(offset);
                point.x = point.x.wrapping_add(dx);
                point.y = point.y.wrapping_add(dy);
                steps.push(point);
            }
        }
    }
}

// The sort must preserve the sweep's order among equal-distance offers.
fn by_distance(mut offers: Vec<Offer>, limit: usize) -> Vec<Offer> {
    if offers.len() <= 20 {
        offers.sort_by_key(|offer| offer.distance);
        return offers;
    }
    let mut starts = vec![0; limit];
    for offer in &offers {
        starts[offer.distance + 1] += 1;
    }
    for distance in 1..limit {
        starts[distance] += starts[distance - 1];
    }
    let mut sorted = offers.clone();
    for offer in offers {
        let start = &mut starts[offer.distance];
        sorted[*start] = offer;
        *start += 1;
    }
    sorted
}

fn offset(arrow: u8, stride: usize) -> usize {
    match arrow {
        LEFT => usize::MAX,
        RIGHT => 1,
        UP => stride.wrapping_neg(),
        _ => stride,
    }
}

// With a uniform non-goal toll, breadth-first levels also order routes by
// cost. Within a level, visit branches in A* order so the first offer wins.
//
// A reverse unit step away from the goal preserves remaining cost - h, where
// h is Manhattan distance. Cells in the same run at the same level tie on
// cost and h, so index decides. A step toward the goal ends a run at lower
// h than continuing runs, so its new group comes first. A toll above one
// increases cost - h in either direction and starts a separate run.
//
// Swept cells form the last group in their level. Merge their boundary
// offers after the other groups, then finish the flood without the sweep.
fn flood_uniform(arrows: &mut Arrows, offers: &[Offer], toll: usize) {
    let wave = Wave::default().spread::<true>(arrows, offers, toll);
    wave.spread::<false>(arrows, &[], toll);
}

#[derive(Default)]
struct Wave {
    // The cells of one level, and the ranges that hold its groups in rank order.
    level: Vec<usize>,
    groups: Vec<(usize, usize)>,
    cells: usize,
    // Buffers for the level after.
    next: Vec<usize>,
    next_groups: Vec<(usize, usize)>,
}

impl Wave {
    #[inline(never)]
    fn spread<const JOIN: bool>(
        self,
        arrows: &mut Arrows,
        mut offers: &[Offer],
        toll: usize,
    ) -> Self {
        let stride = arrows.stride;
        let codes = &mut arrows.codes[..];
        let Self {
            mut level,
            mut groups,
            mut cells,
            mut next,
            mut next_groups,
        } = self;
        let mut distance = 0;
        while if JOIN {
            !offers.is_empty()
        } else {
            !groups.is_empty()
        } {
            let mut due = &[][..];
            if JOIN {
                if groups.is_empty() {
                    distance = offers[0].distance;
                }
                let count = offers
                    .iter()
                    .take_while(|offer| offer.distance == distance)
                    .count();
                (due, offers) = offers.split_at(count);
                distance += 1;
            }
            // Each cell already has a successor, leaving at most three new
            // neighbors. Keep continuing runs separate from new groups.
            let half = 3 * cells + due.len() + 1;
            if next.len() < 2 * half {
                next.resize(2 * half, 0);
            }
            let (mut turned, mut ran) = (0, half);
            for &(begin, end) in &groups {
                for group in level[begin..end].chunks(if toll == 1 { usize::MAX } else { 1 }) {
                    let run = ran;
                    for &index in group {
                        let turn = turned;
                        let mut offer = |cell: usize, arrow| {
                            let Some(code) = codes.get_mut(cell) else {
                                return;
                            };
                            let unseen = *code;
                            if unseen & ARROW != UNSEEN {
                                return;
                            }
                            *code = arrow;
                            if unseen & away(arrow) == 0 {
                                next[turned] = cell;
                                turned += 1;
                                return;
                            }
                            // Continuing runs break ties by row-major index.
                            let mut at = ran;
                            while at > run && next[at - 1] > cell {
                                next[at] = next[at - 1];
                                at -= 1;
                            }
                            next[at] = cell;
                            ran += 1;
                        };
                        offer(index.wrapping_sub(stride), DOWN);
                        offer(index.wrapping_sub(1), RIGHT);
                        offer(index + 1, LEFT);
                        offer(index + stride, UP);
                        if turned > turn {
                            next_groups.push((turn, turned));
                        }
                    }
                    if ran > run {
                        next_groups.push((run, ran));
                    }
                }
            }
            for offer in due {
                if codes[offer.cell] & ARROW == UNSEEN {
                    codes[offer.cell] = offer.arrow;
                    next[turned] = offer.cell;
                    next_groups.push((turned, turned + 1));
                    turned += 1;
                }
            }
            cells = turned + ran - half;
            groups.clear();
            std::mem::swap(&mut level, &mut next);
            std::mem::swap(&mut groups, &mut next_groups);
        }
        Self {
            level,
            groups,
            cells,
            next,
            next_groups,
        }
    }
}

// Table entries for costs, cell indices and depths.
trait Word: Copy + Ord {
    // In the narrow table, MAX - toll exceeds every possible offer. This
    // encodes both the unseen state and the toll in the cost slot.
    const SPARE: bool;
    fn pack(value: usize) -> Self;
    fn get(self) -> usize;
}

impl Word for u32 {
    const SPARE: bool = true;
    fn pack(value: usize) -> Self {
        value as u32
    }
    fn get(self) -> usize {
        self as usize
    }
}

impl Word for usize {
    const SPARE: bool = false;
    fn pack(value: usize) -> Self {
        value
    }
    fn get(self) -> usize {
        self
    }
}

// A cell offers its remaining cost plus its own toll to each neighbor.
// The first offer fixes the neighbor's cost as a free start, even if adding
// its toll would overflow. Equal offers can replace its arrow before it settles.
//
// On a cheapest route of total cost U, the forward A* key is
// (U - (remaining cost - h), h, index), where h is Manhattan distance.
// U cancels when comparing branches. The branch with the worst differing
// key loses: the other branch exposes a better key until the paths rejoin.
#[inline(never)]
fn flood_priced<W: Word>(grid: &Grid, goal: Point, arrows: &mut Arrows) -> Vec<W> {
    let (width, stride) = (grid.width(), arrows.stride);
    let size = arrows.codes.len();
    let root = goal.y * stride + goal.x;
    let first = grid.traversal_cost(goal).expect("walkable goal");
    let mut costs = vec![W::pack(0); size];
    let mut heavy = 0;
    for ((costs, tolls), cells) in costs
        .chunks_exact_mut(stride)
        .zip(grid.traversal_costs().chunks_exact(width))
        .zip(grid.cells().chunks_exact(width))
    {
        // Blocked cells cost zero, which no offer matches.
        for ((cost, &toll), &cell) in costs.iter_mut().zip(tolls).zip(cells) {
            heavy += usize::from(toll != 1);
            let toll = if W::SPARE {
                u32::MAX as usize - toll
            } else {
                toll
            };
            *cost = W::pack(if cell == Cell::Open { toll } else { 0 });
        }
    }
    // Use the unit-cell sweep only when non-unit tolls are sparse.
    let straight = (heavy <= size / 10).then(|| arrows.settle_straight(grid, goal));
    let rows = straight.as_ref().map_or(0..0, |(rows, _)| rows.clone());
    let mut anchors = vec![W::pack(0); size];
    for y in rows {
        let aside = first.wrapping_add(y.abs_diff(goal.y));
        let row = y * stride..y * stride + width;
        // All swept routes share the goal as their run anchor.
        anchors[row.clone()].fill(W::pack(root));
        for (x, (cost, code)) in (costs[row.clone()].iter_mut().zip(&arrows.codes[row])).enumerate()
        {
            let price = W::pack(aside.wrapping_add(x.abs_diff(goal.x)).wrapping_sub(1));
            let arrow = code & ARROW;
            *cost = if (arrow != UNSEEN) & (arrow != BLOCKED) {
                price
            } else {
                *cost
            };
        }
    }
    costs[root] = W::pack(0);
    let mut offsets = [0; 16];
    offsets[usize::from(LEFT)] = usize::MAX;
    offsets[usize::from(RIGHT)] = 1;
    offsets[usize::from(UP)] = stride.wrapping_neg();
    offsets[usize::from(DOWN)] = stride;
    let mut flood = Flood {
        offsets,
        codes: &mut arrows.codes,
        costs: &mut costs,
        anchors: &mut anchors,
        soon: [W::pack(root); 64],
        due: 0,
        later: BinaryHeap::new(),
        ties: Ties {
            goal,
            stride,
            settled: vec![(W::pack(0), W::pack(0)); (size / 64).next_power_of_two()],
            passed: Vec::new(),
        },
    };
    if let Some((_, offers)) = straight {
        let (flood, price) = flood.run::<true>(first, first, stride, &offers);
        flood.run::<false>(first, price, stride, &[]);
    } else {
        flood.queue(first, root);
        flood.run::<false>(first, first, stride, &[]);
    }
    costs
}

struct Flood<'a, W> {
    // How far each arrow leads.
    offsets: [usize; 16],
    codes: &'a mut [u8],
    // Holds the toll until the first offer. See `Word::SPARE`.
    costs: &'a mut [W],
    // The cell where each settled cell's current run of constant cost - h branched off.
    // Until then, the next cell queued at the same price, in a ring.
    anchors: &'a mut [W],
    // The last cell queued at each price up to 63 ahead, by the low bits of the price.
    // A set bit in `due` marks one in use.
    soon: [W; 64],
    due: u64,
    // Larger tolls wait here, by price and cell.
    later: BinaryHeap<Reverse<(W, W)>>,
    ties: Ties<W>,
}

impl<W: Word> Flood<'_, W> {
    // In JOIN mode, merge boundary offers at `first` (goal toll) plus
    // distance. Return the current price so the remaining queues can resume.
    #[inline(never)]
    fn run<const JOIN: bool>(
        mut self,
        first: usize,
        mut price: usize,
        stride: usize,
        mut offers: &[Offer],
    ) -> (Self, usize) {
        loop {
            if JOIN {
                if offers
                    .first()
                    .is_some_and(|offer| first + offer.distance == price)
                {
                    offers = self.join(price, offers);
                }
                if offers.is_empty() {
                    break;
                }
            }
            let bucket = price % 64;
            if self.due & (1 << bucket) != 0 {
                self.due &= !(1 << bucket);
                let last = self.soon[bucket].get();
                let mut index = self.anchors[last].get();
                loop {
                    let after = self.settle(index);
                    self.offer(price, index, index.wrapping_sub(stride), DOWN);
                    self.offer(price, index, index.wrapping_sub(1), RIGHT);
                    self.offer(price, index, index + 1, LEFT);
                    self.offer(price, index, index + stride, UP);
                    if index == last {
                        break;
                    }
                    index = after;
                }
            }
            let wait = self.due.rotate_right(bucket as u32).trailing_zeros() as usize;
            let wait = if wait < 64 { wait } else { usize::MAX };
            // Offers may be further ahead than the buckets reach.
            let gap = offers
                .first()
                .map_or(usize::MAX, |offer| first + offer.distance - price);
            let wait = wait.min(gap);
            let far = self.later.peek().map(|Reverse((price, _))| price.get());
            price = match far {
                _ if wait < usize::MAX && far.is_none_or(|far| far - price > wait) => price + wait,
                Some(far) => {
                    // Another cell waiting at this price comes next, as a level of its own.
                    let Reverse((_, index)) = self.later.pop().expect("peeked");
                    self.queue(far, index.get());
                    far
                }
                None => break,
            };
        }
        (self, price)
    }

    #[inline(always)]
    fn follow(&self, index: usize) -> usize {
        index.wrapping_add(self.offsets[usize::from(self.codes[index] & ARROW)])
    }

    #[inline(always)]
    fn queue(&mut self, price: usize, index: usize) {
        let bucket = price % 64;
        let used = self.due & (1 << bucket) != 0;
        // An empty bucket acts as if the new cell were already in it.
        self.anchors[index] = W::pack(index);
        let last = select_unpredictable(used, self.soon[bucket].get(), index);
        let first = std::mem::replace(&mut self.anchors[last], W::pack(index));
        self.anchors[index] = first;
        self.soon[bucket] = W::pack(index);
        self.due |= 1 << bucket;
    }

    // Fixes a cell's anchor and returns the next cell at its price.
    #[inline(always)]
    fn settle(&mut self, index: usize) -> usize {
        let after = self.anchors[index].get();
        let (code, parent) = (self.codes[index], self.follow(index));
        // A step away from the goal through a unit cell keeps cost - h.
        // Every other step raises it.
        let farther = code & away(code & ARROW) != 0;
        let unit = self.costs[index].get() == self.costs[parent].get().wrapping_add(1);
        let run = self.anchors[parent];
        self.anchors[index] = select_unpredictable(farther & unit, run, W::pack(parent));
        after
    }

    #[inline(always)]
    fn offer(&mut self, price: usize, index: usize, next: usize, arrow: u8) {
        let Some(entry) = self.costs.get(next).map(|entry| entry.get()) else {
            return;
        };
        let (unseen, toll) = if W::SPARE {
            if entry < price {
                return;
            }
            (entry > price, u32::MAX as usize - entry)
        } else {
            (self.codes[next] & ARROW == UNSEEN, entry)
        };
        if unseen {
            self.costs[next] = W::pack(price);
            if let Some(offer) = price.checked_add(toll) {
                if toll < 64 {
                    self.queue(offer, next);
                } else {
                    self.later.push(Reverse((W::pack(offer), W::pack(next))));
                }
            }
        } else if entry != price || !self.takes_over(index, next, arrow) {
            return;
        }
        self.codes[next] = self.codes[next] & !ARROW | arrow;
    }

    // Makes the straight cells' offers at the lowest distance. Returns the others.
    #[inline(never)]
    fn join<'b>(&mut self, price: usize, offers: &'b [Offer]) -> &'b [Offer] {
        let distance = offers[0].distance;
        for (at, offer) in offers.iter().enumerate() {
            if offer.distance != distance {
                return &offers[at..];
            }
            let from = offer
                .cell
                .wrapping_add(self.offsets[usize::from(offer.arrow)]);
            self.offer(price, from, offer.cell, offer.arrow);
        }
        &[]
    }

    // Whether A* expands `index` before the cell that `next` already points to,
    // given that both offered it the same price.
    #[inline(always)]
    fn takes_over(&mut self, index: usize, next: usize, arrow: u8) -> bool {
        let rival = self.follow(next);
        if self.costs[index] == self.costs[rival] {
            if self.anchors[index] == self.anchors[rival] {
                // At equal cost the nearer cell ranks first, then the lower index.
                let code = self.codes[next];
                let farther = code & away(arrow) != 0;
                let nearer = code & away(code & ARROW) != 0;
                return (farther & !nearer) | ((farther == nearer) & (index < rival));
            }
            // If only one rival chose the shared diagonal, the other already
            // beat that offer. Its win carries over if the last reverse step
            // increased remaining cost - h.
            let shared = index + rival - next;
            let (mine, other) = (self.follow(index), self.follow(rival));
            if other == shared && self.anchors[index].get() == mine {
                return true;
            }
            if mine == shared && self.anchors[rival].get() == other {
                return false;
            }
        }
        self.ties.outranks(self.costs, self.anchors, index, rival)
    }
}

// Compares branches that split further back.
struct Ties<W> {
    goal: Point,
    stride: usize,
    // Winners and losers of recent comparisons, by the sum of their indices.
    settled: Vec<(W, W)>,
    // Pairs to settle when the current walk ends.
    passed: Vec<(usize, usize)>,
}

impl<W: Word> Ties<W> {
    fn outranks(&mut self, costs: &[W], anchors: &[W], mut a: usize, mut b: usize) -> bool {
        // Remaining cost - h never decreases in reverse. Compare the first
        // runs after the split by lifting both cells to a shared anchor.
        // Nearby comparisons can revisit the same pairs. Cache selected
        // pairs by index sum, checking both indices to reject collisions.
        let mask = self.settled.len() - 1;
        let slot = |a: usize, b: usize| ((a + b) / 8) & mask;
        let mut known = None;
        while anchors[a] != anchors[b] {
            if (a + b).is_multiple_of(8) {
                let (winner, loser) = self.settled[slot(a, b)];
                let (winner, loser) = (winner.get(), loser.get());
                if (winner, loser) == (a, b) || (loser, winner) == (a, b) {
                    known = Some(winner == a);
                    break;
                }
                self.passed.push((a, b));
            }
            let (up_a, up_b) = (anchors[a].get(), anchors[b].get());
            if costs[up_a] >= costs[up_b] {
                a = up_a;
            } else {
                b = up_b;
            }
        }
        let rank = |index: usize| {
            let point = Point::new(index % self.stride, index / self.stride);
            let h = manhattan_distance(point, self.goal);
            (Reverse(costs[index].get() - h), h, index)
        };
        let wins = known.unwrap_or_else(|| rank(a) < rank(b));
        for (a, b) in self.passed.drain(..) {
            let (winner, loser) = if wins { (a, b) } else { (b, a) };
            self.settled[slot(a, b)] = (W::pack(winner), W::pack(loser));
        }
        wins
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AStar, Pathfinder, SearchRequest};

    #[test]
    fn tied_courier_takes_the_lower_route() {
        // Both routes cost five. Matching only one half of a cached pair can
        // mistake an empty entry for a win by the upper branch at index zero.
        let grid = Grid::try_from_rows(["211", "1#1", "112"]).unwrap();
        let (start, goal) = (Point::new(0, 1), Point::new(2, 1));
        let field = CanonicalAStarField::new(&grid, goal).unwrap();
        let route = field.query(start).unwrap().unwrap();
        let fresh = AStar
            .search(&grid, SearchRequest::new(start, goal))
            .unwrap();
        println!("Courier: {route:?}");
        assert_eq!(fresh.path(), Some(&route));
        assert_eq!(route.cost(), 5);
        assert_eq!(
            route.steps(),
            &[start, (0, 2).into(), (1, 2).into(), (2, 2).into(), goal]
        );
    }

    // Vary tolls across the bucket, heap and cost-table width boundaries.
    #[test]
    fn matches_astar_steps_where_equal_routes_split_far_apart() {
        let size = 64;
        for (mut seed, goal, goal_toll) in
            [(2u32, Point::new(21, 32), 1), (99, Point::new(0, 0), 9)]
        {
            let mut rand = || {
                seed ^= seed << 13;
                seed ^= seed >> 17;
                seed ^= seed << 5;
                seed as usize
            };
            for tolls in [
                &[1][..],
                &[3],
                &[2, 2, 2, 2, 2, 2, 2, 4],
                &[1, 2, 5, 70],
                &[1, 1, u32::MAX as usize],
                &[usize::MAX / 9],
            ] {
                let mut grid = Grid::new(size, size).unwrap();
                for index in 0..grid.cell_count() {
                    let point = grid.point_from_index(index);
                    let toll = tolls[rand() % tolls.len()];
                    grid.set_traversal_cost(point, toll).unwrap();
                    if rand() % 5 == 0 {
                        grid.set_cell(point, Cell::Blocked).unwrap();
                    }
                }
                grid.set_cell(goal, Cell::Open).unwrap();
                grid.set_traversal_cost(goal, goal_toll).unwrap();
                let map = CanonicalAStarField::new(&grid, goal).unwrap();
                for start in (0..grid.cell_count()).step_by(37) {
                    let request = SearchRequest::new(grid.point_from_index(start), goal);
                    assert_eq!(
                        map.query(request.start),
                        AStar.search(&grid, request).map(|r| r.path().cloned()),
                        "{tolls:?} {request:?}"
                    );
                }
                let outside = Point::new(0, usize::MAX);
                assert_eq!(
                    map.query(outside),
                    Err(GridSearchError::InvalidStart { point: outside })
                );
            }
        }
    }

    // Open ground around the goal, with walls or mud beyond it on every side.
    #[test]
    fn matches_astar_steps_out_of_open_ground() {
        for goal_toll in [1, 5, usize::MAX - 9] {
            for toll in [0, 3] {
                for (x, y) in [(0, 0), (4, 5), (9, 2), (12, 10)] {
                    let mut grid = Grid::new(13, 11).unwrap();
                    for point in [(2, 1), (11, 1), (7, 4), (1, 8), (6, 9), (10, 8)] {
                        match toll {
                            0 => grid.set_cell(point.into(), Cell::Blocked).unwrap(),
                            _ => grid.set_traversal_cost(point.into(), toll).unwrap(),
                        }
                    }
                    let goal = Point::new(x, y);
                    grid.set_traversal_cost(goal, goal_toll).unwrap();
                    let map = CanonicalAStarField::new(&grid, goal).unwrap();
                    for start in (0..grid.cell_count()).map(|i| grid.point_from_index(i)) {
                        let request = SearchRequest::new(start, goal);
                        assert_eq!(
                            map.query(start),
                            AStar.search(&grid, request).map(|r| r.path().cloned()),
                            "{toll} {goal_toll} {request:?}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn matches_astar_steps_across_ties_detours_and_overflow() {
        let mut limits = Grid::new(4, 1).unwrap();
        limits
            .set_traversal_cost((2, 0).into(), usize::MAX)
            .unwrap();
        for grid in [
            Grid::try_from_rows(["121", "121", "111"]).unwrap(),
            Grid::try_from_rows(["12", "41", "11"]).unwrap(),
            Grid::try_from_rows(["#..", "...", ".#.", "..."]).unwrap(),
            // Two pairs of rivals share a cell and a slot in the settled table.
            Grid::try_from_rows(["211", "1#1", "112"]).unwrap(),
            Grid::try_from_rows(["..#2.", ".##.#", "31..#", "####."]).unwrap(),
            limits,
        ] {
            for goal in (0..grid.cell_count()).map(|i| grid.point_from_index(i)) {
                if !grid.is_walkable(goal) {
                    assert!(matches!(
                        CanonicalAStarField::new(&grid, goal),
                        Err(GridSearchError::InvalidGoal { .. })
                    ));
                    continue;
                }
                let map = CanonicalAStarField::new(&grid, goal).unwrap();
                for start in (0..grid.cell_count()).map(|i| grid.point_from_index(i)) {
                    let request = SearchRequest::new(start, goal);
                    assert_eq!(
                        map.query(start),
                        AStar.search(&grid, request).map(|r| r.path().cloned()),
                        "{request:?}"
                    );
                }
            }
        }
    }
}
