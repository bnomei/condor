//! Cardinal JPS+ for repeated searches on a static, possibly weighted grid.
//!
//! A* uses Manhattan distance to search over jump stops. Straight corridors
//! compress into directed edges, but the returned path includes every cell.
//! Use [`crate::JumpPointSearch`] to scan rays online instead of keeping a table.

use std::num::NonZeroUsize;

use super::{astar::AStarFrontier, bfs::check_first_expansion, dijkstra::first_budget_check};
use crate::{
    Grid, Path, Point,
    algorithms::jps_cardinal::{
        Direction, PointKind, classify_point_kind, manhattan_distance, reconstruct_jump_path, step,
        straight_path, walkable_neighbor_mask,
    },
    preprocessed_grid::{
        PreparedGridSearch, PreprocessedGridBuildError, PreprocessedGridBuilder,
        PreprocessedGridMetadata, metadata_for_grid,
    },
    search::{SearchRequest, SearchResult},
};

/// Precomputes the next turn, branch or dead end in each cardinal direction.
///
/// Each jump sums [`Grid::traversal_cost`] for cells entered, including the
/// stop but excluding the origin. Reverse jumps can therefore cost a different
/// amount. Rebuild after changing either walkability or traversal costs.
#[derive(Debug, Clone, Copy, Default)]
pub struct JpsPlusBuilder;

impl JpsPlusBuilder {
    /// Creates a builder for a four-way jump table.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl PreprocessedGridBuilder for JpsPlusBuilder {
    type Map = PreparedJpsPlus;

    fn name(&self) -> &'static str {
        "jps-plus"
    }

    fn preprocess(&self, grid: &Grid) -> Result<Self::Map, PreprocessedGridBuildError> {
        let mut jumps = vec![[None; 4]; grid.cell_count()];

        for y in 0..grid.height() {
            for x in 0..grid.width() {
                let index = y * grid.width() + x;
                let point = Point::new(x, y);
                let Some(weight) = grid.traversal_cost(point).and_then(NonZeroUsize::new) else {
                    continue;
                };
                let [left, right, up, down] = walkable_neighbor_mask(grid, point);
                let straight = (left && right && !up && !down) || (up && down && !left && !right);
                let step = JumpEdge {
                    target_index: index,
                    edge_weight: weight,
                };
                // Left/up tails are already final. A straight cell's vacant right/down
                // slot holds its own entry cost until we reach the far stop.
                if straight {
                    let (back, ahead, stride) = if right {
                        (Direction::Left, Direction::Right, 1)
                    } else {
                        (Direction::Up, Direction::Down, grid.width())
                    };
                    jumps[index][ahead as usize] = Some(step);
                    jumps[index + stride][back as usize] =
                        jumps[index][back as usize].and_then(|tail| tail.prepend(weight));
                    continue;
                }
                if right {
                    jumps[index + 1][Direction::Left as usize] = Some(step);
                }
                if down {
                    jumps[index + grid.width()][Direction::Up as usize] = Some(step);
                }
                // Finish each corridor once, back to and including its near stop.
                let mut finish = |direction: Direction, stride: usize| {
                    let mut edge = Some(step);
                    let mut from = index;
                    loop {
                        from -= stride;
                        let slot = &mut jumps[from][direction as usize];
                        let Some(pending) = std::mem::replace(slot, edge) else {
                            break;
                        };
                        edge = edge.and_then(|tail| tail.prepend(pending.edge_weight));
                    }
                };
                if left {
                    finish(Direction::Right, 1);
                }
                if up {
                    finish(Direction::Down, grid.width());
                }
            }
        }

        Ok(PreparedJpsPlus {
            grid: grid.clone(),
            jumps,
            metadata: metadata_for_grid(grid, "jps-plus", "jps-plus"),
        })
    }
}

/// Immutable grid snapshot and goal-independent JPS+ jump table.
///
/// A goal inside a corridor shortens the jump for this query only. If the full
/// jump cost overflowed `usize`, search can still scan toward the goal for a
/// representable prefix.
///
/// `visited_nodes` counts non-stale frontier pops, not the cells crossed by
/// each jump. The direct-jump shortcut reports two visits, as if A* had popped
/// the goal immediately after the start.
#[derive(Debug, Clone)]
pub struct PreparedJpsPlus {
    grid: Grid,
    /// Each cell stores its jump stops in `Direction::ALL` order.
    jumps: Vec<[Option<JumpEdge>; 4]>,
    metadata: PreprocessedGridMetadata,
}

impl PreparedJpsPlus {
    /// Returns a [`JpsPlusBuilder`] for preprocess entry.
    #[must_use]
    pub fn builder() -> JpsPlusBuilder {
        JpsPlusBuilder::new()
    }
}

impl PreparedGridSearch for PreparedJpsPlus {
    fn name(&self) -> &'static str {
        "jps-plus"
    }

    fn grid(&self) -> &Grid {
        &self.grid
    }

    fn metadata(&self) -> &PreprocessedGridMetadata {
        &self.metadata
    }

    fn search(&self, request: SearchRequest) -> SearchResult {
        crate::search::validate_request(&self.grid, request)?;
        // Only a straight corridor can contain a goal between two jump stops.
        if classify_point_kind(&self.grid, request.goal) == PointKind::StraightCorridor {
            search_with_tables::<true>(&self.grid, &self.jumps, request)
        } else {
            search_with_tables::<false>(&self.grid, &self.jumps, request)
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct JumpEdge {
    target_index: usize,
    // All entered cells have positive cost, leaving zero for a missing jump.
    edge_weight: NonZeroUsize,
}

impl JumpEdge {
    fn prepend(self, weight: NonZeroUsize) -> Option<Self> {
        Some(Self {
            target_index: self.target_index,
            edge_weight: self.edge_weight.checked_add(weight.get())?,
        })
    }

    fn stop_at_goal(self, before_goal: bool, goal_index: usize, tail: Option<Self>) -> Self {
        // A crossing jump with the same stop in this direction contains
        // the goal. Subtract its tail, which excludes the goal's cost.
        if (self.target_index < goal_index) != before_goal
            && let Some(tail) = tail
            && self.target_index == tail.target_index
        {
            return Self {
                target_index: goal_index,
                edge_weight: NonZeroUsize::new(self.edge_weight.get() - tail.edge_weight.get())
                    .expect("the goal is strictly inside the jump"),
            };
        }
        self
    }
}

fn search_with_tables<const CORRIDOR_GOAL: bool>(
    grid: &Grid,
    jumps: &[[Option<JumpEdge>; 4]],
    request: SearchRequest,
) -> SearchResult {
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

    check_first_expansion(request.budget)?;
    let check_at = first_budget_check(request.budget);
    let initial_heuristic = manhattan_distance(request.start, request.goal);
    if request.budget.max_duration.is_none()
        && (request.start.x == request.goal.x || request.start.y == request.goal.y)
    {
        let edges = &jumps[start_index];
        for (slot, &edge) in edges.iter().enumerate() {
            let Some(edge) = edge else { continue };
            let edge = edge.stop_at_goal(
                start_index < goal_index,
                goal_index,
                jumps[goal_index][slot],
            );
            // Only this ray can cross the goal. Its zero remaining distance wins
            // ties, so a direct jump beats every competing estimate at or above it.
            if edge.target_index == goal_index
                && edges.iter().flatten().all(|other| {
                    let target = grid.point_from_index(other.target_index);
                    let remaining = manhattan_distance(target, request.goal);
                    other.edge_weight.get().saturating_add(remaining) >= edge.edge_weight.get()
                })
            {
                return crate::search::found(
                    straight_path(request.start, request.goal, edge.edge_weight.get()),
                    2,
                );
            }
        }
    }
    let mut frontier = AStarFrontier::new(start_index, initial_heuristic, grid.cell_count());
    let mut best_costs = vec![0; grid.cell_count()];
    let mut parents = vec![0; grid.cell_count()];
    let mut visited_nodes = 0usize;
    let watch = crate::search::BudgetWatch::start(request.budget);

    while let Some(entry) = frontier.pop() {
        if best_costs[entry.index] != entry.cost_so_far {
            continue;
        }
        visited_nodes += 1;
        if entry.index == goal_index {
            break;
        }

        if visited_nodes >= check_at
            && let Err(reason) = watch.check(visited_nodes)
        {
            return Err(crate::search::budget_error(reason));
        }

        let before_goal = entry.index < goal_index;
        let edges = &jumps[entry.index];
        for (direction, &precomputed) in Direction::ALL.into_iter().zip(edges) {
            let edge = match precomputed {
                _ if !CORRIDOR_GOAL => precomputed,
                Some(edge) => Some(edge.stop_at_goal(
                    before_goal,
                    goal_index,
                    jumps[goal_index][direction as usize],
                )),
                // An overflowed jump may still have a representable prefix.
                None => jump_toward_goal(grid, entry.index, direction, request.goal, goal_index),
            };
            let Some(edge) = edge else { continue };
            let Some(next_cost) = entry.cost_so_far.checked_add(edge.edge_weight.get()) else {
                continue;
            };
            // Every jump has positive weight. Only the start is reachable at zero cost.
            let best = best_costs[edge.target_index];
            if edge.target_index == start_index || (best != 0 && next_cost >= best) {
                continue;
            }
            best_costs[edge.target_index] = next_cost;
            parents[edge.target_index] = entry.index;
            let target = grid.point_from_index(edge.target_index);
            let heuristic_cost = manhattan_distance(target, request.goal);
            frontier.push_successor(entry, edge.target_index, next_cost, heuristic_cost);
        }
    }

    let goal_cost = best_costs[goal_index];
    if goal_cost != 0 {
        crate::search::found(
            reconstruct_jump_path(grid, &parents, start_index, goal_index, goal_cost),
            visited_nodes,
        )
    } else {
        crate::search::not_found(visited_nodes)
    }
}

fn jump_toward_goal(
    grid: &Grid,
    start_index: usize,
    direction: Direction,
    goal: Point,
    goal_index: usize,
) -> Option<JumpEdge> {
    let start = grid.point_from_index(start_index);
    let aligned = match direction {
        Direction::Left => start.y == goal.y && goal.x < start.x,
        Direction::Right => start.y == goal.y && goal.x > start.x,
        Direction::Up => start.x == goal.x && goal.y < start.y,
        Direction::Down => start.x == goal.x && goal.y > start.y,
    };
    if !aligned {
        return None;
    }

    let mut point = start;
    let mut edge_weight = 0usize;
    loop {
        let (next_point, weight) = step(grid, point, direction)?;
        point = next_point;
        edge_weight = edge_weight.checked_add(weight)?;
        if point == goal {
            return Some(JumpEdge {
                target_index: goal_index,
                edge_weight: NonZeroUsize::new(edge_weight)?,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AStar, JumpPointSearch, Pathfinder, SearchRequest};

    #[test]
    fn only_a_search_that_needs_to_expand_the_start_hits_the_first_limit() {
        use crate::{BudgetExhausted, GridSearchError, SearchBudget};

        let mut grid = Grid::try_from_rows(["...#."]).unwrap();
        grid.index_reachability();
        let prepared = JpsPlusBuilder.preprocess(&grid).unwrap();
        let search = |x| {
            let request = SearchRequest::new(Point::new(0, 0), Point::new(x, 0))
                .with_budget(SearchBudget::max_expansions(1));
            prepared.search(request)
        };
        assert_eq!(search(0).unwrap().cost(), Some(0));
        assert_eq!(search(4).unwrap().stats().visited_nodes, 0);
        assert_eq!(
            search(1).unwrap_err(),
            GridSearchError::BudgetExhausted(BudgetExhausted::Expansions {
                limit: 1,
                expansions: 1,
            })
        );
    }

    #[test]
    fn direct_jump_wins_a_tied_estimate_but_waits_for_a_cheaper_one() {
        use crate::{BudgetExhausted, GridSearchError, SearchBudget};

        let request = SearchRequest::new(Point::new(0, 0), Point::new(1, 0))
            .with_budget(SearchBudget::max_expansions(2));
        let search = |top| {
            let grid = Grid::try_from_rows([top, ".."]).unwrap();
            JpsPlusBuilder.preprocess(&grid).unwrap().search(request)
        };
        let tied = search(".3").unwrap();
        assert_eq!(tied.cost(), Some(3));
        assert_eq!(tied.stats().visited_nodes, 2);
        assert_eq!(
            search(".4").unwrap_err(),
            GridSearchError::BudgetExhausted(BudgetExhausted::Expansions {
                limit: 2,
                expansions: 2,
            })
        );
    }

    #[test]
    fn both_directions_charge_each_entered_cell_once_at_a_turn() {
        let grid = Grid::try_from_rows(["345", "2##", "7##"]).unwrap();
        let prepared = JpsPlusBuilder.preprocess(&grid).unwrap();
        let a = Point::new(0, 2);
        let b = Point::new(2, 0);
        for (start, goal, cost) in [(a, b, 14), (b, a, 16)] {
            let result = prepared.search(SearchRequest::new(start, goal)).unwrap();
            assert_eq!(result.cost(), Some(cost));
            assert_eq!(result.stats().visited_nodes, 3);
        }
    }

    #[test]
    fn shared_jump_stop_only_shortens_the_ray_toward_the_goal() {
        let grid = Grid::try_from_rows(["273849"]).unwrap();
        let prepared = JpsPlusBuilder.preprocess(&grid).unwrap();
        for (from, to, cost) in [(1, 4, 3 + 8 + 4), (4, 1, 8 + 3 + 7)] {
            let request = SearchRequest::new(Point::new(from, 0), Point::new(to, 0));
            assert_eq!(prepared.search(request).unwrap().cost(), Some(cost));
        }
    }

    #[test]
    fn stops_at_a_weighted_goal_before_the_end_of_the_ray() {
        let mut grid = Grid::new(4, 1).unwrap();
        let request = SearchRequest::new(Point::new(0, 0), Point::new(2, 0));
        for cost in [7, usize::MAX - 1] {
            grid.set_traversal_cost(request.goal, cost).unwrap();
            let prepared = JpsPlusBuilder.preprocess(&grid).unwrap();
            let result = prepared.search(request).unwrap();
            assert_eq!(result.cost(), Some(cost + 1));
            assert_eq!(result.stats().visited_nodes, 2);
        }
    }

    #[test]
    fn jps_plus_matches_astar_and_online_jps_on_open_field() {
        let grid = Grid::new(32, 32).unwrap();
        let prepared = JpsPlusBuilder::new().preprocess(&grid).unwrap();
        let request = SearchRequest::new(Point::new(0, 0), Point::new(31, 31));
        let plus = prepared.search(request);
        let jps = JumpPointSearch.search(&grid, request);
        let astar = AStar.search(&grid, request);
        assert!(
            plus.as_ref().expect("valid search request").is_found()
                && jps.as_ref().expect("valid search request").is_found()
                && astar.as_ref().expect("valid search request").is_found()
        );
        assert_eq!(
            plus.as_ref().expect("valid search request").cost(),
            astar.as_ref().expect("valid search request").cost()
        );
        assert_eq!(
            plus.as_ref().expect("valid search request").cost(),
            jps.as_ref().expect("valid search request").cost()
        );
        assert_eq!(prepared.metadata().builder_name, "jps-plus");
        assert_eq!(PreparedJpsPlus::builder().name(), "jps-plus");
    }

    #[test]
    fn jps_plus_matches_astar_and_online_jps_on_weighted_corridor() {
        use crate::Cell;

        let mut grid = Grid::new(8, 3).expect("grid dimensions are valid");
        for x in 0..8 {
            grid.set_cell(Point::new(x, 0), Cell::Blocked)
                .expect("top corridor wall should be valid");
            grid.set_cell(Point::new(x, 2), Cell::Blocked)
                .expect("bottom corridor wall should be valid");
        }
        grid.set_traversal_cost(Point::new(3, 1), 5)
            .expect("weighted corridor cost should be valid");

        let prepared = JpsPlusBuilder::new()
            .preprocess(&grid)
            .expect("weighted grid should preprocess");
        let request = SearchRequest::new(Point::new(0, 1), Point::new(7, 1));
        let plus = prepared.search(request).expect("valid search request");
        let astar = AStar.search(&grid, request).expect("valid search request");
        let jps = JumpPointSearch
            .search(&grid, request)
            .expect("valid search request");

        assert!(plus.is_found());
        assert_eq!(
            plus.path().map(|path| path.cost()),
            astar.path().map(|path| path.cost())
        );
        assert_eq!(
            plus.path().map(|path| path.cost()),
            jps.path().map(|path| path.cost())
        );
    }
}
