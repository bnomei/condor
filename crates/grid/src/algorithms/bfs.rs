//! Static-grid [`Pathfinder`]: unweighted 4-connected BFS.
//!
//! Each search is independent and returns the standard invalid/found/no-path outcome.
//! Cost is one hop per cardinal edge; [`Grid::traversal_cost`](crate::Grid::traversal_cost)
//! is ignored, so BFS is optimal only when hop count is the intended metric. Prefer
//! [`super::astar::AStar`] or [`super::dijkstra::Dijkstra`] when cell costs vary.

use super::jps_cardinal::manhattan_distance;
use crate::{
    grid::{Cell, Grid},
    path::Path,
    point::Point,
    search::{BudgetWatch, GridSearchError, Pathfinder, SearchBudget, SearchRequest, SearchResult},
};

/// Online [`Pathfinder`]: unweighted 4-connected BFS.
///
/// Cost model: unit hop count; ignores `traversal_cost`. Optimal when hop cost is the
/// metric. Prefer for unweighted connectivity; use A*/Dijkstra when cell costs vary.
#[derive(Debug, Default, Clone, Copy)]
pub struct Bfs;

impl Pathfinder for Bfs {
    fn name(&self) -> &'static str {
        "bfs"
    }

    fn search(&self, grid: &Grid, request: SearchRequest) -> SearchResult {
        crate::search::validate_request(grid, request)?;
        let Some(start_index) = grid.index_of(request.start) else {
            return crate::search::not_found(0);
        };
        let Some(goal_index) = grid.index_of(request.goal) else {
            return crate::search::not_found(0);
        };

        if !grid.is_walkable(request.start) || !grid.is_walkable(request.goal) {
            return crate::search::not_found(0);
        }

        if !grid.is_reachable(request.start, request.goal) {
            return crate::search::not_found(0);
        }

        if request.start == request.goal {
            return crate::search::found(
                Path::from_steps(vec![request.start]).expect("path contains at least one point"),
                1,
            );
        }

        if grid.width() == 1 || grid.height() == 1 {
            let watch = BudgetWatch::start(request.budget);
            if request.budget.max_duration.is_none() {
                // Without a deadline we can count the two rays separately.
                // The start always consumes the first visit, even with a zero cap.
                let limit = request.budget.max_expansions.unwrap_or(usize::MAX).max(1);
                let (mut lower, mut upper) = line_rays(grid, start_index);
                let distance = start_index.abs_diff(goal_index);
                let going_lower = goal_index < start_index;
                let steps = distance.min(limit - 1);
                let toward = if going_lower {
                    lower.by_ref().take(steps).count()
                } else {
                    upper.by_ref().take(steps).count()
                };
                let found = toward == distance;
                // The lower cell wins ties. Count only non-goal visits against
                // the cap, since the goal succeeds on the last allowed visit.
                let before_goal = 1 + toward - usize::from(found);
                let mut remaining = limit - before_goal;
                if found {
                    remaining = remaining.min(distance - usize::from(going_lower));
                }
                let other = if going_lower {
                    upper.take(remaining).count()
                } else {
                    lower.take(remaining).count()
                };
                let visited = before_goal + other;
                if visited == limit {
                    watch.check(visited).map_err(crate::search::budget_error)?;
                }
                return if found {
                    crate::search::found(line_path(grid, start_index, goal_index), visited + 1)
                } else {
                    crate::search::not_found(visited)
                };
            }
            let mut visited = 0;
            let origin = [Some(start_index), None];
            for layer in std::iter::once(origin).chain(line_layers(grid, start_index)) {
                for index in layer.into_iter().flatten() {
                    visited += 1;
                    if index == goal_index {
                        return crate::search::found(
                            line_path(grid, start_index, goal_index),
                            visited,
                        );
                    }
                    watch.check(visited).map_err(crate::search::budget_error)?;
                }
            }
            return crate::search::not_found(visited);
        }

        if manhattan_distance(request.start, request.goal) == 1 {
            // Count the start and the open neighbors through the goal in queue order.
            let watch = BudgetWatch::start(request.budget);
            let mut visited = 1;
            let mut found = false;
            grid.for_each_neighbor4(request.start, |neighbor, _| {
                if !found {
                    visited += 1;
                    found = neighbor == request.goal;
                }
            });
            if watch.has_limits() {
                for count in 1..visited {
                    watch.check(count).map_err(crate::search::budget_error)?;
                }
            }
            return crate::search::found(
                Path::from_steps(vec![request.start, request.goal]).expect("adjacent endpoints"),
                visited,
            );
        }

        check_first_expansion(request.budget)?;
        let mut frontier = initial_frontier(request.start);
        let mut next = Vec::new();
        let mut parents = Parent::for_bfs(grid, request.start.y);
        parents[start_index] = Parent::Root;
        let mut visited_nodes = 0;
        let mut path_len = 0;
        let watch = BudgetWatch::start(request.budget);

        while !frontier.is_empty() {
            path_len += 1;
            if parents[goal_index] != Parent::Unseen {
                // The goal's parent is final. Count earlier nodes in queue order
                // without generating a more distant layer we will never visit.
                for _ in frontier.iter().take_while(|&&p| p != request.goal) {
                    visited_nodes += 1;
                    if watch.has_limits() {
                        watch
                            .check(visited_nodes)
                            .map_err(crate::search::budget_error)?;
                    }
                }
                return crate::search::found(
                    reconstruct_path(grid, &parents, goal_index, path_len),
                    visited_nodes + 1,
                );
            }

            Parent::prepare_layer(grid, &mut parents, request.start.y, path_len);
            // Only a deadline or a cap reachable in this layer needs per-node checks.
            let after_layer = visited_nodes + frontier.len();
            if request.budget.max_duration.is_some()
                || request
                    .budget
                    .max_expansions
                    .is_some_and(|limit| after_layer >= limit)
            {
                discover_checked_layer(
                    grid,
                    &mut frontier,
                    &mut parents,
                    &mut next,
                    &watch,
                    visited_nodes,
                )?;
            } else {
                discover_layer(grid, &mut frontier, &mut parents, &mut next);
            }
            visited_nodes = after_layer;
        }

        crate::search::not_found(visited_nodes)
    }
}

fn line_rays(
    grid: &Grid,
    origin: usize,
) -> (impl Iterator<Item = usize>, impl Iterator<Item = usize>) {
    let open = move |&i: &usize| grid.is_walkable(line_point(grid, i));
    (
        (0..origin).rev().take_while(open),
        (origin + 1..grid.cell_count()).take_while(open),
    )
}

// On a single row or column each layer after the origin has at most two
// cells, always in decreasing-side then increasing-side order. A wall ends
// that side permanently, so neither a queue nor parent storage is needed.
pub(super) fn line_layers(grid: &Grid, origin: usize) -> impl Iterator<Item = [Option<usize>; 2]> {
    let (mut lower, mut upper) = line_rays(grid, origin);
    std::iter::from_fn(move || {
        let layer = [lower.next(), upper.next()];
        (layer != [None, None]).then_some(layer)
    })
}

pub(super) fn line_point(grid: &Grid, index: usize) -> Point {
    if grid.width() == 1 {
        Point::new(0, index)
    } else {
        Point::new(index, 0)
    }
}

pub(super) fn line_path(grid: &Grid, start: usize, goal: usize) -> Path {
    let steps = (0..=start.abs_diff(goal))
        .map(|d| line_point(grid, if start < goal { start + d } else { start - d }))
        .collect();
    Path::from_steps(steps).expect("path contains at least one point")
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Parent {
    Unseen,
    Blocked,
    Root,
    Left,
    Right,
    Up,
    Down,
}

impl Parent {
    pub(super) fn for_bfs(grid: &Grid, start_y: usize) -> Vec<Self> {
        let mut parents = vec![Self::Unseen; grid.cell_count()];
        Self::prepare_row(grid, &mut parents, start_y);
        parents
    }

    // A BFS layer can reach at most two new rows. Fold their walls into the
    // parent table before discovery, leaving distant rows alone on short searches.
    pub(super) fn prepare_layer(grid: &Grid, parents: &mut [Self], start_y: usize, depth: usize) {
        if depth <= start_y {
            Self::prepare_row(grid, parents, start_y - depth);
        }
        if start_y + depth < grid.height() {
            Self::prepare_row(grid, parents, start_y + depth);
        }
    }

    fn prepare_row(grid: &Grid, parents: &mut [Self], y: usize) {
        let row = &mut parents[y * grid.width()..(y + 1) * grid.width()];
        for (parent, cell) in row.iter_mut().zip(grid.row(y)) {
            *parent = match cell {
                Cell::Open => Self::Unseen,
                Cell::Blocked => Self::Blocked,
            };
        }
    }

    fn index(self, child: usize, width: usize) -> Option<usize> {
        match self {
            Self::Unseen | Self::Blocked => unreachable!("only discovered cells have a path"),
            Self::Root => None,
            Self::Left => Some(child - 1),
            Self::Right => Some(child + 1),
            Self::Up => Some(child - width),
            Self::Down => Some(child + width),
        }
    }
}

// Once a first-layer solution is ruled out, both searches must spend one
// expansion. A binding cap needs neither frontiers nor grid-sized parents.
pub(super) fn check_first_expansion(budget: SearchBudget) -> Result<(), GridSearchError> {
    if budget.max_expansions.is_some_and(|limit| limit <= 1) {
        BudgetWatch::start(budget)
            .check(1)
            .map_err(crate::search::budget_error)?;
    }
    Ok(())
}

#[inline]
pub(super) fn initial_frontier(origin: Point) -> Vec<Point> {
    // The first expansion reuses this buffer for up to four neighbors.
    let mut frontier = Vec::with_capacity(4);
    frontier.push(origin);
    frontier
}

pub(super) fn discover_layer(
    grid: &Grid,
    frontier: &mut Vec<Point>,
    parents: &mut [Parent],
    next: &mut Vec<Point>,
) {
    // In a corridor the only current cell can give its slot to its successor.
    if let &[current] = frontier.as_slice() {
        frontier.clear();
        discover_neighbors(grid, current, parents, frontier);
        return;
    }
    next.clear();
    for &current in frontier.iter() {
        discover_neighbors(grid, current, parents, next);
    }
    std::mem::swap(frontier, next);
}

// Isolate the checked loop so the compiler can inline all four neighbor probes
// even when the surrounding search has several fast paths.
#[inline(never)]
fn discover_checked_layer(
    grid: &Grid,
    frontier: &mut Vec<Point>,
    parents: &mut [Parent],
    next: &mut Vec<Point>,
    watch: &BudgetWatch,
    visited: usize,
) -> Result<(), GridSearchError> {
    next.clear();
    for (offset, &current) in frontier.iter().enumerate() {
        watch
            .check(visited + offset + 1)
            .map_err(crate::search::budget_error)?;
        discover_neighbors(grid, current, parents, next);
    }
    std::mem::swap(frontier, next);
    Ok(())
}

// Keep the four parent probes in the layer loop, not behind a call per cell.
#[inline(always)]
fn discover_neighbors(grid: &Grid, current: Point, parents: &mut [Parent], next: &mut Vec<Point>) {
    let cells = parents.len();
    let mut visit = |neighbor, index: usize, backstep| {
        if parents[index] == Parent::Unseen {
            parents[index] = backstep;
            next.push(neighbor);
        }
    };
    let Point { x, y } = current;
    let width = grid.width();
    let index = y * width + x;
    if x > 0 {
        visit(Point::new(x - 1, y), index - 1, Parent::Right);
    }
    if x + 1 < width {
        visit(Point::new(x + 1, y), index + 1, Parent::Left);
    }
    // A vertical step crosses the grid edge exactly when it leaves the slice.
    let above = index.wrapping_sub(width);
    if above < cells {
        visit(Point::new(x, y - 1), above, Parent::Down);
    }
    let below = index + width;
    if below < cells {
        visit(Point::new(x, y + 1), below, Parent::Up);
    }
}

pub(super) fn reconstruct_path(
    grid: &Grid,
    parents: &[Parent],
    goal_index: usize,
    path_len: usize,
) -> Path {
    let mut steps = Vec::with_capacity(path_len);
    steps.push(grid.point_from_index(goal_index));
    append_ancestors(grid, parents, goal_index, &mut steps);
    steps.reverse();
    Path::from_steps(steps).expect("path contains at least one point")
}

pub(super) fn append_ancestors(
    grid: &Grid,
    parents: &[Parent],
    mut current_index: usize,
    steps: &mut Vec<Point>,
) {
    while let Some(parent) = parents[current_index].index(current_index, grid.width()) {
        current_index = parent;
        steps.push(grid.point_from_index(current_index));
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        algorithms::bfs::Bfs,
        grid::{Cell, Grid},
        point::Point,
        search::{BudgetExhausted, GridSearchError, Pathfinder, SearchBudget, SearchRequest},
    };

    #[test]
    fn expansion_budget_stops_before_goal() {
        let grid = Grid::new(5, 1).expect("grid dimensions are valid");
        let request = SearchRequest::new(Point::new(0, 0), Point::new(4, 0))
            .with_budget(SearchBudget::max_expansions(2));
        let error = Bfs
            .search(&grid, request)
            .expect_err("budget should exhaust on a long corridor");
        assert_eq!(
            error,
            GridSearchError::BudgetExhausted(BudgetExhausted::Expansions {
                limit: 2,
                expansions: 2
            })
        );
    }

    #[test]
    fn visits_the_lower_index_first_on_a_line() {
        let grid = Grid::new(5, 1).unwrap();
        let search = |x| {
            let request = SearchRequest::new(Point::new(2, 0), Point::new(x, 0))
                .with_budget(SearchBudget::max_expansions(4));
            Bfs.search(&grid, request)
        };

        // Queue order is 2, 1, 3, 0, 4.
        assert_eq!(search(0).unwrap().stats().visited_nodes, 4);
        assert_eq!(
            search(4).unwrap_err(),
            GridSearchError::BudgetExhausted(BudgetExhausted::Expansions {
                limit: 4,
                expansions: 4,
            })
        );
    }

    #[test]
    fn counts_the_entire_opposite_ray_when_a_wall_hides_the_goal() {
        let grid = Grid::try_from_rows(["..#......"]).unwrap();
        let request = SearchRequest::new(Point::new(3, 0), Point::new(1, 0));
        let result = Bfs.search(&grid, request).unwrap();
        assert!(!result.is_found());
        assert_eq!(result.stats().visited_nodes, 6);

        let limited = request.with_budget(SearchBudget::max_expansions(6));
        assert_eq!(
            Bfs.search(&grid, limited).unwrap_err(),
            GridSearchError::BudgetExhausted(BudgetExhausted::Expansions {
                limit: 6,
                expansions: 6,
            })
        );
    }

    #[test]
    fn counts_earlier_peers_but_accepts_the_goal_at_the_limit() {
        let grid = Grid::new(3, 3).unwrap();
        let request = SearchRequest::new(Point::new(1, 1), Point::new(1, 0));
        let search = |limit| {
            Bfs.search(
                &grid,
                request.with_budget(SearchBudget::max_expansions(limit)),
            )
        };

        // Start, left, right, then up. The last peer (down) is never visited.
        assert_eq!(
            search(3).unwrap_err(),
            GridSearchError::BudgetExhausted(BudgetExhausted::Expansions {
                limit: 3,
                expansions: 3,
            })
        );
        let result = search(4).unwrap();
        assert_eq!(result.stats().visited_nodes, 4);
        assert_eq!(result.cost(), Some(1));
    }

    #[test]
    fn stops_at_the_expansion_limit_even_on_the_last_peer_before_the_goal_layer() {
        let grid = Grid::new(3, 3).unwrap();
        let request = SearchRequest::new(Point::new(1, 1), Point::new(0, 0));
        // The four neighbors consume visits 2 through 5. The goal is next.
        for limit in [3, 5] {
            let limited = request.with_budget(SearchBudget::max_expansions(limit));
            assert_eq!(
                Bfs.search(&grid, limited).unwrap_err(),
                GridSearchError::BudgetExhausted(BudgetExhausted::Expansions {
                    limit,
                    expansions: limit,
                })
            );
        }
    }

    #[test]
    fn unlimited_budget_finds_path() {
        let grid = Grid::new(5, 1).expect("grid dimensions are valid");
        let request = SearchRequest::new(Point::new(0, 0), Point::new(4, 0));
        let result = Bfs.search(&grid, request).expect("request is valid");
        assert!(result.is_found());
    }

    #[test]
    fn finds_a_shortest_path_through_the_only_gap() {
        let mut grid = Grid::new(5, 5).expect("grid dimensions are valid");
        for y in 0..5 {
            if y != 2 {
                grid.set_cell(Point::new(2, y), Cell::Blocked)
                    .expect("valid grid edit");
            }
        }

        let bfs = Bfs;
        let result = bfs.search(
            &grid,
            SearchRequest::new(Point::new(0, 0), Point::new(4, 4)),
        );

        assert!(result.as_ref().expect("valid search request").is_found());
        assert_eq!(
            result.as_ref().expect("valid search request").cost(),
            Some(8)
        );

        let path = result
            .as_ref()
            .expect("valid search request")
            .path()
            .expect("path should exist");
        assert_eq!(path.start(), Point::new(0, 0));
        assert_eq!(path.goal(), Point::new(4, 4));
        assert!(path.steps().contains(&Point::new(2, 2)));
    }

    #[test]
    fn reports_when_no_path_exists() {
        let mut grid = Grid::new(3, 3).expect("grid dimensions are valid");
        for x in 0..3 {
            grid.set_cell(Point::new(x, 1), Cell::Blocked)
                .expect("valid grid edit");
        }

        let bfs = Bfs;
        let result = bfs.search(
            &grid,
            SearchRequest::new(Point::new(0, 0), Point::new(2, 2)),
        );

        assert!(!result.as_ref().expect("valid search request").is_found());
        assert_eq!(result.as_ref().expect("valid search request").cost(), None);
        assert!(
            result
                .as_ref()
                .expect("valid search request")
                .stats()
                .visited_nodes
                > 0
        );
    }
}
