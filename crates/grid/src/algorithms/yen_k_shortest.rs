//! Yen's algorithm with shared storage for Dijkstra spur searches.

use std::{
    cmp::Ordering,
    collections::{BTreeSet, BinaryHeap},
    ops::Range,
};

use super::bfs::{Parent, bfs_stride, check_first_expansion};
use crate::{
    grid::Grid,
    path::Path,
    search::{BudgetWatch, GridSearchError, SearchOutcome, SearchRequest, SearchStats},
};

/// Result type for ranked-path search: up to `k` paths or no-path, with stats.
pub type KShortestPathsResult = Result<SearchOutcome<Vec<Path>, SearchStats>, GridSearchError>;

/// Ranks distinct four-way paths without repeated cells. Defaults to three.
///
/// Each entered cell costs its traversal cost; the start is free. Routes
/// can overlap. Use [`crate::AStar`] for a single route instead.
#[derive(Debug, Clone, Copy)]
pub struct YenKShortest {
    /// Maximum number of ranked paths to return.
    pub k: usize,
}

impl Default for YenKShortest {
    fn default() -> Self {
        Self { k: 3 }
    }
}

impl YenKShortest {
    /// Algorithm identifier for logs.
    pub const NAME: &str = "yen-k-shortest";

    /// Finds up to `k` ranked loopless paths for `request`.
    ///
    /// Costs never decrease. The first path matches unlimited [`crate::Dijkstra`]
    /// in steps and price. Other ties are deterministic, without a global
    /// lexicographic guarantee. Totals through `usize::MAX` are valid; larger
    /// totals are skipped. Fewer than `k` may exist. With no representable
    /// route, returns `NoPath`. With `k == 0`, validates endpoints and returns
    /// `NoPath` with zero visits regardless of connectivity. Otherwise a valid
    /// stationary trip returns one path with one visit, without checking caps.
    ///
    /// One budget spans the initial search and every fork. Counts include
    /// replayed visits for reused forks. `visited_nodes` saturates at
    /// `usize::MAX`, meaning at least that many visits. A deadline still
    /// applies after saturation. An explicit expansion cap, even `usize::MAX`,
    /// remains an exact limit. The budget does not bound memory or total
    /// call time. Rerun on the current grid after edits.
    ///
    /// # Errors
    /// Invalid endpoints or an exhausted shared search budget return
    /// [`GridSearchError`] without partial results. Only a valid goal completing
    /// the entire search wins at the visit cap. A moving trip checks even a
    /// zero cap after counting the first visit.
    pub fn k_shortest(&self, grid: &Grid, request: SearchRequest) -> KShortestPathsResult {
        crate::search::validate_request(grid, request)?;

        if self.k == 0 {
            return Ok(SearchOutcome::no_path(SearchStats { visited_nodes: 0 }));
        }

        if request.start == request.goal {
            let path =
                Path::from_steps(vec![request.start]).expect("path contains at least one point");
            return Ok(SearchOutcome::found(
                vec![path],
                SearchStats { visited_nodes: 1 },
            ));
        }

        check_first_expansion(request.budget)?;
        let mut search = SpurSearch::new(grid, request);
        let stride = search.stride;
        let start_index = request.start.y * stride + request.start.x;
        let (Some(cost), _) = search.run(start_index, &[], 0, self.k == 1)? else {
            return Ok(SearchOutcome::no_path(SearchStats {
                visited_nodes: search.visited_nodes,
            }));
        };
        let mut nodes = Vec::new();
        search.write_route(&[start_index], cost, &mut nodes);

        let mut accepted = vec![RankedPath { cost, nodes }];
        let mut route = RankedPath {
            cost: 0,
            nodes: Vec::new(),
        };
        let mut candidates: BTreeSet<RankedPath> = BTreeSet::new();
        // Visits at every fork of each accepted path but the last.
        let mut fork_visits: Vec<Vec<usize>> = Vec::new();
        let mut banned_next = Vec::new();

        while accepted.len() < self.k {
            let (previous, earlier) = accepted.split_last().expect("at least the first path");
            let nodes = previous.nodes.as_slice();
            let mut visits = vec![0; nodes.len() - 1];
            // Cells shared with the closest earlier paths, and where those go next.
            let mut shared = 0;
            for (path, path_visits) in earlier.iter().zip(&fork_visits) {
                let common = path.nodes.iter().zip(nodes);
                let common = common.take_while(|(a, b)| a == b).count();
                // Later paths overwrite these with the latest visits from each root.
                visits[..common].copy_from_slice(&path_visits[..common]);
                if common > shared {
                    shared = common;
                    banned_next.clear();
                }
                if common == shared {
                    banned_next.push(path.nodes[common]);
                }
            }

            // Forks before the last shared cell have the same root and bans as in
            // their latest search, whose route was already considered. Charge the
            // same visits without searching again.
            let first_new = shared.saturating_sub(1);
            for &count in &visits[..first_new] {
                search.charge(count)?;
            }
            search.set_root(&nodes[..first_new], Parent::Root);
            let mut root_cost = segment_cost(grid, &nodes[..=first_new]);

            // No more candidates than this can still be accepted.
            let wanted = self.k - accepted.len();
            for fork in first_new..nodes.len() - 1 {
                if fork > first_new {
                    root_cost += segment_cost(grid, &nodes[fork - 1..=fork]);
                    // No earlier path shares this root.
                    banned_next.clear();
                }
                banned_next.push(nodes[fork + 1]);

                let last_fork = wanted == 1 && fork + 2 == nodes.len();
                let (cost, count) = search.run(nodes[fork], &banned_next, root_cost, last_fork)?;
                visits[fork] = count;
                let Some(cost) = cost else {
                    continue;
                };

                // Every accepted path with this root has its next step banned, so
                // the route is new. Copy it only when it can still be accepted.
                let worst = candidates.last().filter(|_| candidates.len() == wanted);
                if worst.is_some_and(|worst| cost > worst.cost) {
                    continue;
                }
                route.cost = cost;
                search.write_route(&nodes[..=fork], cost, &mut route.nodes);
                if worst.is_none() {
                    candidates.insert(route.clone());
                } else if worst.is_some_and(|worst| route < *worst) {
                    let worst = candidates.pop_last().expect("the set is full");
                    candidates.insert(std::mem::replace(&mut route, worst));
                }
            }
            search.set_root(&nodes[..nodes.len() - 1], Parent::Unseen);
            banned_next.clear();
            fork_visits.push(visits);

            let Some(next_best) = candidates.pop_first() else {
                break;
            };
            accepted.push(next_best);
        }

        // Release the search storage before building the answer.
        let visited_nodes = search.visited_nodes;
        drop((search, fork_visits, route));
        let paths = accepted
            .into_iter()
            .map(|ranked| {
                let steps: Vec<_> = ranked
                    .nodes
                    .iter()
                    .map(|&index| crate::Point::new(index % stride, index / stride))
                    .collect();
                Path::from_steps_with_cost(steps, ranked.cost)
                    .expect("path contains at least one point")
            })
            .collect();

        Ok(SearchOutcome::found(paths, SearchStats { visited_nodes }))
    }
}

/// One ranked loopless path as node indices, ordered by cost then nodes.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct RankedPath {
    cost: usize,
    nodes: Vec<usize>,
}

/// Sum of entered-cell costs along `nodes` (the first node costs nothing).
fn segment_cost(grid: &Grid, nodes: &[usize]) -> usize {
    if grid.is_unit_cost() {
        return nodes.len() - 1;
    }
    nodes[1..]
        .iter()
        .map(|&index| {
            grid.traversal_cost_at_index(index)
                .expect("path nodes are walkable")
        })
        .sum()
}

/// Dijkstra searches to one goal that share storage, a budget and a visit count.
struct SpurSearch<'a> {
    grid: &'a Grid,
    goal: usize,
    /// Only unit layers use padded rows. Padding preserves row-major ties.
    stride: usize,
    watch: BudgetWatch,
    visited_nodes: usize,
    /// `Root` cells are on the root path, which no spur may enter.
    parents: Vec<Parent>,
    /// This range plus a stride on either side covers every marked parent.
    expanded: Range<usize>,
    frontier: BinaryHeap<FrontierEntry>,
    /// For small weights, replace the heap with a ring of equal-price layers.
    buckets: Vec<Vec<usize>>,
    current: Vec<usize>,
    next: Vec<usize>,
    start_y: usize,
    prepared_depth: usize,
}

impl<'a> SpurSearch<'a> {
    fn new(grid: &'a Grid, request: SearchRequest) -> Self {
        const BUCKET_CAPACITY: usize = 16;
        let watch = BudgetWatch::start(request.budget);
        // A deadline needs individual visits in Dijkstra order, even on unit grids.
        let unit = grid.is_unit_cost() && request.budget.max_duration.is_none();
        let (stride, parents) = if unit {
            (bfs_stride(grid), Parent::for_bfs(grid, request.start.y))
        } else {
            (grid.width(), vec![Parent::Unseen; grid.cell_count()])
        };
        let bound = grid.max_assigned_cost();
        // Only reserve a ring if its prices fit the occupancy mask and
        // there are enough cells to amortize the per-bucket storage.
        let buckets =
            if !unit && bound <= u64::BITS as usize && BUCKET_CAPACITY * bound <= grid.cell_count()
            {
                (0..bound.next_power_of_two())
                    .map(|_| Vec::with_capacity(BUCKET_CAPACITY))
                    .collect()
            } else {
                Vec::new()
            };
        let capacity = if unit || !buckets.is_empty() {
            grid.width().min(grid.height()).clamp(4, 64)
        } else {
            0
        };
        Self {
            grid,
            goal: request.goal.y * stride + request.goal.x,
            stride,
            watch,
            visited_nodes: 0,
            parents,
            expanded: 0..0,
            frontier: BinaryHeap::new(),
            buckets,
            current: Vec::with_capacity(capacity),
            next: Vec::with_capacity(if unit { capacity } else { 0 }),
            start_y: request.start.y,
            prepared_depth: 0,
        }
    }

    fn check_budget(&self, visits: usize) -> Result<(), GridSearchError> {
        self.watch
            .check(self.visited_nodes.saturating_add(visits))
            .map_err(crate::search::budget_error)
    }

    /// First visit in this fork that could exhaust the shared budget. A
    /// deadline still needs every check, even after the total saturates.
    fn first_check(&self) -> usize {
        let budget = self.watch.budget();
        if budget.max_duration.is_some() {
            return 1;
        }
        budget.max_expansions.map_or(usize::MAX, |limit| {
            limit.saturating_sub(self.visited_nodes).max(1)
        })
    }

    /// A reused fork must still stop at the same visit as a fresh search.
    fn charge(&mut self, visits: usize) -> Result<(), GridSearchError> {
        for count in self.first_check()..=visits {
            self.check_budget(count)?;
        }
        self.visited_nodes = self.visited_nodes.saturating_add(visits);
        Ok(())
    }

    /// Marks the cells before the next fork, or releases them after a round.
    fn set_root(&mut self, nodes: &[usize], mark: Parent) {
        for &index in nodes {
            self.parents[index] = mark;
        }
    }

    /// Returns the least total cost avoiding the root and a first step to
    /// `banned_next`, plus the exact visits to charge if this fork is reused.
    fn run(
        &mut self,
        start: usize,
        banned_next: &[usize],
        root_cost: usize,
        last_fork: bool,
    ) -> Result<(Option<usize>, usize), GridSearchError> {
        // Forget the latest search but keep the root and known walls.
        let width = self.stride;
        if !self.expanded.is_empty() {
            let from = self.expanded.start.saturating_sub(width);
            let to = self.parents.len().min(self.expanded.end + width);
            for parent in &mut self.parents[from..to] {
                *parent = match *parent {
                    Parent::Root | Parent::Blocked => *parent,
                    _ => Parent::Unseen,
                };
            }
        }
        self.expanded = start..start + 1;
        self.parents[start] = Parent::Root;
        if self.stride != self.grid.width() {
            return self.unit_layers(start, banned_next, root_cost, last_fork);
        }
        self.frontier.clear();
        for bucket in &mut self.buckets {
            bucket.clear();
        }
        self.current.clear();
        let mut cost_so_far = 0usize;
        let mut index = start;
        let mut waiting = 0u64;
        let mask = self.buckets.len().saturating_sub(1);
        // A fork visits each cell at most once. Its count still fits even
        // when the request total has saturated and cannot give us a delta.
        let mut visits = 0;
        let check_at = self.first_check();
        let cost = loop {
            visits += 1;
            if index == self.goal {
                let cost = root_cost.checked_add(cost_so_far);
                // Only a valid goal that finishes the whole request wins at the cap.
                if !last_fork || cost.is_none() {
                    self.check_budget(visits)?;
                }
                break cost;
            }
            if visits >= check_at {
                self.check_budget(visits)?;
            }

            self.expanded.start = self.expanded.start.min(index);
            self.expanded.end = self.expanded.end.max(index + 1);

            // All steps into a cell cost the same, so the first cell to reach it
            // in visit order is its cheapest parent and wins every tie.
            let mut reach = |next: usize, parent: Parent| {
                if self.parents.get(next) != Some(&Parent::Unseen)
                    || (index == start && banned_next.contains(&next))
                {
                    return;
                }
                let Some(step) = self.grid.traversal_cost_at_index(next) else {
                    self.parents[next] = Parent::Blocked;
                    return;
                };
                let Some(cost_so_far) = cost_so_far.checked_add(step) else {
                    return;
                };
                self.parents[next] = parent;
                if self.buckets.is_empty() {
                    self.frontier.push(FrontierEntry {
                        cost_so_far,
                        index: next,
                    });
                } else {
                    self.buckets[cost_so_far & mask].push(next);
                    waiting |= 1 << (step - 1);
                }
            };
            let x = index % width;
            if x > 0 {
                reach(index - 1, Parent::Right);
            }
            if x + 1 < width {
                reach(index + 1, Parent::Left);
            }
            reach(index.wrapping_sub(width), Parent::Down);
            reach(index + width, Parent::Up);

            if let Some(next) = self.current.pop() {
                index = next;
            } else if waiting != 0 {
                // With costs bounded by the ring size, bit i means at least
                // one visit is waiting at distance cost_so_far + i + 1.
                let advance = waiting.trailing_zeros() + 1;
                waiting = waiting.checked_shr(advance).unwrap_or(0);
                cost_so_far += advance as usize;
                std::mem::swap(&mut self.current, &mut self.buckets[cost_so_far & mask]);
                // Pop the smallest row-major index first, even across different step prices.
                self.current.sort_unstable_by(|a, b| b.cmp(a));
                index = self.current.pop().expect("occupied bucket");
            } else if let Some(next) = self.frontier.pop() {
                cost_so_far = next.cost_so_far;
                index = next.index;
            } else {
                break None;
            }
        };
        self.visited_nodes = self.visited_nodes.saturating_add(visits);
        Ok((cost, visits))
    }

    fn unit_layers(
        &mut self,
        start: usize,
        banned_next: &[usize],
        root_cost: usize,
        last_fork: bool,
    ) -> Result<(Option<usize>, usize), GridSearchError> {
        let width = self.stride;
        let check_at = self.first_check();
        self.current.clear();
        self.current.push(start);
        // Banned successors are walkable. Exclude just the edge from this fork.
        self.set_root(banned_next, Parent::Root);
        let mut visits = 0;
        let mut cost = root_cost;
        let found = loop {
            if cost != root_cost && self.parents[self.goal] != Parent::Unseen {
                // Count this price only through the goal. A finishing goal
                // wins at the cap, but any earlier visit must still stop.
                visits += self.current.iter().filter(|&&i| i < self.goal).count() + 1;
                if visits - usize::from(last_fork) >= check_at {
                    self.check_budget(check_at)?;
                }
                break Some(cost);
            }
            visits += self.current.len();
            if visits >= check_at {
                self.check_budget(check_at)?;
            }
            // Including the root, the layer is `cost` steps from the original
            // start. Fold in each row's walls only the first time it can matter.
            if cost == self.prepared_depth && cost < self.grid.height() {
                self.prepared_depth += 1;
                Parent::prepare_layer(
                    self.grid,
                    &mut self.parents,
                    self.start_y,
                    self.prepared_depth,
                );
            }
            self.next.clear();
            let mut reach = |next: usize, parent: Parent| {
                if let Some(slot @ Parent::Unseen) = self.parents.get_mut(next) {
                    *slot = parent;
                    self.next.push(next);
                    // The row on either side of the range is reset too, so
                    // only vertical steps can extend the rows to clear.
                    if parent == Parent::Up {
                        self.expanded.end = self.expanded.end.max(next + 1);
                    } else if parent == Parent::Down {
                        self.expanded.start = self.expanded.start.min(next);
                    }
                }
            };
            // For each destination the cheapest parent with the lowest index
            // wins: above, left, right, below. No need to sort the layer.
            for &index in &self.current {
                reach(index + width, Parent::Up);
            }
            for &index in &self.current {
                reach(index + 1, Parent::Left);
            }
            for &index in &self.current {
                reach(index.wrapping_sub(1), Parent::Right);
            }
            for &index in &self.current {
                reach(index.wrapping_sub(width), Parent::Down);
            }
            if cost == root_cost {
                self.set_root(banned_next, Parent::Unseen);
            }
            if self.next.is_empty() {
                break None;
            }
            std::mem::swap(&mut self.current, &mut self.next);
            cost += 1;
        };
        self.visited_nodes = self.visited_nodes.saturating_add(visits);
        Ok((found, visits))
    }

    /// Writes `root` and the spur that the latest search found from its end.
    fn write_route(&self, root: &[usize], cost: usize, nodes: &mut Vec<usize>) {
        nodes.clear();
        if self.grid.is_unit_cost() {
            nodes.reserve(cost + 1);
        }
        nodes.extend_from_slice(root);
        let mut index = self.goal;
        loop {
            let parent = match self.parents[index] {
                Parent::Root => break,
                Parent::Left => index - 1,
                Parent::Right => index + 1,
                Parent::Up => index - self.stride,
                Parent::Down => index + self.stride,
                Parent::Unseen | Parent::Blocked => unreachable!("only reached cells have a path"),
            };
            nodes.push(index);
            index = parent;
        }
        nodes[root.len()..].reverse();
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct FrontierEntry {
    cost_so_far: usize,
    index: usize,
}

impl Ord for FrontierEntry {
    fn cmp(&self, other: &Self) -> Ordering {
        // Compare cost, then row-major index, in one step.
        let rank =
            |entry: &Self| ((entry.cost_so_far as u128) << usize::BITS) | entry.index as u128;
        rank(other).cmp(&rank(self))
    }
}

impl PartialOrd for FrontierEntry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        algorithms::{dijkstra::Dijkstra, yen_k_shortest::YenKShortest},
        grid::{Cell, Grid},
        path::Path,
        point::Point,
        search::{BudgetExhausted, GridSearchError, Pathfinder, SearchBudget, SearchRequest},
    };

    #[test]
    fn first_path_matches_dijkstra_and_costs_are_ranked() {
        let mut grid = Grid::new(5, 5).expect("grid dimensions are valid");
        grid.set_cell(Point::new(2, 2), Cell::Blocked)
            .expect("valid grid edit");
        let request = SearchRequest::new(Point::new(0, 2), Point::new(4, 2));

        let outcome = YenKShortest { k: 4 }
            .k_shortest(&grid, request)
            .expect("endpoints are walkable");
        let dijkstra = Dijkstra
            .search(&grid, request)
            .expect("endpoints are walkable");

        let paths = outcome.path().expect("open detour exists");
        assert_eq!(paths.first(), dijkstra.path());
        for window in paths.windows(2) {
            assert!(window[0].cost() <= window[1].cost());
        }
    }

    #[test]
    fn equal_prices_preserve_fork_order_and_count_the_last_failed_fork() {
        // A forced first step leads into a 3x3 room. Scaling all prices
        // must not change which side wins each tie or how many visits we pay.
        let mut grid = Grid::new(32, 32).unwrap();
        let cell = |i: usize| Point::new(i % 4, i / 4);
        for i in [0, 8, 12, 13, 14, 15] {
            grid.set_cell(cell(i), Cell::Blocked).unwrap();
        }
        for y in 0..3 {
            grid.set_cell(Point::new(4, y), Cell::Blocked).unwrap();
        }
        let trip = SearchRequest::new(cell(4), cell(7));
        let patrol = YenKShortest::default();
        for price in [1, 64, 65] {
            for i in 0..12 {
                if grid.is_walkable(cell(i)) {
                    grid.set_traversal_cost(cell(i), price).unwrap();
                }
            }
            let paths: [&[usize]; 3] = [&[4, 5, 6, 7], &[4, 5, 1, 2, 3, 7], &[4, 5, 1, 2, 6, 7]];
            let expected = paths.map(|path| {
                let steps = path.iter().copied().map(cell).collect();
                Path::from_steps_with_cost(steps, (path.len() - 1) * price).unwrap()
            });
            // 7 initial visits, then 1+9+8 and 1+7+1+3+1 including the reused fork.
            let capped = trip.with_budget(SearchBudget::max_expansions(38));
            assert_eq!(
                patrol.k_shortest(&grid, capped),
                Err(GridSearchError::BudgetExhausted(
                    BudgetExhausted::Expansions {
                        limit: 38,
                        expansions: 38,
                    }
                ))
            );
            let outcome = patrol.k_shortest(&grid, trip).unwrap();
            assert_eq!(outcome.stats().visited_nodes, 38);
            assert_eq!(outcome.path().unwrap(), &expected);
        }
    }

    #[test]
    fn paths_are_loopless_and_distinct() {
        let grid = Grid::new(4, 3).expect("grid dimensions are valid");
        let outcome = YenKShortest { k: 3 }
            .k_shortest(
                &grid,
                SearchRequest::new(Point::new(0, 1), Point::new(3, 1)),
            )
            .expect("endpoints are walkable");

        let paths = outcome.path().expect("open grid has paths");
        assert_eq!(paths.len(), 3);
        for path in paths {
            let mut seen = std::collections::BTreeSet::new();
            for step in path.steps() {
                assert!(seen.insert((step.x, step.y)), "path revisits {step:?}");
            }
        }
        for first_position in 0..paths.len() {
            for second_position in first_position + 1..paths.len() {
                assert_ne!(
                    paths[first_position].steps(),
                    paths[second_position].steps()
                );
            }
        }
    }

    #[test]
    fn corridor_returns_single_path() {
        let mut grid = Grid::new(5, 3).expect("grid dimensions are valid");
        for x in 0..5 {
            for y in [0usize, 2] {
                grid.set_cell(Point::new(x, y), Cell::Blocked)
                    .expect("valid grid edit");
            }
        }
        let outcome = YenKShortest { k: 5 }
            .k_shortest(
                &grid,
                SearchRequest::new(Point::new(0, 1), Point::new(4, 1)),
            )
            .expect("endpoints are walkable");
        assert_eq!(outcome.path().map(Vec::len), Some(1));
    }

    #[test]
    fn skips_overflowing_spur_and_keeps_later_max_cost_route() {
        let [start, toll, fork, goal] = [0, 1, 2, 3].map(|x| Point::new(x, 0));
        let mut grid = Grid::new(4, 2).unwrap();
        grid.set_cell(Point::new(0, 1), Cell::Blocked).unwrap();
        grid.set_traversal_cost(toll, usize::MAX - 4).unwrap();
        // Detouring at the toll costs MAX + 1; detouring at the fork costs MAX.
        grid.set_traversal_cost(Point::new(1, 1), 2).unwrap();

        let outcome = YenKShortest { k: 3 }
            .k_shortest(&grid, SearchRequest::new(start, goal))
            .unwrap();
        let paths = outcome.path().unwrap();
        assert_eq!(paths.len(), 2);
        assert_eq!(paths[0].cost(), usize::MAX - 2);
        assert_eq!(paths[0].steps(), &[start, toll, fork, goal]);
        assert_eq!(paths[1].cost(), usize::MAX);
        assert_eq!(
            paths[1].steps(),
            &[start, toll, fork, Point::new(2, 1), Point::new(3, 1), goal]
        );
    }

    #[test]
    fn only_a_goal_finishing_the_request_wins_at_the_cap() {
        let mut grid = Grid::new(2, 2).unwrap();
        let detour = Point::new(0, 1);
        grid.set_cell(detour, Cell::Blocked).unwrap();
        let request = SearchRequest::new(Point::new(0, 0), Point::new(1, 0));
        let capped = |limit| request.with_budget(SearchBudget::max_expansions(limit));
        let first = Dijkstra.search(&grid, capped(2)).unwrap();
        assert_eq!(first.stats().visited_nodes, 2);
        let one = YenKShortest { k: 1 }.k_shortest(&grid, capped(2)).unwrap();
        assert_eq!(one.path().unwrap(), &[first.path().unwrap().clone()]);
        assert_eq!(one.stats(), first.stats());

        // The second route takes four more visits around the square.
        grid.set_cell(detour, Cell::Open).unwrap();
        let two = YenKShortest { k: 2 };
        for limit in [2, 5] {
            assert_eq!(
                two.k_shortest(&grid, capped(limit)),
                Err(GridSearchError::BudgetExhausted(
                    BudgetExhausted::Expansions {
                        limit,
                        expansions: limit,
                    }
                ))
            );
        }
        let both = two.k_shortest(&grid, capped(6)).unwrap();
        assert_eq!(both.stats().visited_nodes, 6);
        assert_eq!(both.path().unwrap().len(), 2);
        assert_eq!(both.path().unwrap()[1].cost(), 3);
    }

    #[test]
    fn saturated_total_preserves_the_fork_charge_and_explicit_limit() {
        // Seed the total instead of making billions of visits on a 32-bit grid.
        let grid = Grid::new(3, 1).unwrap();
        let request = SearchRequest::new(Point::new(0, 0), Point::new(2, 0));
        let mut search = super::SpurSearch::new(&grid, request);
        search.visited_nodes = usize::MAX - 1;
        let (cost, visits) = search.run(0, &[], 0, false).unwrap();
        assert_eq!((cost, visits), (Some(2), 3));
        assert_eq!(search.visited_nodes, usize::MAX);
        search.charge(visits).unwrap();
        assert_eq!(search.visited_nodes, usize::MAX);

        search.watch = super::BudgetWatch::start(SearchBudget::max_expansions(usize::MAX));
        search.visited_nodes = usize::MAX - 2;
        assert_eq!(
            search.charge(visits),
            Err(GridSearchError::BudgetExhausted(
                BudgetExhausted::Expansions {
                    limit: usize::MAX,
                    expansions: usize::MAX,
                }
            ))
        );
    }

    #[test]
    fn repeated_forks_count_against_the_shared_budget() {
        const MAX: usize = usize::MAX;
        let cell = |index: usize| Point::new(index % 5, index / 5);
        let mut grid = Grid::new(5, 2).unwrap();
        grid.set_cell(cell(5), Cell::Blocked).unwrap();
        for (index, cost) in [(1, MAX - 7), (6, 3), (7, 2), (8, 2)] {
            grid.set_traversal_cost(cell(index), cost).unwrap();
        }
        let search = |limit| {
            let budget = SearchBudget::max_expansions(limit);
            let request = SearchRequest::new(cell(0), cell(4)).with_budget(budget);
            YenKShortest { k: 8 }.k_shortest(&grid, request)
        };

        for limit in 1..=72 {
            let expansions = limit;
            let stopped = BudgetExhausted::Expansions { limit, expansions };
            assert_eq!(
                search(limit),
                Err(GridSearchError::BudgetExhausted(stopped))
            );
        }
        let outcome = search(73).unwrap();
        assert_eq!(outcome.stats().visited_nodes, 72);
        let routes: [(usize, &[usize]); 4] = [
            (MAX - 4, &[0, 1, 2, 3, 4]),
            (MAX - 1, &[0, 1, 2, 3, 8, 9, 4]),
            (MAX, &[0, 1, 2, 7, 8, 3, 4]),
            (MAX, &[0, 1, 2, 7, 8, 9, 4]),
        ];
        let expected = routes.map(|(cost, route)| {
            let steps = route.iter().map(|&index| cell(index)).collect();
            Path::from_steps_with_cost(steps, cost).unwrap()
        });
        assert_eq!(outcome.path().unwrap(), &expected);
    }

    #[test]
    fn reports_when_no_path_exists() {
        let mut grid = Grid::new(3, 3).expect("grid dimensions are valid");
        for x in 0..3 {
            grid.set_cell(Point::new(x, 1), Cell::Blocked)
                .expect("valid grid edit");
        }
        let outcome = YenKShortest::default()
            .k_shortest(
                &grid,
                SearchRequest::new(Point::new(0, 0), Point::new(2, 2)),
            )
            .expect("endpoints are walkable");
        assert!(!outcome.is_found());
    }
}
