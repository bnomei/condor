//! Private candidate: Canonical A* Field for many starts on one static grid.
//!
//! A second flood over optimal edges can amortize A*'s tie breaking across
//! starts. Unlike ordinary reverse parents, queries must match A*'s exact
//! steps, cost and no-path result, including on weighted grids. Rebuild for
//! a new grid or goal. Online visits and budget decisions are out of scope.
//!
//! Next: replay shared goals with terrain edits and charge each rebuild.
//! Before promotion, require path parity (`just test-grid-lib astar_arrows`)
//! and a repeatable setup-inclusive win on representative workloads against
//! A* and applicable fields. Check the family with `just test-fast grid_preprocessing`.

use std::{
    cmp::Reverse,
    collections::{BinaryHeap, VecDeque},
};

use super::{
    bfs::{Parent, append_ancestors},
    jps_cardinal::manhattan_distance,
};
use crate::{Grid, GridSearchError, Path, Point};

pub(super) struct CanonicalAStarField {
    grid: Grid,
    costs: Vec<usize>,
    arrows: Vec<Parent>,
}

impl CanonicalAStarField {
    pub const CANDIDATE_ID: &str = "static-weighted-grid/canonical-astar-field";

    pub(super) fn new(grid: &Grid, goal: Point) -> Result<Self, GridSearchError> {
        if !grid.is_walkable(goal) {
            return Err(GridSearchError::InvalidGoal { point: goal });
        }
        let root = grid.index_of(goal).expect("walkable goal");
        let costs = prices(grid, root);
        let arrows = canonical_arrows(grid, goal, root, &costs);
        Ok(Self {
            grid: grid.clone(),
            costs,
            arrows,
        })
    }

    pub(super) fn query(&self, start: Point) -> Result<Option<Path>, GridSearchError> {
        if !self.grid.is_walkable(start) {
            return Err(GridSearchError::InvalidStart { point: start });
        }
        let index = self.grid.index_of(start).expect("walkable start");
        if self.arrows[index] == Parent::Unseen {
            return Ok(None);
        }
        let mut steps = vec![start];
        append_ancestors(self.grid.width(), &self.arrows, index, &mut steps);
        Ok(Some(
            Path::from_steps_with_cost(steps, self.costs[index]).expect("path includes the start"),
        ))
    }
}

// Pop by price including the current cell. Every neighbor receives the same
// offer, so the first offer is final. Only the goal has a true zero cost.
// A free start can have a finite cost even when entering it would overflow.
fn prices(grid: &Grid, root: usize) -> Vec<usize> {
    let mut costs = vec![0; grid.cell_count()];
    let mut unit = VecDeque::from([(grid.traversal_costs()[root], root)]);
    let mut weighted = BinaryHeap::new();
    loop {
        // Unit offers are already sorted: each is the last popped price + 1.
        let (price, index) = match (unit.front(), weighted.peek()) {
            (Some((d, _)), Some(Reverse((other, _)))) if d > other => weighted.pop().unwrap().0,
            (Some(_), _) => unit.pop_front().unwrap(),
            (_, Some(_)) => weighted.pop().unwrap().0,
            _ => return costs,
        };
        grid.for_each_neighbor4(grid.point_from_index(index), |_, next| {
            if next == root || costs[next] != 0 {
                return;
            }
            costs[next] = price;
            let toll = grid.traversal_costs()[next];
            if let Some(offer) = price.checked_add(toll) {
                if toll == 1 {
                    unit.push_back((offer, next));
                } else {
                    weighted.push(Reverse((offer, next)));
                }
            }
        });
    }
}

// On a cheapest path of price U, A* orders by U - (cost - h), then h, then
// cell index. The order is independent of U. Between two common vertices
// the branch containing the worst-ranked interior vertex loses: until the
// other branch finishes, it always exposes a better vertex. This rule holds
// in reverse too, so first discovery fixes the forward arrow for every start.
fn canonical_arrows(grid: &Grid, goal: Point, root: usize, costs: &[usize]) -> Vec<Parent> {
    let mut arrows = vec![Parent::Unseen; grid.cell_count()];
    arrows[root] = Parent::Root;
    // Each frame owns the tails of both buffers. Pop the lowest index first
    // at equal h. A reverse tight edge raises cost - h by toll ± 1, so a
    // strict rise interrupts this layer and all its descendants go first.
    let mut layer = vec![root];
    let mut later = Vec::new();
    let mut groups = vec![(0, 0)];
    while let Some(&(base, pending)) = groups.last() {
        if layer.len() == base {
            if later.len() == pending {
                groups.pop();
                continue;
            }
            layer.extend(later.drain(pending..));
            layer[base..].sort_unstable_by(|a, b| b.cmp(a));
        }
        let index = layer.pop().unwrap();
        let toll = grid.traversal_costs()[index];
        let Some(offer) = costs[index].checked_add(toll) else {
            continue;
        };
        let point = grid.point_from_index(index);
        let h = manhattan_distance(point, goal);
        let old_len = layer.len();
        // At most one step per axis can decrease Manhattan distance.
        let mut closer = [0; 2];
        let mut count = 0;
        grid.for_each_neighbor4(point, |neighbor, next| {
            if costs[next] != offer || arrows[next] != Parent::Unseen {
                return;
            }
            arrows[next] = if point.x < neighbor.x {
                Parent::Left
            } else if point.x > neighbor.x {
                Parent::Right
            } else if point.y < neighbor.y {
                Parent::Up
            } else {
                Parent::Down
            };
            if manhattan_distance(neighbor, goal) < h {
                closer[count] = next;
                count += 1;
            } else if toll == 1 {
                later.push(next);
            } else {
                layer.push(next);
            }
        });
        // Drop empty continuations, then stack the smaller rise below the larger.
        if old_len == base && later.len() == pending {
            groups.pop();
        }
        if layer.len() > old_len {
            layer[old_len..].sort_unstable_by(|a, b| b.cmp(a));
            groups.push((old_len, later.len()));
        }
        if count != 0 {
            groups.push((layer.len(), later.len()));
            closer[..count].sort_unstable_by(|a, b| b.cmp(a));
            layer.extend_from_slice(&closer[..count]);
        }
    }
    arrows
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AStar, Pathfinder, SearchRequest};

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
