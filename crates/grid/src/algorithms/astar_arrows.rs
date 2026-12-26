//! Private candidate: Canonical A* Field for many starts on one static grid.
//!
//! One reverse flood can amortize A*'s tie breaking across many starts. For
//! four-way moves with positive entry tolls, match uncapped A*'s exact steps
//! and cost, including `usize::MAX`. Disconnection and cost overflow both
//! give `None`. Reject invalid goals at build time and invalid starts at query
//! time. Rebuild after edits or a goal change. No visit or budget parity.
//!
//! Next: replay captured start batches and rebuilds on target hardware.
//! Before promotion, require parity (`just test-grid-lib astar_arrows`,
//! `just test-fast grid_preprocessing`) and repeatable wins over fresh A*
//! and applicable fields including setup and output, within frame and heap limits.

use std::{cmp::Reverse, collections::BinaryHeap, hint::select_unpredictable};

use super::{bfs::bfs_stride, jps_cardinal::manhattan_distance};
use crate::{Cell, Grid, GridSearchError, Path, Point};

pub(super) struct CanonicalAStarField {
    width: usize,
    height: usize,
    goal: Point,
    costs: Costs,
    arrows: Arrows,
}

enum Costs {
    // A path's length gives its price when every cell except the goal has one toll.
    Uniform { goal: usize, toll: usize },
    Narrow(Vec<u32>),
    Wide(Vec<usize>),
}

impl CanonicalAStarField {
    pub const CANDIDATE_ID: &str = "static-weighted-grid/canonical-astar-field";

    pub(super) fn new(grid: &Grid, goal: Point) -> Result<Self, GridSearchError> {
        if !grid.is_walkable(goal) {
            return Err(GridSearchError::InvalidGoal { point: goal });
        }
        let mut arrows = Arrows::unseen(grid, goal);
        // A path enters each cell at most once, which bounds every cost and depth.
        let bound = arrows.codes.len().checked_mul(grid.max_assigned_cost());
        let costs = match uniform_toll(grid, goal) {
            Some(toll) if bound.is_some() => {
                flood_uniform(&mut arrows, goal, toll);
                let goal = grid.traversal_cost(goal).expect("walkable goal");
                Costs::Uniform { goal, toll }
            }
            _ if bound.is_some_and(|bound| bound <= u32::MAX as usize) => {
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

    pub(super) fn query(&self, start: Point) -> Result<Option<Path>, GridSearchError> {
        if start.x >= self.width || start.y >= self.height {
            return Err(GridSearchError::InvalidStart { point: start });
        }
        let index = start.y * self.arrows.stride + start.x;
        match self.arrows.codes[index] & ARROW {
            BLOCKED => return Err(GridSearchError::InvalidStart { point: start }),
            UNSEEN => return Ok(None),
            _ => {}
        }
        // Cheapest routes over mixed tolls often step aside a little. Only a longer detour
        // outgrows this.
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

// The toll shared by every open cell except the goal, which no path pays before its end.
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

// The low half of a code is the way to the goal, or one of the values below.
const LEFT: u8 = 1;
const RIGHT: u8 = 2;
const UP: u8 = 4;
const DOWN: u8 = 8;
const BLOCKED: u8 = 0;
const ROOT: u8 = 5;
const UNSEEN: u8 = 10;
const ARROW: u8 = 15;

// The high half marks each arrow that, placed here, would point straight toward the goal.
// The step against that arrow led away from the goal.
const fn away(arrow: u8) -> u8 {
    arrow << 4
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

    // Inlined into the query this loop runs at half the speed.
    #[inline(never)]
    fn append_route(&self, mut index: usize, steps: &mut Vec<Point>) {
        let (stride, codes) = (self.stride, &self.codes[..]);
        let mut point = steps[steps.len() - 1];
        loop {
            // Only a turn needs to decode a new direction.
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

// On one toll a breadth-first flood suffices if each level lists its cells in the order
// A* ranks their branches: the first offer to a cell is then the one A* keeps.
//
// On unit cost steps away from the goal keep cost - h, so a group of cells whose current
// runs branched off the same cell shares one price and one h and ranks by index.
// A step toward the goal ends the run at that cell and opens a group behind it.
// Finished runs stop at a lower h than the runs still going, so their groups come first.
// On any other toll every step raises cost - h, more so toward the goal, and each cell
// is a group of its own.
//
// Kept out of line: merged into `new`, both floods lose registers and run slower.
#[inline(never)]
fn flood_uniform(arrows: &mut Arrows, goal: Point, toll: usize) {
    let stride = arrows.stride;
    let codes = &mut arrows.codes[..];
    // Each level's cells, and the ranges that hold its groups in rank order.
    let (mut level, mut groups) = (vec![goal.y * stride + goal.x], vec![(0, 1)]);
    let (mut next, mut next_groups) = (vec![], vec![]);
    let mut cells = 1;
    while !groups.is_empty() {
        // Only the goal can reach four new cells. Runs that go on fill the upper half, so
        // the groups behind finished runs can still be listed first.
        let half = 3 * cells + 1;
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
                        // Neighboring rows interleave by a few cells at most.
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
        cells = turned + ran - half;
        groups.clear();
        std::mem::swap(&mut level, &mut next);
        std::mem::swap(&mut groups, &mut next_groups);
    }
}

// Table entries for costs, cell indices and depths.
trait Word: Copy + Ord {
    fn pack(value: usize) -> Self;
    fn get(self) -> usize;
}

impl Word for u32 {
    fn pack(value: usize) -> Self {
        value as u32
    }
    fn get(self) -> usize {
        self as usize
    }
}

impl Word for usize {
    fn pack(value: usize) -> Self {
        value
    }
    fn get(self) -> usize {
        self
    }
}

// Settle cells by price including the current cell. Every neighbor receives the same
// offer, so the first offer fixes its cost. Only the goal has a true zero cost.
// A free start can have a finite cost even when entering it would overflow.
//
// Later equal offers can still take over the arrow. On a cheapest path of price
// U, A* orders by U - (cost - h), then h, then cell index. The order is
// independent of U. Between two common vertices the branch containing the
// worst-ranked interior vertex loses: until the other branch finishes, it always
// exposes a better vertex. All offers to a cell arrive before it settles, so
// its arrow is final before any other cell depends on it.
#[inline(never)]
fn flood_priced<W: Word>(grid: &Grid, goal: Point, arrows: &mut Arrows) -> Vec<W> {
    let (width, stride) = (grid.width(), arrows.stride);
    let size = arrows.codes.len();
    let mut costs = vec![W::pack(0); size];
    for ((costs, tolls), cells) in costs
        .chunks_exact_mut(stride)
        .zip(grid.traversal_costs().chunks_exact(width))
        .zip(grid.cells().chunks_exact(width))
    {
        // Blocked cells cost zero, which no offer matches.
        for ((cost, &toll), &cell) in costs.iter_mut().zip(tolls).zip(cells) {
            *cost = W::pack(if cell == Cell::Open { toll } else { 0 });
        }
    }
    let root = goal.y * stride + goal.x;
    let mut price = std::mem::replace(&mut costs[root], W::pack(0)).get();
    let mut anchors = vec![W::pack(0); size];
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
    flood.queue(price, root);
    loop {
        let bucket = price % 64;
        flood.due &= !(1 << bucket);
        let last = flood.soon[bucket].get();
        let mut index = flood.anchors[last].get();
        loop {
            let after = flood.settle(index);
            flood.offer(price, index, index.wrapping_sub(stride), DOWN);
            flood.offer(price, index, index.wrapping_sub(1), RIGHT);
            flood.offer(price, index, index + 1, LEFT);
            flood.offer(price, index, index + stride, UP);
            if index == last {
                break;
            }
            index = after;
        }
        let wait = flood.due.rotate_right(bucket as u32).trailing_zeros() as usize;
        let far = flood.later.peek().map(|Reverse((price, _))| price.get());
        price = match far {
            _ if wait < 64 && far.is_none_or(|far| far - price > wait) => price + wait,
            Some(far) => {
                // Another cell waiting at this price comes next, as a level of its own.
                let Reverse((_, index)) = flood.later.pop().expect("peeked");
                flood.queue(far, index.get());
                far
            }
            None => break,
        };
    }
    costs
}

struct Flood<'a, W> {
    // How far each arrow leads.
    offsets: [usize; 16],
    codes: &'a mut [u8],
    // Holds the toll until the first offer.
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

// Keep the four probes in the level loop, not behind a call per edge.
impl<W: Word> Flood<'_, W> {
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
        if next >= self.codes.len() {
            return;
        }
        let code = self.codes[next];
        if code & ARROW == UNSEEN {
            let toll = self.costs[next].get();
            self.costs[next] = W::pack(price);
            if let Some(offer) = price.checked_add(toll) {
                if toll < 64 {
                    self.queue(offer, next);
                } else {
                    self.later.push(Reverse((W::pack(offer), W::pack(next))));
                }
            }
        } else if self.costs[next].get() != price {
            return;
        } else {
            let wins = self.takes_over(index, next, arrow);
            self.codes[next] = select_unpredictable(wins, code & !ARROW | arrow, code);
            return;
        }
        self.codes[next] = code & !ARROW | arrow;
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
            // Rivals on a corner share a diagonal cell, which offered both the same price.
            // If just one took it, the other found a better branch. That branch goes first
            // if its last step raised cost - h.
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
        // Cost - h never falls away from the goal, so each branch is worst in its first
        // run after the two split. Lift both cells until their runs share an anchor.
        // Rivals along the seam between two branches soon lift through the same pairs, so
        // remember who won for one pair in eight. Without that, uniform heavy ground with
        // scattered walls repeats long walks for most of its cells.
        let mask = self.settled.len() - 1;
        let slot = |a: usize, b: usize| ((a + b) / 8) & mask;
        let mut known = None;
        while anchors[a] != anchors[b] {
            if (a + b) % 8 == 0 {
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

    // Rivals whose branches split near the goal, in every flood, queue and table width.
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
