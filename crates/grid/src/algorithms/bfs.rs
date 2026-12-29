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

/// Finds a path with the fewest cardinal steps, ignoring cell costs.
///
/// Visits count cells in queue order through the goal, even when its parent
/// is already known. Reaching the goal on the last allowed visit succeeds.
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
        if request.budget.max_duration.is_none() && grid.is_all_open() {
            return search_open(grid, request);
        }
        let start = bfs_index(grid, request.start);
        let goal = bfs_index(grid, request.goal);
        let mut frontier = initial_frontier(start);
        let mut next = Vec::new();
        let mut parents = Parent::for_bfs(grid, request.start.y);
        parents[start] = Parent::Root;
        let mut visited_nodes = 0;
        let mut path_len = 0;
        let watch = BudgetWatch::start(request.budget);

        while !frontier.is_empty() {
            path_len += 1;
            if parents[goal] != Parent::Unseen {
                // The goal's parent is final. Count earlier nodes in queue order
                // without generating a more distant layer we will never visit.
                for _ in frontier.iter().take_while(|&&index| index != goal) {
                    visited_nodes += 1;
                    if watch.has_limits() {
                        watch
                            .check(visited_nodes)
                            .map_err(crate::search::budget_error)?;
                    }
                }
                return crate::search::found(
                    reconstruct_path(grid, &parents, goal, path_len),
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
                    bfs_stride(grid),
                    &mut frontier,
                    &mut parents,
                    &mut next,
                    &watch,
                    visited_nodes,
                )?;
            } else {
                discover_layer(bfs_stride(grid), &mut frontier, &mut parents, &mut next);
            }
            visited_nodes = after_layer;
        }

        crate::search::not_found(visited_nodes)
    }
}

// Without walls, BFS visits clipped Manhattan rings. Count whole rings and the
// goal's place on the last one. Deadlines still need the ordinary per-cell checks.
fn search_open(grid: &Grid, request: SearchRequest) -> SearchResult {
    let SearchRequest {
        start,
        goal,
        budget,
    } = request;
    let (left, right) = (start.x, grid.width() - 1 - start.x);
    let (up, down) = (start.y, grid.height() - 1 - start.y);
    let dx = start.x.abs_diff(goal.x);
    let dy = start.y.abs_diff(goal.y);
    let distance = dx + dy;
    let radius = distance - 1;

    // In a quadrant excluding its axes, count full columns followed by a
    // staircase. Its run fits both dimensions, so even run² fits the grid.
    let quadrant = |width: usize, height: usize| {
        let columns = width.min(radius);
        let full = columns.min(radius.saturating_sub(height));
        let run = columns - full;
        full * height + run * (radius - columns) + run * run.saturating_sub(1) / 2
    };
    let inside = 1
        + left.min(radius)
        + right.min(radius)
        + up.min(radius)
        + down.min(radius)
        + quadrant(left, up)
        + quadrant(left, down)
        + quadrant(right, up)
        + quadrant(right, down);

    // The first shortest path to each cell goes horizontally, then vertically.
    // Left columns precede right columns, farthest first on each side, with the
    // vertical axis last. Count columns farther than `skip`, up before down.
    let earlier = |width: usize, skip: usize| {
        let end = width.min(radius);
        let slant = |height| end.saturating_sub(skip.max(radius.saturating_sub(height)));
        usize::from(width >= distance && skip < distance) + slant(up) + slant(down)
    };
    let columns = if goal.x < start.x {
        earlier(left, dx)
    } else {
        earlier(left, 0) + earlier(right, dx)
    };
    let visits = inside + columns + usize::from(goal.y > start.y && dy <= up) + 1;
    if let Some(limit) = budget.max_expansions
        && limit < visits
    {
        BudgetWatch::start(budget)
            .check(limit)
            .map_err(crate::search::budget_error)?;
    }

    let row = (0..dx).map(|i| {
        Point::new(
            if start.x < goal.x {
                start.x + i
            } else {
                start.x - i
            },
            start.y,
        )
    });
    let column = (0..=dy).map(|i| {
        Point::new(
            goal.x,
            if start.y < goal.y {
                start.y + i
            } else {
                start.y - i
            },
        )
    });
    let path = Path::from_steps(row.chain(column).collect()).expect("path includes the goal");
    crate::search::found(path, visits)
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

fn line_point(grid: &Grid, index: usize) -> Point {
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

// A blocked gap between rows stops horizontal steps from wrapping. This
// lets the frontier carry only indices, still ordered by row for meeting ties.
pub(super) fn bfs_stride(grid: &Grid) -> usize {
    let stride = grid.width() + 1;
    // A diagonal wave probes bytes a stride ± 1 apart. Keep wide rows an
    // odd multiple of 32 bytes so those probes don't line up at 4 KiB intervals.
    if stride >= 2048 {
        stride.next_multiple_of(32) | 32
    } else {
        stride
    }
}

pub(super) fn bfs_index(grid: &Grid, point: Point) -> usize {
    point.y * bfs_stride(grid) + point.x
}

impl Parent {
    pub(super) fn for_bfs(grid: &Grid, start_y: usize) -> Vec<Self> {
        let mut parents = vec![Self::Unseen; bfs_stride(grid) * grid.height()];
        Self::prepare_row(grid, &mut parents, start_y);
        parents
    }

    // A BFS layer can reach at most two new rows. Fold their walls into the
    // parent table before discovery, leaving distant rows alone on short searches.
    #[inline]
    pub(super) fn prepare_layer(grid: &Grid, parents: &mut [Self], start_y: usize, depth: usize) {
        if depth <= start_y {
            Self::prepare_row(grid, parents, start_y - depth);
        }
        if start_y + depth < grid.height() {
            Self::prepare_row(grid, parents, start_y + depth);
        }
    }

    fn prepare_row(grid: &Grid, parents: &mut [Self], y: usize) {
        let stride = bfs_stride(grid);
        let row = &mut parents[y * stride..(y + 1) * stride];
        // Only the two ends of the gap are reachable from real cells.
        row[grid.width()] = Self::Blocked;
        row[stride - 1] = Self::Blocked;
        for (parent, cell) in row.iter_mut().zip(grid.row(y)) {
            *parent = match cell {
                Cell::Open => Self::Unseen,
                Cell::Blocked => Self::Blocked,
            };
        }
    }
}

// Once the search must spend an expansion, a binding cap needs neither
// frontiers nor grid-sized parents.
pub(super) fn check_first_expansion(budget: SearchBudget) -> Result<(), GridSearchError> {
    if budget.max_expansions.is_some_and(|limit| limit <= 1) {
        BudgetWatch::start(budget)
            .check(1)
            .map_err(crate::search::budget_error)?;
    }
    Ok(())
}

#[inline]
pub(super) fn initial_frontier(origin: usize) -> Vec<usize> {
    // The first expansion reuses this buffer for up to four neighbors.
    let mut frontier = Vec::with_capacity(4);
    frontier.push(origin);
    frontier
}

pub(super) fn discover_layer(
    stride: usize,
    frontier: &mut Vec<usize>,
    parents: &mut [Parent],
    next: &mut Vec<usize>,
) {
    // In a corridor the only current cell can give its slot to its successor.
    if let &[current] = frontier.as_slice() {
        frontier.clear();
        discover_neighbors(stride, current, parents, frontier);
        return;
    }
    next.clear();
    for &current in frontier.iter() {
        discover_neighbors(stride, current, parents, next);
    }
    std::mem::swap(frontier, next);
}

// Isolate the checked loop so the compiler can inline all four neighbor probes
// even when the surrounding search has several fast paths.
#[inline(never)]
fn discover_checked_layer(
    stride: usize,
    frontier: &mut Vec<usize>,
    parents: &mut [Parent],
    next: &mut Vec<usize>,
    watch: &BudgetWatch,
    visited: usize,
) -> Result<(), GridSearchError> {
    next.clear();
    for (offset, &current) in frontier.iter().enumerate() {
        watch
            .check(visited + offset + 1)
            .map_err(crate::search::budget_error)?;
        discover_neighbors(stride, current, parents, next);
    }
    std::mem::swap(frontier, next);
    Ok(())
}

// Keep the four parent probes in the layer loop, not behind a call per cell.
#[inline(always)]
fn discover_neighbors(
    stride: usize,
    current: usize,
    parents: &mut [Parent],
    next: &mut Vec<usize>,
) {
    let mut visit = |index: usize, backstep| {
        if let Some(parent @ Parent::Unseen) = parents.get_mut(index) {
            *parent = backstep;
            next.push(index);
        }
    };
    visit(current.wrapping_sub(1), Parent::Right);
    visit(current + 1, Parent::Left);
    visit(current.wrapping_sub(stride), Parent::Down);
    visit(current + stride, Parent::Up);
}

pub(super) fn reconstruct_path(
    grid: &Grid,
    parents: &[Parent],
    goal_index: usize,
    path_len: usize,
) -> Path {
    let stride = bfs_stride(grid);
    let mut steps = Vec::with_capacity(path_len);
    steps.push(Point::new(goal_index % stride, goal_index / stride));
    append_ancestors(stride, parents, goal_index, &mut steps);
    steps.reverse();
    Path::from_steps(steps).expect("path contains at least one point")
}

/// Extends a reverse path from its last cell to the root, excluding that last cell.
/// Use the parent table's stride: BFS and Dijkstra pad rows, while A* uses grid indices.
pub(super) fn append_ancestors(
    stride: usize,
    parents: &[Parent],
    mut current_index: usize,
    steps: &mut Vec<Point>,
) {
    let mut point = *steps
        .last()
        .expect("path starts at the goal or meeting point");
    loop {
        // Within a straight run both the parent index and point advance by
        // fixed offsets. Only a turn needs to decode a new direction.
        let direction = parents[current_index];
        let (offset, dx, dy) = match direction {
            Parent::Unseen | Parent::Blocked => unreachable!("only discovered cells have a path"),
            Parent::Root => break,
            Parent::Left => (-1, -1, 0),
            Parent::Right => (1, 1, 0),
            Parent::Up => (-(stride as isize), 0, -1),
            Parent::Down => (stride as isize, 0, 1),
        };
        while parents[current_index] == direction {
            current_index = current_index.wrapping_add_signed(offset);
            point.x = point.x.wrapping_add_signed(dx);
            point.y = point.y.wrapping_add_signed(dy);
            steps.push(point);
        }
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
    fn ranks_the_goal_after_earlier_peers_on_a_clipped_ring() {
        let mut grid = Grid::new(6, 4).unwrap();
        grid.set_traversal_cost((2, 2).into(), usize::MAX).unwrap();
        let request = SearchRequest::new((1, 2).into(), (3, 3).into());
        let search = |limit| {
            Bfs.search(
                &grid,
                request.with_budget(SearchBudget::max_expansions(limit)),
            )
        };

        // Eleven cells lie closer. At three hops (0,0), (4,2) and (3,1)
        // precede (3,3). The price on the horizontal leg doesn't break ties.
        assert_eq!(
            search(14).unwrap_err(),
            GridSearchError::BudgetExhausted(BudgetExhausted::Expansions {
                limit: 14,
                expansions: 14
            })
        );
        let answer = search(15).unwrap();
        assert_eq!(answer.stats().visited_nodes, 15);
        assert_eq!(
            answer.path().unwrap().steps(),
            [(1, 2), (2, 2), (3, 2), (3, 3)].map(Point::from)
        );
    }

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
    fn row_ends_are_not_neighbors_across_a_vertical_wall() {
        for width in [5, 2048] {
            let mut grid = Grid::new(width, 2).unwrap();
            for y in 0..2 {
                grid.set_cell(Point::new(2, y), Cell::Blocked).unwrap();
            }
            let left = Point::new(0, 1);
            let right = Point::new(width - 1, 0);
            for (start, goal, visits) in [(left, right, 4), (right, left, 2 * (width - 3))] {
                let result = Bfs.search(&grid, SearchRequest::new(start, goal)).unwrap();
                assert!(!result.is_found());
                assert_eq!(result.stats().visited_nodes, visits);
            }
        }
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
