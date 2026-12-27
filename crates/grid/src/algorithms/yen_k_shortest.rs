//! Private candidate contract: Yen k-shortest loopless paths for static weighted grids.
//!
//! **Hypothesis:** ranked loopless alternatives (Yen's algorithm over the
//! family Dijkstra kernel) give patrol-variation and corridor-redundancy
//! evidence that single-path and all-optimal enumeration cannot: the k best
//! paths may have *different* costs.
//!
//! **Non-negotiable behavior:** paths are loopless, strictly ranked by the
//! established weighted cost model (sum of entered-cell `traversal_cost`),
//! deterministic under cost ties, and the first path always equals the
//! Dijkstra optimum. Standard invalid/found/no-path outcome; a shared
//! [`BudgetWatch`] spans all inner searches. A fork whose root and bans have not
//! changed keeps its answer, so its earlier visits are counted against the budget
//! and in the statistics again without repeating the search.
//!
//! **Evidence and promotion:** ordinary `grid_core` route
//! (`just test-fast grid_core`, `just clippy-target grid_core`). Not a
//! [`crate::Pathfinder`], so grid conformance and the bench lane do not cover
//! it directly: promotion is a product-need decision (G-GRID sign-off) plus a
//! small bench-lane extension bounding k-path overhead against a single
//! Dijkstra query; the first returned path must stay pinned to the Dijkstra
//! optimum. This remains
//! private: no feature, fixture, target, or separate harness route.

use std::{
    cmp::Ordering,
    collections::{BTreeSet, BinaryHeap},
    ops::Range,
};

use super::bfs::Parent;
use crate::{
    grid::Grid,
    path::Path,
    search::{BudgetWatch, GridSearchError, SearchOutcome, SearchRequest, SearchStats},
};

/// Result type for ranked-path search: up to `k` paths or no-path, with stats.
pub type KShortestPathsResult = Result<SearchOutcome<Vec<Path>, SearchStats>, GridSearchError>;

/// Candidate ranked enumerator of the `k` shortest loopless paths.
///
/// Cost model: sums per-cell `traversal_cost` on 4-connected edges, matching
/// [`super::dijkstra::Dijkstra`]. Returns fewer than `k` paths when the grid
/// admits fewer loopless routes.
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
    /// Stable algorithm identifier for logs and future portfolio wiring.
    pub const NAME: &str = "yen-k-shortest";

    /// Finds up to `k` ranked loopless paths for `request`.
    pub fn k_shortest(&self, grid: &Grid, request: SearchRequest) -> KShortestPathsResult {
        crate::search::validate_request(grid, request)?;
        let (Some(start_index), Some(goal_index)) =
            (grid.index_of(request.start), grid.index_of(request.goal))
        else {
            return Ok(SearchOutcome::no_path(SearchStats { visited_nodes: 0 }));
        };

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

        let mut search = SpurSearch::new(grid, goal_index, BudgetWatch::start(request.budget));
        let Some(cost) = search.run(start_index, &[], 0, self.k == 1)? else {
            return Ok(SearchOutcome::no_path(SearchStats {
                visited_nodes: search.visited_nodes,
            }));
        };
        let mut route = RankedPath {
            cost,
            nodes: Vec::new(),
        };
        search.write_route(&[start_index], &mut route.nodes);

        let mut accepted: Vec<RankedPath> = vec![route.clone()];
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

                let before = search.visited_nodes;
                let last_fork = wanted == 1 && fork + 2 == nodes.len();
                let cost = search.run(nodes[fork], &banned_next, root_cost, last_fork)?;
                visits[fork] = search.visited_nodes - before;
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
                search.write_route(&nodes[..=fork], &mut route.nodes);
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
                    .map(|&index| grid.point_from_index(index))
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
    watch: BudgetWatch,
    visited_nodes: usize,
    /// `Root` cells are on the root path, which no spur may enter.
    parents: Vec<Parent>,
    /// Bounds the cells the latest search expanded. It marked at most one row more.
    expanded: Range<usize>,
    frontier: BinaryHeap<FrontierEntry>,
}

impl<'a> SpurSearch<'a> {
    fn new(grid: &'a Grid, goal: usize, watch: BudgetWatch) -> Self {
        Self {
            grid,
            goal,
            watch,
            visited_nodes: 0,
            parents: vec![Parent::Unseen; grid.cell_count()],
            expanded: 0..0,
            frontier: BinaryHeap::new(),
        }
    }

    fn visit(&mut self) -> Result<(), GridSearchError> {
        self.visited_nodes += 1;
        self.watch
            .check(self.visited_nodes)
            .map_err(crate::search::budget_error)
    }

    /// A reused fork must still stop at the same visit as a fresh search.
    /// In particular, a deadline can expire even when the counter wraps to zero.
    fn charge(&mut self, visits: usize) -> Result<(), GridSearchError> {
        if self.watch.is_unlimited() {
            self.visited_nodes += visits;
        } else {
            for _ in 0..visits {
                self.visit()?;
            }
        }
        Ok(())
    }

    /// Marks the cells before the next fork, or releases them after a round.
    fn set_root(&mut self, nodes: &[usize], mark: Parent) {
        for &index in nodes {
            self.parents[index] = mark;
        }
    }

    /// Adds `start` to the root and returns the least total route cost,
    /// avoiding the root and a first step to `banned_next`.
    fn run(
        &mut self,
        start: usize,
        banned_next: &[usize],
        root_cost: usize,
        last_fork: bool,
    ) -> Result<Option<usize>, GridSearchError> {
        // Forget the latest search but keep the root and known walls.
        let width = self.grid.width();
        let from = self.expanded.start.saturating_sub(width);
        let to = self.parents.len().min(self.expanded.end + width);
        for parent in &mut self.parents[from..to] {
            if !matches!(parent, Parent::Root | Parent::Blocked) {
                *parent = Parent::Unseen;
            }
        }
        self.expanded = start..start + 1;
        self.parents[start] = Parent::Root;
        self.frontier.clear();

        let mut entry = FrontierEntry {
            cost_so_far: 0,
            index: start,
        };
        loop {
            let FrontierEntry { cost_so_far, index } = entry;
            if index == self.goal {
                let cost = root_cost.checked_add(cost_so_far);
                // Only a valid goal that finishes the whole request wins at the cap.
                if last_fork && cost.is_some() {
                    self.visited_nodes += 1;
                } else {
                    self.visit()?;
                }
                return Ok(cost);
            }
            self.visit()?;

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
                self.frontier.push(FrontierEntry {
                    cost_so_far,
                    index: next,
                });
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

            let Some(next) = self.frontier.pop() else {
                return Ok(None);
            };
            entry = next;
        }
    }

    /// Writes `root` and the spur that the latest search found from its end.
    fn write_route(&self, root: &[usize], nodes: &mut Vec<usize>) {
        nodes.clear();
        nodes.extend_from_slice(root);
        let mut index = self.goal;
        loop {
            let parent = match self.parents[index] {
                Parent::Root => break,
                Parent::Left => index - 1,
                Parent::Right => index + 1,
                Parent::Up => index - self.grid.width(),
                Parent::Down => index + self.grid.width(),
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
        assert!(!paths.is_empty());
        assert_eq!(Some(paths[0].cost()), dijkstra.cost());
        for window in paths.windows(2) {
            assert!(window[0].cost() <= window[1].cost());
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
