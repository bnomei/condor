//! Private candidate: Canonical A* Field for many starts on one static grid.
//!
//! One reverse flood prices every start and settles A*'s tie breaking for all of
//! them. Unlike ordinary reverse parents, queries must match A*'s exact
//! steps, cost and no-path result, including on weighted grids. Rebuild for
//! a new grid or goal. Online visits and budget decisions are out of scope.
//!
//! Next: replay captured requests and edits on target hardware.
//! Before promotion, require path parity (`just test-grid-lib astar_arrows`)
//! and a repeatable setup-inclusive win on representative workloads against
//! A* and applicable fields. Check the family with `just test-fast grid_preprocessing`.

use std::{
    cmp::Reverse,
    collections::{BinaryHeap, binary_heap::PeekMut},
};

use super::{
    bfs::{Parent, append_ancestors},
    jps_cardinal::manhattan_distance,
};
use crate::{Grid, GridSearchError, Path, Point};

pub(super) struct CanonicalAStarField {
    width: usize,
    height: usize,
    goal: Point,
    costs: Costs,
    arrows: Vec<Parent>,
}

enum Costs {
    // A unit path's length gives its full price.
    Unit,
    Narrow(Vec<u32>),
    Wide(Vec<usize>),
}

impl CanonicalAStarField {
    pub const CANDIDATE_ID: &str = "static-weighted-grid/canonical-astar-field";

    pub(super) fn new(grid: &Grid, goal: Point) -> Result<Self, GridSearchError> {
        if !grid.is_walkable(goal) {
            return Err(GridSearchError::InvalidGoal { point: goal });
        }
        let root = grid.index_of(goal).expect("walkable goal");
        // A path enters each cell at most once, which bounds every cost and depth.
        let narrow = grid
            .cell_count()
            .checked_mul(grid.max_assigned_cost())
            .is_some_and(|bound| bound <= u32::MAX as usize);
        let (costs, arrows) = if narrow {
            let (costs, arrows) = Flood::run(grid, goal, root);
            (Costs::Narrow(costs), arrows)
        } else {
            let (costs, arrows) = Flood::run(grid, goal, root);
            (Costs::Wide(costs), arrows)
        };
        Ok(Self {
            width: grid.width(),
            height: grid.height(),
            goal,
            costs: if grid.is_unit_cost() {
                Costs::Unit
            } else {
                costs
            },
            arrows,
        })
    }

    pub(super) fn query(&self, start: Point) -> Result<Option<Path>, GridSearchError> {
        if start.x >= self.width || start.y >= self.height {
            return Err(GridSearchError::InvalidStart { point: start });
        }
        let index = start.y * self.width + start.x;
        match self.arrows[index] {
            Parent::Blocked => return Err(GridSearchError::InvalidStart { point: start }),
            Parent::Unseen => return Ok(None),
            _ => {}
        }
        // Only a detour outgrows this.
        let mut steps = Vec::with_capacity(manhattan_distance(start, self.goal) + 1);
        steps.push(start);
        append_ancestors(self.width, &self.arrows, index, &mut steps);
        let path = match &self.costs {
            Costs::Unit => Path::from_steps(steps),
            Costs::Narrow(costs) => Path::from_steps_with_cost(steps, costs[index] as usize),
            Costs::Wide(costs) => Path::from_steps_with_cost(steps, costs[index]),
        };
        Ok(Some(path.expect("path includes the start")))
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
struct Flood<'a, W> {
    grid: &'a Grid,
    goal: Point,
    costs: Vec<W>,
    arrows: Vec<Parent>,
    // The cell where each cell's current run of constant cost - h branched off.
    anchors: Vec<W>,
    // Depth and a far ancestor along the anchors. Stays empty until a climb needs it.
    jumps: Vec<(W, W)>,
    path: Vec<usize>,
    // Anchors followed one by one so far.
    walked: usize,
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

impl<'a, W: Word> Flood<'a, W> {
    fn run(grid: &'a Grid, goal: Point, root: usize) -> (Vec<W>, Vec<Parent>) {
        let width = grid.width();
        // Distinguish blocked starts from disconnected ones without retaining a grid clone.
        let mut arrows: Vec<_> = grid
            .cells()
            .iter()
            .map(|cell| match cell {
                crate::Cell::Open => Parent::Unseen,
                crate::Cell::Blocked => Parent::Blocked,
            })
            .collect();
        arrows[root] = Parent::Root;
        let mut flood = Flood {
            grid,
            goal,
            costs: vec![W::pack(0); grid.cell_count()],
            arrows,
            anchors: vec![W::pack(root); grid.cell_count()],
            jumps: Vec::new(),
            path: Vec::new(),
            walked: 0,
            next_level: Vec::new(),
            soon: std::array::from_fn(|_| Vec::new()),
            due: 0,
            spare: Vec::new(),
            later: BinaryHeap::new(),
        };
        let row = root - goal.x;
        let mut price = grid.traversal_costs()[root];
        // Carry each cell's column to detect row ends.
        let mut level = vec![(W::pack(root), W::pack(goal.x))];
        loop {
            for &(index, x) in &level {
                let (index, x) = (index.get(), x.get());
                if x > 0 {
                    flood.offer(price, index, (index - 1, x - 1), Parent::Right, x <= goal.x);
                }
                if x + 1 < width {
                    flood.offer(price, index, (index + 1, x + 1), Parent::Left, x >= goal.x);
                }
                if index >= width {
                    let farther = index < row + width;
                    flood.offer(price, index, (index - width, x), Parent::Down, farther);
                }
                if index + width < grid.cell_count() {
                    flood.offer(price, index, (index + width, x), Parent::Up, index >= row);
                }
            }
            level.clear();
            std::mem::swap(&mut level, &mut flood.next_level);
            let far = flood.later.peek().map(|Reverse((price, _))| price.get());
            let wait = flood.due.rotate_right((price % 64) as u32).trailing_zeros() as usize;
            price = match far {
                _ if !level.is_empty() => price + 1,
                _ if wait < 64 && far.is_none_or(|far| far - price > wait) => price + wait,
                Some(far) => far,
                None => return (flood.costs, flood.arrows),
            };
            let bucket = price % 64;
            if flood.due & (1 << bucket) != 0 {
                flood.due ^= 1 << bucket;
                let mut cells = std::mem::take(&mut flood.soon[bucket]);
                level.append(&mut cells);
                flood.spare.push(cells);
            }
            while let Some(head) = flood.later.peek_mut() {
                if head.0.0.get() != price {
                    break;
                }
                let index = PeekMut::pop(head).0.1;
                level.push((index, W::pack(index.get() % width)));
            }
        }
    }

    // Keep the four probes in the level loop, not behind a call per edge.
    #[inline(always)]
    fn offer(
        &mut self,
        price: usize,
        index: usize,
        (next, x): (usize, usize),
        arrow: Parent,
        farther: bool,
    ) {
        if self.arrows[next] == Parent::Unseen {
            self.costs[next] = W::pack(price);
            let toll = self.grid.traversal_costs()[next];
            if let Some(offer) = price.checked_add(toll) {
                if toll == 1 {
                    self.next_level.push((W::pack(next), W::pack(x)));
                } else if toll < 64 {
                    let bucket = offer % 64;
                    if self.due & (1 << bucket) == 0 {
                        self.due |= 1 << bucket;
                        self.soon[bucket] = self.spare.pop().unwrap_or_default();
                    }
                    self.soon[bucket].push((W::pack(next), W::pack(x)));
                } else {
                    self.later.push(Reverse((W::pack(offer), W::pack(next))));
                }
            }
        } else if self.costs[next].get() != price || !self.takes_over(index, (next, x), farther) {
            // The goal and blocked cells cost zero, which no offer matches.
            return;
        }
        self.arrows[next] = arrow;
        // A step away from the goal through a unit cell keeps cost - h.
        // Every other step raises it.
        let level_run = farther && self.grid.traversal_costs()[index] == 1;
        self.anchors[next] = if level_run {
            self.anchors[index]
        } else {
            W::pack(index)
        };
    }

    // Whether A* expands `index` before the cell that `next` already points to,
    // given that both offered it the same price.
    fn takes_over(&mut self, index: usize, (next, x): (usize, usize), farther: bool) -> bool {
        let Self {
            grid,
            goal,
            costs,
            arrows,
            anchors,
            jumps,
            path,
            walked,
            ..
        } = self;
        let width = grid.width();
        let follow = |index| match arrows[index] {
            Parent::Left => index - 1,
            Parent::Right => index + 1,
            Parent::Up => index - width,
            Parent::Down => index + width,
            _ => index,
        };
        let rival = follow(next);
        if costs[index] == costs[rival] {
            if anchors[index] == anchors[rival] {
                // At equal cost the nearer cell ranks first, then the lower index.
                let row = goal.y * width;
                let nearer = match arrows[next] {
                    Parent::Left => x > goal.x,
                    Parent::Right => x < goal.x,
                    Parent::Up => next >= row + width,
                    _ => next < row,
                };
                return if farther == nearer {
                    index < rival
                } else {
                    farther
                };
            }
            // Rivals on a corner share a diagonal cell, which offered both the same price.
            // If just one took it, the other found a better branch. That branch goes first
            // if its last step raised cost - h.
            let shared = index + rival - next;
            let (mine, other) = (follow(index), follow(rival));
            if other == shared && anchors[index].get() == mine {
                return true;
            }
            if mine == shared && anchors[rival].get() == other {
                return false;
            }
        }
        // Cost - h never falls away from the goal, so each branch is worst in its first
        // run after the two split. Lift both cells until their runs share an anchor.
        let (mut a, mut b) = (index, rival);
        // Jumps need a table, so wait until single steps add up to one per cell.
        let limit = if *walked < anchors.len() {
            usize::MAX
        } else {
            32
        };
        let mut steps = 0;
        while anchors[a] != anchors[b] {
            if steps == limit {
                (a, b) = climb(anchors, jumps, path, a, b);
                break;
            }
            steps += 1;
            let (up_a, up_b) = (anchors[a].get(), anchors[b].get());
            if costs[up_a] >= costs[up_b] {
                a = up_a;
            } else {
                b = up_b;
            }
        }
        *walked += steps;
        let rank = |index: usize, h| (Reverse(costs[index].get() - h), h, index);
        let h = |index| manhattan_distance(grid.point_from_index(index), *goal);
        rank(a, h(a)) < rank(b, h(b))
    }
}

// Finishes a long climb in logarithmic steps. Uniform heavy ground with scattered
// walls has many ties between branches that split near the goal. A jump's length
// depends only on its depth, so cells at equal depth can compare jumps.
fn climb<W: Word>(
    anchors: &[W],
    jumps: &mut Vec<(W, W)>,
    path: &mut Vec<usize>,
    a: usize,
    b: usize,
) -> (usize, usize) {
    // Zero depth marks a cell without a jump. The goal is its own anchor.
    jumps.resize(anchors.len(), (W::pack(0), W::pack(0)));
    let up = |cell: usize| anchors[cell].get();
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
            let jump = if even { farther } else { anchors[cell] };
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
mod tests {
    use super::*;
    use crate::{AStar, Pathfinder, SearchRequest};

    // Rivals whose branches split near the goal, in every queue and table width.
    #[test]
    fn matches_astar_steps_where_equal_routes_split_far_apart() {
        let goal = Point::new(0, 0);
        for (size, mut seed) in [(48, 2u32), (64, 99)] {
            let mut rand = || {
                seed ^= seed << 13;
                seed ^= seed >> 17;
                seed ^= seed << 5;
                seed as usize
            };
            for tolls in [&[3][..], &[1, 2, 5, 70], &[1, 1, u32::MAX as usize]] {
                let mut grid = Grid::new(size, size).unwrap();
                for index in 1..grid.cell_count() {
                    let point = grid.point_from_index(index);
                    let toll = tolls[rand() % tolls.len()];
                    grid.set_traversal_cost(point, toll).unwrap();
                    if rand() % 5 == 0 {
                        grid.set_cell(point, crate::Cell::Blocked).unwrap();
                    }
                }
                let map = CanonicalAStarField::new(&grid, goal).unwrap();
                for start in (0..grid.cell_count()).step_by(37) {
                    let request = SearchRequest::new(grid.point_from_index(start), goal);
                    assert_eq!(
                        map.query(request.start),
                        AStar.search(&grid, request).map(|r| r.path().cloned()),
                        "{size} {tolls:?} {request:?}"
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
