//! Static-grid [`Pathfinder`]: bidirectional unweighted BFS.
//!
//! Each search alternates independent start and goal frontiers until they meet, then
//! returns the usual invalid/found/no-path outcome. Cost is unit hop count and
//! [`Grid::traversal_cost`](crate::Grid::traversal_cost) is ignored. Prefer
//! [`super::bfs::Bfs`] for the simpler one-frontier unweighted baseline, or
//! [`super::astar::AStar`] when cell costs vary.

use std::collections::VecDeque;

use crate::{
    grid::Grid,
    path::Path,
    search::{BudgetWatch, Pathfinder, SearchRequest, SearchResult},
};

/// Online [`Pathfinder`]: bidirectional BFS meeting in the middle.
///
/// Cost model: unit hop count; ignores `traversal_cost`. Prefer over one-sided BFS on
/// large uniform open fields; same metric as BFS when both terminate correctly.
#[derive(Debug, Default, Clone, Copy)]
pub struct BidirectionalBfs;

const UNSEEN: usize = usize::MAX;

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

        let mut start_frontier = VecDeque::from([start_index]);
        let mut goal_frontier = VecDeque::from([goal_index]);
        let mut parents_from_start = vec![UNSEEN; grid.cell_count()];
        let mut parents_from_goal = vec![UNSEEN; grid.cell_count()];
        parents_from_start[start_index] = start_index;
        parents_from_goal[goal_index] = goal_index;
        let mut visited_nodes = 0;
        let mut expand_from_start = true;
        let watch = BudgetWatch::start(request.budget);

        while !start_frontier.is_empty() && !goal_frontier.is_empty() {
            let meeting = if expand_from_start {
                expand_frontier(
                    grid,
                    &mut start_frontier,
                    &mut parents_from_start,
                    &parents_from_goal,
                    &mut visited_nodes,
                )
            } else {
                expand_frontier(
                    grid,
                    &mut goal_frontier,
                    &mut parents_from_goal,
                    &parents_from_start,
                    &mut visited_nodes,
                )
            };

            if let Some(meeting_index) = meeting {
                return crate::search::found(
                    reconstruct_path(
                        grid,
                        &parents_from_start,
                        &parents_from_goal,
                        start_index,
                        goal_index,
                        meeting_index,
                    ),
                    visited_nodes,
                );
            }

            if let Err(reason) = watch.check(visited_nodes) {
                return Err(crate::search::budget_error(reason));
            }

            expand_from_start = !expand_from_start;
        }

        crate::search::not_found(visited_nodes)
    }
}

fn expand_frontier(
    grid: &Grid,
    frontier: &mut VecDeque<usize>,
    parents: &mut [usize],
    other_parents: &[usize],
    visited_nodes: &mut usize,
) -> Option<usize> {
    // The two discovered sets are disjoint until the first meeting layer.
    let layer_len = frontier.len();
    *visited_nodes += layer_len;
    let mut best_meeting = UNSEEN;

    for _ in 0..layer_len {
        let current_index = frontier
            .pop_front()
            .expect("frontier layer length must match queued entries");

        let current = grid.point_from_index(current_index);
        grid.for_each_neighbor4(current, |_, neighbor_index| {
            if parents[neighbor_index] != UNSEEN {
                return;
            }

            parents[neighbor_index] = current_index;
            frontier.push_back(neighbor_index);

            // An already expanded opposite node would have discovered `current`
            // earlier. All meetings therefore hit the same opposite layer and tie.
            if other_parents[neighbor_index] != UNSEEN {
                best_meeting = best_meeting.min(neighbor_index);
            }
        });
    }

    (best_meeting != UNSEEN).then_some(best_meeting)
}

fn reconstruct_path(
    grid: &Grid,
    parents_from_start: &[usize],
    parents_from_goal: &[usize],
    start_index: usize,
    goal_index: usize,
    meeting_index: usize,
) -> Path {
    let mut steps = vec![grid.point_from_index(meeting_index)];

    let mut current_index = meeting_index;
    while current_index != start_index {
        current_index = parents_from_start[current_index];
        steps.push(grid.point_from_index(current_index));
    }
    steps.reverse();

    current_index = meeting_index;
    while current_index != goal_index {
        current_index = parents_from_goal[current_index];
        steps.push(grid.point_from_index(current_index));
    }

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
    fn finishes_the_meeting_layer_and_breaks_ties_by_index() {
        let grid = Grid::new(3, 3).unwrap();
        let request = SearchRequest::new(Point::new(0, 0), Point::new(2, 2));
        let result = BidirectionalBfs.search(&grid, request).unwrap();

        // The goal side encounters (0, 2) first and (2, 0) last.
        assert_eq!(result.path().unwrap().steps()[2], Point::new(2, 0));
        assert_eq!(result.stats().visited_nodes, 6);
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
