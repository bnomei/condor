//! Prepared-grid sparse subgoal graph over free-space corners.
//!
//! [`SubgoalGraphBuilder`] selects subgoals on a uniform-cost grid; each
//! [`PreparedSubgoalGraph`] query settles the abstract nodes by BFS distance and
//! returns the standard invalid/found/no-path outcome. Empty, oversized, or failed
//! abstractions fall back to online [`AStar`]. Prefer [`AStar`] for the ordinary
//! one-shot route, or [`super::jps_plus::JpsPlusBuilder`] for a durable jump-table lane.

use std::collections::VecDeque;

use super::{UNSEEN, reconstruct_path};
use crate::{
    AStar, Grid, Pathfinder, Point,
    preprocessed_grid::{
        PreparedGridSearch, PreprocessedGridBuildError, PreprocessedGridBuilder,
        PreprocessedGridMetadata, metadata_for_grid,
    },
    search::{SearchRequest, SearchResult},
};

/// [`PreprocessedGridBuilder`] for sparse corner subgoal graphs.
///
/// Uniform hop cost only (`traversal_cost == 1`). Correctness-first foundation with
/// online A* fallback when the subgoal set is empty, large, or abstract search fails.
/// Prefer as a multi-query experiment baseline, not a large-map acceleration claim.
#[derive(Debug, Clone, Copy, Default)]
pub struct SubgoalGraphBuilder;

impl SubgoalGraphBuilder {
    /// Creates a subgoal-graph builder (no configuration knobs in v0).
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl PreprocessedGridBuilder for SubgoalGraphBuilder {
    type Map = PreparedSubgoalGraph;

    fn name(&self) -> &'static str {
        "subgoal-graph"
    }

    fn preprocess(&self, grid: &Grid) -> Result<Self::Map, PreprocessedGridBuildError> {
        ensure_uniform_traversal_costs(grid)?;
        let subgoals = select_corner_subgoals(grid);
        Ok(PreparedSubgoalGraph {
            grid: grid.clone(),
            metadata: metadata_for_grid(grid, self.name(), "subgoal-graph-query"),
            subgoals,
        })
    }
}

/// Prepared subgoal graph implementing [`PreparedGridSearch`].
///
/// Sparse corner-subgoal abstract search with online A* fallback; correctness-first,
/// not a performance claim for huge maps. Uniform hop cost only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreparedSubgoalGraph {
    grid: Grid,
    metadata: PreprocessedGridMetadata,
    subgoals: Vec<Point>,
}

impl PreparedSubgoalGraph {
    /// Returns a [`SubgoalGraphBuilder`] for preprocess entry.
    #[must_use]
    pub fn builder() -> SubgoalGraphBuilder {
        SubgoalGraphBuilder
    }

    /// Number of corner subgoals retained after preprocess.
    #[must_use]
    pub fn subgoal_count(&self) -> usize {
        self.subgoals.len()
    }
}

impl PreparedGridSearch for PreparedSubgoalGraph {
    fn name(&self) -> &'static str {
        self.metadata.builder_name
    }

    fn grid(&self) -> &Grid {
        &self.grid
    }

    fn metadata(&self) -> &PreprocessedGridMetadata {
        &self.metadata
    }

    fn search(&self, request: SearchRequest) -> SearchResult {
        crate::search::validate_request(&self.grid, request)?;
        // Keep abstract search sparse: too many corners degrades to online A*.
        if request.start == request.goal || self.subgoals.is_empty() || self.subgoals.len() > 64 {
            return AStar.search(&self.grid, request);
        }

        let watch = crate::search::BudgetWatch::start(request.budget);
        let mut visited_nodes = 1;
        watch
            .check(visited_nodes)
            .map_err(crate::search::budget_error)?;

        // Start has exact BFS edges to every reachable corner and the goal.
        // No route via another corner can strictly improve those distances.
        // Corners win ties with Goal, even when they coincide with an endpoint.
        let start = self.grid.index_of(request.start).expect("validated start");
        let goal = self.grid.index_of(request.goal).expect("validated goal");
        let (parents, depth) = bfs_to_goal_layer(&self.grid, start, goal);
        for &corner in &self.subgoals {
            if parents[self.grid.index_of(corner).expect("in-bounds corner")] != UNSEEN {
                visited_nodes += 1;
                watch
                    .check(visited_nodes)
                    .map_err(crate::search::budget_error)?;
            }
        }
        if parents[goal] == UNSEEN {
            return AStar.search(&self.grid, request);
        }
        crate::search::found(
            reconstruct_path(&self.grid, &parents, start, goal, depth),
            visited_nodes + 1,
        )
    }
}

/// Walkable cells that sit at free-space corners relative to obstacles.
fn select_corner_subgoals(grid: &Grid) -> Vec<Point> {
    let mut subgoals = Vec::new();
    let width = grid.width();
    let height = grid.height();

    for y in 0..height {
        for x in 0..width {
            let point = Point::new(x, y);
            if grid.is_walkable(point) && is_free_space_corner(grid, point) {
                subgoals.push(point);
            }
        }
    }

    subgoals
}

fn is_free_space_corner(grid: &Grid, point: Point) -> bool {
    // 8-neighbor corner pattern: two consecutive cardinals free and the
    // intervening diagonal blocked (or out of bounds).
    let dirs = [
        (1isize, 0isize),
        (1, 1),
        (0, 1),
        (-1, 1),
        (-1, 0),
        (-1, -1),
        (0, -1),
        (1, -1),
    ];

    for i in (0..8).step_by(2) {
        let (c1x, c1y) = dirs[i];
        let (dx, dy) = dirs[(i + 1) % 8];
        let (c2x, c2y) = dirs[(i + 2) % 8];
        let cardinal_a = offset_point(point, c1x, c1y);
        let diagonal = offset_point(point, dx, dy);
        let cardinal_b = offset_point(point, c2x, c2y);

        if is_free(grid, cardinal_a)
            && is_free(grid, cardinal_b)
            && is_blocked_or_oob(grid, diagonal)
        {
            return true;
        }
    }

    false
}

fn offset_point(point: Point, dx: isize, dy: isize) -> Option<Point> {
    let x = point.x as isize + dx;
    let y = point.y as isize + dy;
    if x < 0 || y < 0 {
        return None;
    }
    Some(Point::new(x as usize, y as usize))
}

fn is_free(grid: &Grid, point: Option<Point>) -> bool {
    point.is_some_and(|p| grid.index_of(p).is_some() && grid.is_walkable(p))
}

fn is_blocked_or_oob(grid: &Grid, point: Option<Point>) -> bool {
    match point {
        None => true,
        Some(p) => grid.index_of(p).is_none() || !grid.is_walkable(p),
    }
}

fn ensure_uniform_traversal_costs(grid: &Grid) -> Result<(), PreprocessedGridBuildError> {
    for y in 0..grid.height() {
        for x in 0..grid.width() {
            let point = Point::new(x, y);
            if let Some(cost) = grid.traversal_cost(point)
                && cost != 1
            {
                return Err(PreprocessedGridBuildError::NonUniformCost {
                    algorithm: "subgoal-graph",
                    point,
                    cost,
                });
            }
        }
    }
    Ok(())
}

/// Finish the layer that discovers the goal so all tied corners have parents,
/// but no more distant corner does. An unreachable goal exhausts the component.
fn bfs_to_goal_layer(grid: &Grid, start: usize, goal: usize) -> (Vec<usize>, usize) {
    let mut parents = vec![UNSEEN; grid.cell_count()];
    parents[start] = start;
    let mut queue = VecDeque::from([start]);
    let mut depth = 0;
    while !queue.is_empty() && parents[goal] == UNSEEN {
        depth += 1;
        for _ in 0..queue.len() {
            let current = queue.pop_front().expect("current BFS layer");
            grid.for_each_neighbor4(grid.point_from_index(current), |_, next| {
                if parents[next] == UNSEEN {
                    parents[next] = current;
                    queue.push_back(next);
                }
            });
        }
    }
    (parents, depth)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Cell, SearchRequest};

    #[test]
    fn subgoals_at_the_goal_distance_expand_before_the_goal() {
        use crate::{BudgetExhausted, GridSearchError, SearchBudget};

        let mut grid = Grid::new(3, 3).unwrap();
        grid.set_cell(Point::new(1, 1), Cell::Blocked).unwrap();
        let prepared = SubgoalGraphBuilder.preprocess(&grid).unwrap();
        let request = SearchRequest::new(Point::new(0, 0), Point::new(2, 0));
        // Start, its coincident corner, and both corners two hops away expand.
        assert_eq!(
            prepared.search(request.with_budget(SearchBudget::max_expansions(4))),
            Err(GridSearchError::BudgetExhausted(
                BudgetExhausted::Expansions {
                    limit: 4,
                    expansions: 4,
                }
            ))
        );
        let result = prepared
            .search(request.with_budget(SearchBudget::max_expansions(5)))
            .unwrap();
        assert_eq!(result.stats().visited_nodes, 5);
        assert_eq!(result.cost(), Some(2));
    }

    #[test]
    fn subgoal_graph_matches_astar_on_simple_gap() {
        let mut grid = Grid::new(7, 5).expect("grid");
        for y in 0..5 {
            if y != 2 {
                grid.set_cell(Point::new(3, y), Cell::Blocked)
                    .expect("valid grid edit");
            }
        }

        let prepared = SubgoalGraphBuilder
            .preprocess(&grid)
            .expect("preprocess should succeed");
        let request = SearchRequest::new(Point::new(0, 2), Point::new(6, 2));
        let subgoal = prepared.search(request);
        let exact = AStar.search(&grid, request);

        assert!(subgoal.as_ref().expect("valid search request").is_found());
        assert_eq!(
            subgoal.as_ref().expect("valid search request").cost(),
            exact.as_ref().expect("valid search request").cost()
        );
    }

    #[test]
    fn subgoal_graph_rejects_weighted_grids() {
        let mut grid = Grid::new(4, 3).expect("grid dimensions are valid");
        grid.set_traversal_cost(Point::new(1, 1), 3)
            .expect("cost should be valid");

        let error = SubgoalGraphBuilder
            .preprocess(&grid)
            .expect_err("weighted grid should fail");
        assert!(error.to_string().contains("uniform"));
    }

    #[test]
    fn subgoal_graph_queries_an_immutable_snapshot() {
        let mut grid = Grid::new(5, 1).expect("grid dimensions are valid");
        let request = SearchRequest::new(Point::new(0, 0), Point::new(4, 0));
        let prepared = SubgoalGraphBuilder
            .preprocess(&grid)
            .expect("preprocess should succeed");
        grid.set_cell(Point::new(2, 0), Cell::Blocked)
            .expect("cell should be in bounds");

        let prepared_result = prepared.search(request).expect("valid search request");
        let changed = AStar.search(&grid, request).expect("valid search request");

        assert!(prepared_result.is_found());
        assert_eq!(prepared_result.path().map(|path| path.cost()), Some(4));
        assert!(!changed.is_found());
    }

    #[test]
    fn subgoal_graph_matches_astar_on_a_uniform_obstacle_course() {
        let mut grid = Grid::new(7, 5).expect("grid dimensions are valid");
        for y in 0..5 {
            if y != 2 {
                grid.set_cell(Point::new(3, y), Cell::Blocked)
                    .expect("fixture point is in bounds");
            }
        }
        let request = SearchRequest::new(Point::new(0, 2), Point::new(6, 2));

        let prepared = SubgoalGraphBuilder
            .preprocess(&grid)
            .expect("subgoal preprocessing succeeds");
        let prepared_result = prepared.search(request).expect("request is valid");
        let exact = AStar.search(&grid, request).expect("request is valid");

        assert_eq!(prepared_result.cost(), exact.cost());
        assert_eq!(prepared_result.is_found(), exact.is_found());
        assert!(
            prepared_result
                .path()
                .is_some_and(|path| prepared.grid().path_is_walkable(path.steps()))
        );
    }
}
