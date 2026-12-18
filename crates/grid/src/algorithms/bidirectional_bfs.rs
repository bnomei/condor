//! Static-grid [`Pathfinder`]: bidirectional unweighted BFS.
//!
//! Each search alternates independent start and goal frontiers until they meet, then
//! returns the usual invalid/found/no-path outcome. Cost is unit hop count and
//! [`Grid::traversal_cost`](crate::Grid::traversal_cost) is ignored. Prefer
//! [`super::bfs::Bfs`] for the simpler one-frontier unweighted baseline, or
//! [`super::astar::AStar`] when cell costs vary.

use super::bfs::{
    Parent, append_ancestors, bfs_index, bfs_stride, check_first_expansion, discover_layer,
    initial_frontier, line_layers, line_path,
};
use super::jps_cardinal::manhattan_distance;
use crate::{
    grid::Grid,
    path::Path,
    point::Point,
    search::{BudgetWatch, Pathfinder, SearchRequest, SearchResult},
};

/// Finds a minimum-hop path by alternating whole layers from the two endpoints.
///
/// The first meeting layer wins, with ties broken by the lowest row-major cell
/// index. The search counts that entire expansion layer and tests for a meeting
/// before checking the budget. Like [`super::bfs::Bfs`], it ignores cell costs.
#[derive(Debug, Default, Clone, Copy)]
pub struct BidirectionalBfs;

impl Pathfinder for BidirectionalBfs {
    fn name(&self) -> &'static str {
        "bidirectional-bfs"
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
            let mut layers = [
                line_layers(grid, start_index),
                line_layers(grid, goal_index),
            ];
            let mut widths = [1, 1];
            let mut inward = usize::from(start_index < goal_index);
            let mut other_reaches = true;
            let mut visited = 0;
            let mut side = 0;
            let mut distance = 0;
            loop {
                visited += widths[side];
                let next = layers[side].next().unwrap_or_default();
                // A line has no detours. Only the two inward rays can meet,
                // and only when their depths add up to the endpoint distance.
                distance += 1;
                let reaches = next[inward].is_some();
                if distance == start_index.abs_diff(goal_index) && reaches && other_reaches {
                    return crate::search::found(line_path(grid, start_index, goal_index), visited);
                }
                if watch.has_limits() {
                    watch.check(visited).map_err(crate::search::budget_error)?;
                }
                widths[side] = next.iter().flatten().count();
                if widths[side] == 0 {
                    return crate::search::not_found(visited);
                }
                other_reaches = reaches;
                inward = 1 - inward;
                side = 1 - side;
            }
        }

        let mut next_meeting_depth = manhattan_distance(request.start, request.goal);
        if next_meeting_depth == 1 {
            // The first expansion meets the goal before the first budget check.
            return crate::search::found(
                Path::from_steps(vec![request.start, request.goal]).expect("adjacent endpoints"),
                1,
            );
        }

        check_first_expansion(request.budget)?;
        let start = bfs_index(grid, request.start);
        let goal = bfs_index(grid, request.goal);
        let mut start_frontier = initial_frontier(start);
        let mut goal_frontier = initial_frontier(goal);
        let mut next = Vec::new();
        let mut parents_from_start = Parent::for_bfs(grid, request.start.y);
        let mut parents_from_goal = Parent::for_bfs(grid, request.goal.y);
        parents_from_start[start] = Parent::Root;
        parents_from_goal[goal] = Parent::Root;
        let mut visited_nodes = 0;
        let mut distance = 0usize;
        let watch = BudgetWatch::start(request.budget);

        while !start_frontier.is_empty() && !goal_frontier.is_empty() {
            let (frontier, parents, other_parents, origin) = if distance.is_multiple_of(2) {
                (
                    &mut start_frontier,
                    &mut parents_from_start,
                    &parents_from_goal,
                    request.start,
                )
            } else {
                (
                    &mut goal_frontier,
                    &mut parents_from_goal,
                    &parents_from_start,
                    request.goal,
                )
            };
            visited_nodes += frontier.len();
            Parent::prepare_layer(grid, parents, origin.y, distance / 2 + 1);
            discover_layer(bfs_stride(grid), frontier, parents, &mut next);

            // Each cardinal detour adds pairs of hops to the Manhattan bound.
            distance += 1;
            if distance == next_meeting_depth {
                if let Some(meeting_index) = meeting_point(frontier, other_parents) {
                    return crate::search::found(
                        reconstruct_path(
                            grid,
                            &parents_from_start,
                            &parents_from_goal,
                            meeting_index,
                            distance + 1,
                        ),
                        visited_nodes,
                    );
                }
                next_meeting_depth += 2;
            }

            if watch.has_limits()
                && let Err(reason) = watch.check(visited_nodes)
            {
                return Err(crate::search::budget_error(reason));
            }
        }

        crate::search::not_found(visited_nodes)
    }
}

fn meeting_point(frontier: &[usize], other_parents: &[Parent]) -> Option<usize> {
    // An already expanded opposite node would have discovered our previous
    // layer earlier. All meetings hit the same opposite layer and tie.
    frontier
        .iter()
        .copied()
        .filter(|&i| other_parents[i] != Parent::Unseen)
        .min()
}

fn reconstruct_path(
    grid: &Grid,
    parents_from_start: &[Parent],
    parents_from_goal: &[Parent],
    meeting_index: usize,
    path_len: usize,
) -> Path {
    let stride = bfs_stride(grid);
    let mut steps = Vec::with_capacity(path_len);
    steps.push(Point::new(meeting_index % stride, meeting_index / stride));
    append_ancestors(stride, parents_from_start, meeting_index, &mut steps);
    steps.reverse();
    append_ancestors(stride, parents_from_goal, meeting_index, &mut steps);

    Path::from_steps(steps).expect("path contains at least one point")
}

#[cfg(test)]
mod tests {
    use crate::{
        algorithms::bidirectional_bfs::BidirectionalBfs,
        grid::{Cell, Grid},
        point::Point,
        search::{Pathfinder, SearchRequest},
    };

    #[test]
    fn counts_both_ends_of_a_column_layer_before_checking_the_budget() {
        let mut grid = Grid::new(1, 6).unwrap();
        let request = SearchRequest::new(Point::new(0, 4), Point::new(0, 1));
        let limited = request.with_budget(crate::SearchBudget::max_expansions(3));
        let result = BidirectionalBfs.search(&grid, limited).unwrap();

        // Expand 4, then 1, then both 3 and 5. The frontiers meet at 2.
        assert_eq!(result.stats().visited_nodes, 4);
        assert_eq!(
            result.path().unwrap().steps(),
            &[4, 3, 2, 1].map(|y| Point::new(0, y))
        );

        grid.set_cell(Point::new(0, 3), Cell::Blocked).unwrap();
        let result = BidirectionalBfs.search(&grid, request).unwrap();
        assert!(!result.is_found());
        assert_eq!(result.stats().visited_nodes, 3);
    }

    #[test]
    fn outward_ray_cannot_meet_an_inward_ray_at_the_target_depth() {
        let mut grid = Grid::new(9, 1).unwrap();
        grid.set_cell(Point::new(4, 0), Cell::Blocked).unwrap();
        let request = SearchRequest::new(Point::new(3, 0), Point::new(7, 0));

        // At depth four the goal side reaches 5, but the start side only reached 1.
        let result = BidirectionalBfs.search(&grid, request).unwrap();
        assert!(!result.is_found());
        assert_eq!(result.stats().visited_nodes, 7);
    }

    #[test]
    fn adjacent_goal_meets_before_the_first_budget_check() {
        let grid = Grid::new(3, 3).unwrap();
        let start = Point::new(1, 1);
        let goal = Point::new(1, 2);
        let request =
            SearchRequest::new(start, goal).with_budget(crate::SearchBudget::max_expansions(0));
        let result = BidirectionalBfs.search(&grid, request).unwrap();

        assert_eq!(result.stats().visited_nodes, 1);
        assert_eq!(result.path().unwrap().steps(), &[start, goal]);
    }

    #[test]
    fn finishes_the_meeting_layer_and_breaks_ties_by_index() {
        let grid = Grid::new(3, 3).unwrap();
        let request = SearchRequest::new(Point::new(0, 0), Point::new(2, 2));
        let result = BidirectionalBfs.search(&grid, request).unwrap();

        // The goal side encounters (0, 2) first and (2, 0) last.
        assert_eq!(result.path().unwrap().steps()[2], Point::new(2, 0));
        assert_eq!(result.stats().visited_nodes, 6);
    }

    #[test]
    fn checks_budgets_between_possible_meetings_on_a_detour() {
        use crate::{BudgetExhausted, GridSearchError, SearchBudget};

        let grid = Grid::try_from_rows([".##.", ".##.", "...."]).unwrap();
        let request = SearchRequest::new(Point::new(0, 0), Point::new(3, 0));
        let search = |limit| {
            BidirectionalBfs.search(
                &grid,
                request.with_budget(SearchBudget::max_expansions(limit)),
            )
        };

        // Only depths 3, 5 and 7 can meet, but depth 6 still consumes budget.
        assert_eq!(
            search(6).unwrap_err(),
            GridSearchError::BudgetExhausted(BudgetExhausted::Expansions {
                limit: 6,
                expansions: 6,
            })
        );
        assert_eq!(search(7).unwrap().cost(), Some(7));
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

        let bidirectional_bfs = BidirectionalBfs;
        let result = bidirectional_bfs.search(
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

        let bidirectional_bfs = BidirectionalBfs;
        let result = bidirectional_bfs.search(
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
