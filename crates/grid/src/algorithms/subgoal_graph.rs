//! Sparse corner subgoals for repeated four-way, unit-cost grid searches.
//!
//! Preprocessing retains corner cells, not paths or pairwise distances. A query
//! can prove the route and corner count with Manhattan-length walks. Otherwise
//! a single BFS from the start resolves distances through the goal's layer.

use super::bfs::{
    Parent, bfs_index, bfs_stride, discover_layer, initial_frontier, reconstruct_path,
};
use super::jps_cardinal::manhattan_distance;
use crate::{
    AStar, Cell, Grid, Path, Pathfinder, Point,
    preprocessed_grid::{
        PreparedGridSearch, PreprocessedGridBuildError, PreprocessedGridBuilder,
        PreprocessedGridMetadata, metadata_for_grid,
    },
    search::{SearchRequest, SearchResult},
};

/// Selects each walkable cell opposite the only obstacle in a 2 × 2 square.
///
/// Preprocessing rejects any walkable cell with a non-unit traversal cost,
/// even when queries would fall back to [`AStar`].
#[derive(Debug, Clone, Copy, Default)]
pub struct SubgoalGraphBuilder;

impl SubgoalGraphBuilder {
    /// Creates a builder for a unit-cost grid.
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
        let open = grid.check_unit_costs_and_open().map_err(|(point, cost)| {
            PreprocessedGridBuildError::NonUniformCost {
                algorithm: self.name(),
                point,
                cost,
            }
        })?;
        let subgoals = if open {
            Vec::new()
        } else {
            select_corner_subgoals(grid)
        };
        Ok(PreparedSubgoalGraph {
            grid: grid.clone(),
            metadata: metadata_for_grid(grid, self.name(), "subgoal-graph-query"),
            subgoals,
        })
    }
}

/// Immutable grid snapshot and its distinct corner subgoals.
///
/// Equal endpoints, no corners or more than 64 corners select [`AStar`] on
/// the snapshot. Otherwise `visited_nodes` for a found path counts the start,
/// goal and every corner no farther from the start than the goal, even corners
/// at the endpoints. Expansion limits apply to the start and those corners,
/// not to each BFS cell.
///
/// If BFS exhausts the component, the search checks the corner budget first.
/// With a deadline or an index proving disconnection it delegates to A*;
/// otherwise the component size already gives the A* visit count.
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

    /// Distinct corners retained, including those beyond the 64-corner search cutoff.
    #[must_use]
    pub fn subgoal_count(&self) -> usize {
        self.subgoals.len()
    }

    /// A direct route alone does not prove the visit count. To skip BFS, every
    /// corner that could tie or beat the goal must also have a proven distance.
    fn direct_corners(
        &self,
        start: Point,
        goal: Point,
        watch: &crate::BudgetWatch,
    ) -> Result<Option<usize>, crate::BudgetExhausted> {
        let distance = manhattan_distance(start, goal);
        let mut direct = walk_direct(&self.grid, start, goal, |_| {}).is_some();
        let budget = watch.budget();
        let can_exhaust = budget.max_duration.is_none()
            && budget
                .max_expansions
                .is_some_and(|limit| limit <= self.subgoals.len() + 1);

        // Even if the goal needs a detour, every corner reached within
        // its lower bound must consume an expansion before the goal.
        let mut corners = 0;
        for &corner in &self.subgoals {
            if !direct && !can_exhaust {
                break;
            }
            if manhattan_distance(start, corner) > distance {
                continue;
            }
            if walk_direct(&self.grid, start, corner, |_| {}).is_some() {
                corners += 1;
                if can_exhaust {
                    watch.check(1 + corners)?;
                }
            } else {
                // An unproven corner might still tie the goal. Let BFS decide.
                direct = false;
            }
        }
        Ok(direct.then_some(corners))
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
        if let Some(corners) = self
            .direct_corners(request.start, request.goal, &watch)
            .map_err(crate::search::budget_error)?
        {
            if watch.budget().max_duration.is_some() {
                for visited in 2..=corners + 1 {
                    watch.check(visited).map_err(crate::search::budget_error)?;
                }
            }
            // Allocate the route only after proving it and checking the budget.
            let mut steps = Vec::with_capacity(manhattan_distance(request.start, request.goal) + 1);
            steps.push(request.start);
            walk_direct(&self.grid, request.start, request.goal, |point| {
                steps.push(point)
            })
            .expect("the prepared grid is immutable");
            return crate::search::found(
                Path::from_steps(steps).expect("path includes the start"),
                corners + 2,
            );
        }

        // Start has exact BFS edges to every reachable corner and the goal.
        // No route via another corner can strictly improve those distances.
        // Corners win ties with Goal, even when they coincide with an endpoint.
        let goal = bfs_index(&self.grid, request.goal);
        let (parents, depth, expanded) = bfs_to_goal_layer(&self.grid, request.start, goal);
        for &corner in &self.subgoals {
            if parents[bfs_index(&self.grid, corner)] != Parent::Unseen {
                visited_nodes += 1;
                watch
                    .check(visited_nodes)
                    .map_err(crate::search::budget_error)?;
            }
        }
        if parents[goal] == Parent::Unseen {
            if watch.budget().max_duration.is_some()
                || !self.grid.is_reachable(request.start, request.goal)
            {
                return AStar.search(&self.grid, request);
            }
            // With unit costs and a consistent heuristic, an unsuccessful A*
            // expands each cell of the exhausted component exactly once.
            if let Some(limit) = watch.budget().max_expansions
                && limit <= expanded
            {
                watch.check(limit).map_err(crate::search::budget_error)?;
            }
            return crate::search::not_found(expanded);
        }
        crate::search::found(
            reconstruct_path(&self.grid, &parents, goal, depth + 1),
            visited_nodes + 1,
        )
    }
}

// A successful walk attains the Manhattan lower bound. Among such paths
// BFS prefers horizontal steps at every fork, so it returns this exact path.
// Every step approaches an in-bounds goal, so raw indices cannot leave the row
// or the grid.
fn walk_direct(
    grid: &Grid,
    mut at: Point,
    goal: Point,
    mut visit: impl FnMut(Point),
) -> Option<()> {
    let width = grid.width();
    let cells = grid.cells();
    let dx: isize = if at.x < goal.x { 1 } else { -1 };
    let dy: isize = if at.y < goal.y { 1 } else { -1 };
    let step_y = dy * width as isize;
    let mut idx = at.y * width + at.x;
    while at != goal {
        if at.x != goal.x {
            let next_idx = idx.wrapping_add_signed(dx);
            if cells[next_idx] == Cell::Open {
                idx = next_idx;
                at.x = at.x.wrapping_add_signed(dx);
                visit(at);
                continue;
            }
        }
        if at.y == goal.y {
            return None;
        }
        idx = idx.wrapping_add_signed(step_y);
        if cells[idx] != Cell::Open {
            return None;
        }
        at.y = at.y.wrapping_add_signed(dy);
        visit(at);
    }
    Some(())
}

/// Walkable cells that sit at free-space corners relative to obstacles.
fn select_corner_subgoals(grid: &Grid) -> Vec<Point> {
    let width = grid.width();
    let mut corners = vec![0u64; grid.cell_count().div_ceil(64)];
    let mut mark = |i: usize, open: bool| corners[i / 64] |= u64::from(open) << (i % 64);
    // A corner is opposite the only wall in a 2×2 square. Only a column
    // with one blocked cell can contribute that wall, so equal 8-cell blocks
    // in both rows hold none.
    for y in 1..grid.height() {
        let above = grid.row(y - 1);
        let below = grid.row(y);
        let (above_chunks, _) = above.as_chunks::<8>();
        let (below_chunks, _) = below.as_chunks::<8>();
        let mut handle_col = |x: usize| {
            if above[x] == below[x] {
                return;
            }
            let row = if above[x] == Cell::Open { y - 1 } else { y };
            let i = row * width + x;
            let open = |col: usize| (above[col] == Cell::Open) & (below[col] == Cell::Open);
            if x > 0 {
                mark(i - 1, open(x - 1));
            }
            if x + 1 < width {
                mark(i + 1, open(x + 1));
            }
        };
        for (chunk_idx, (ab, bl)) in above_chunks.iter().zip(below_chunks.iter()).enumerate() {
            if ab == bl {
                continue;
            }
            let base = chunk_idx * 8;
            for offset in 0..8 {
                handle_col(base + offset);
            }
        }
        for x in above_chunks.len() * 8..width {
            handle_col(x);
        }
    }
    let count = corners.iter().map(|w| w.count_ones() as usize).sum();
    let mut points = Vec::with_capacity(count);
    for (index, mut word) in corners.into_iter().enumerate() {
        while word != 0 {
            points.push(grid.point_from_index(index * 64 + word.trailing_zeros() as usize));
            word &= word - 1;
        }
    }
    points
}

/// Finish the layer that discovers the goal so all tied corners have parents,
/// but no more distant corner does. An unreachable goal exhausts the component.
fn bfs_to_goal_layer(grid: &Grid, start: Point, goal: usize) -> (Vec<Parent>, usize, usize) {
    let mut parents = Parent::for_bfs(grid, start.y);
    let origin = bfs_index(grid, start);
    parents[origin] = Parent::Root;
    let mut frontier = initial_frontier(origin);
    let mut next = Vec::new();
    let mut depth = 0;
    let mut expanded = 0;
    while !frontier.is_empty() && parents[goal] == Parent::Unseen {
        depth += 1;
        expanded += frontier.len();
        Parent::prepare_layer(grid, &mut parents, start.y, depth);
        discover_layer(bfs_stride(grid), &mut frontier, &mut parents, &mut next);
    }
    (parents, depth, expanded)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Cell, SearchRequest};

    #[test]
    fn overlapping_corners_survive_a_solid_next_row() {
        let grid = Grid::try_from_rows(["#.#", "...", "###"]).unwrap();
        let prepared = SubgoalGraphBuilder.preprocess(&grid).unwrap();
        assert_eq!(prepared.subgoal_count(), 1);
        let request = SearchRequest::new(Point::new(0, 1), Point::new(2, 1));
        assert_eq!(prepared.search(request).unwrap().stats().visited_nodes, 3);
    }

    #[test]
    fn adjacent_corners_survive_word_boundaries_and_the_partial_last_word() {
        let mut grid = Grid::new(66, 3).unwrap();
        for x in [62, 65] {
            grid.set_cell(Point::new(x, 1), Cell::Blocked).unwrap();
        }
        let prepared = SubgoalGraphBuilder.preprocess(&grid).unwrap();
        assert_eq!(prepared.subgoal_count(), 6);
        for y in [0, 2] {
            let request = SearchRequest::new(Point::new(63, y), Point::new(64, y));
            assert_eq!(prepared.search(request).unwrap().stats().visited_nodes, 4);
        }
    }

    #[test]
    fn direct_subgoal_paths_follow_bfs_turn_order() {
        let grid = Grid::try_from_rows(["..#..", "..#..", ".....", "..#..", "..#.."]).unwrap();
        let prepared = SubgoalGraphBuilder.preprocess(&grid).unwrap();
        let request = SearchRequest::new(Point::new(0, 0), Point::new(4, 4));
        let result = prepared.search(request).unwrap();
        assert_eq!(
            result.path(),
            crate::Bfs.search(&grid, request).unwrap().path()
        );
        assert_eq!(result.stats().visited_nodes, 4);
    }

    #[test]
    fn nearby_corners_behind_a_wall_can_require_a_longer_detour_than_the_goal() {
        let grid = Grid::try_from_rows(["..#...", "..#.#.", "..#...", "..#...", "......"]).unwrap();
        let prepared = SubgoalGraphBuilder.preprocess(&grid).unwrap();
        let request = SearchRequest::new(Point::new(1, 0), Point::new(0, 4));
        let result = prepared.search(request).unwrap();
        // Only the left side of the gap can be reached in five hops.
        assert_eq!(result.cost(), Some(5));
        assert_eq!(result.stats().visited_nodes, 3);
        assert_eq!(
            prepared.search(request.with_budget(crate::SearchBudget::max_expansions(3))),
            Ok(result)
        );
    }

    #[test]
    fn disconnected_search_preserves_corner_and_component_limits() {
        use crate::{BudgetExhausted, GridSearchError, SearchBudget};

        let mut grid = Grid::try_from_rows(["...#.", ".#.#.", "...#."]).unwrap();
        let request = SearchRequest::new(Point::new(0, 0), Point::new(4, 0));
        let search = |grid: &Grid, limit| {
            SubgoalGraphBuilder
                .preprocess(grid)
                .unwrap()
                .search(request.with_budget(SearchBudget::max_expansions(limit)))
        };
        let exhausted = |limit| {
            Err(GridSearchError::BudgetExhausted(
                BudgetExhausted::Expansions {
                    limit,
                    expansions: limit,
                },
            ))
        };
        // Four corners plus the start precede the eight-cell fallback.
        assert_eq!(search(&grid, 8), exhausted(8));
        assert_eq!(search(&grid, 9), crate::search::not_found(8));
        grid.index_reachability();
        assert_eq!(search(&grid, 5), exhausted(5));
        assert_eq!(search(&grid, 6), crate::search::not_found(0));
    }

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
