//! Prepared-grid [`PreparedGridSearch`]: cardinal JPS+.
//!
//! [`JpsPlusBuilder`] builds a durable per-direction jump table; [`PreparedJpsPlus`]
//! answers repeated requests with the standard invalid/found/no-path outcome without
//! rescanning rays. Jump-edge cost sums per-cell [`traversal_cost`](crate::Grid::traversal_cost)
//! with a Manhattan heuristic. Prefer it for a static repeated-query map; use
//! [`super::jump_point_search::JumpPointSearch`] for one-shot or changing maps.

use std::cmp::Ordering;
use std::collections::BinaryHeap;
use std::num::NonZeroUsize;

use super::UNSEEN;
use crate::{
    Grid, Path, Point,
    algorithms::jps_cardinal::{
        Direction, manhattan_distance, reconstruct_jump_path, step, walkable_neighbor_mask,
    },
    preprocessed_grid::{
        PreparedGridSearch, PreprocessedGridBuildError, PreprocessedGridBuilder,
        PreprocessedGridMetadata, metadata_for_grid,
    },
    search::{SearchRequest, SearchResult},
};

/// [`PreprocessedGridBuilder`] for cardinal JPS+.
///
/// Builds a durable jump table so queries avoid rescanning rays. Weighted cost model
/// matches online [`super::jump_point_search::JumpPointSearch`]. Prefer for multi-query
/// static grids; online JPS for one-shot or frequently edited maps.
#[derive(Debug, Clone, Copy, Default)]
pub struct JpsPlusBuilder;

impl JpsPlusBuilder {
    /// Creates a JPS+ builder (no configuration knobs in v0).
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
        let cell_count = grid.cell_count();
        let mut jumps = vec![None; cell_count * 4];

        for index in 0..cell_count {
            let point = grid.point_from_index(index);
            let Some(weight) = grid.traversal_cost(point) else {
                continue;
            };
            let [left, right, up, down] = walkable_neighbor_mask(grid, point);
            let straight = (left && right && !up && !down) || (up && down && !left && !right);
            let step = JumpEdge {
                target_index: index,
                edge_cost: NonZeroUsize::MIN,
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
                jumps[index * 4 + ahead as usize] = Some(step);
                jumps[(index + stride) * 4 + back as usize] =
                    jumps[index * 4 + back as usize].and_then(|tail| tail.prepend(weight));
                continue;
            }
            if right {
                jumps[(index + 1) * 4 + Direction::Left as usize] = Some(step);
            }
            if down {
                jumps[(index + grid.width()) * 4 + Direction::Up as usize] = Some(step);
            }
            // Finish each corridor once, back to and including its near stop.
            let mut finish = |direction: Direction, stride: usize| {
                let mut edge = Some(step);
                let mut from = index;
                loop {
                    from -= stride;
                    let slot = &mut jumps[from * 4 + direction as usize];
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

        Ok(PreparedJpsPlus {
            grid: grid.clone(),
            jumps,
            metadata: metadata_for_grid(grid, "jps-plus", "jps-plus"),
        })
    }
}

/// Prepared map implementing [`PreparedGridSearch`] for JPS+.
///
/// Immutable after preprocess. Path costs match online
/// [`JumpPointSearch`](crate::JumpPointSearch) on 4-way weighted packs.
#[derive(Debug, Clone)]
pub struct PreparedJpsPlus {
    grid: Grid,
    /// `jumps[index * 4 + dir]` = jump stop from this cell in that direction.
    jumps: Vec<Option<JumpEdge>>,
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
        search_with_tables(&self.grid, &self.jumps, request)
    }
}

#[derive(Debug, Clone, Copy)]
struct JumpEdge {
    target_index: usize,
    // A jump always moves, leaving zero for a missing table entry.
    edge_cost: NonZeroUsize,
    edge_weight: usize,
}

impl JumpEdge {
    fn prepend(self, weight: usize) -> Option<Self> {
        Some(Self {
            target_index: self.target_index,
            edge_cost: self.edge_cost.checked_add(1)?,
            edge_weight: weight.checked_add(self.edge_weight)?,
        })
    }
}

fn search_with_tables(
    grid: &Grid,
    jumps: &[Option<JumpEdge>],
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

    let initial_heuristic = manhattan_distance(request.start, request.goal);
    let mut frontier = BinaryHeap::new();
    let mut preferred = Some(FrontierEntry {
        estimated_total_cost: initial_heuristic,
        heuristic_cost: initial_heuristic,
        cost_so_far: 0,
        index: start_index,
    });
    let mut best_costs = vec![0; grid.cell_count()];
    let mut parents = vec![UNSEEN; grid.cell_count()];
    parents[start_index] = start_index;
    let mut visited_nodes = 0usize;
    let watch = crate::search::BudgetWatch::start(request.budget);

    while let Some(entry) = preferred.take().or_else(|| frontier.pop()) {
        if best_costs[entry.index] != entry.cost_so_far {
            continue;
        }
        visited_nodes += 1;
        if entry.index == goal_index {
            break;
        }

        if watch.has_limits()
            && let Err(reason) = watch.check(visited_nodes)
        {
            return Err(crate::search::budget_error(reason));
        }

        for direction in Direction::ALL {
            // A cardinal ray cannot reach the goal before its Manhattan distance.
            // A missing jump may still have a valid prefix if the full cost overflowed.
            let edge = match jumps[entry.index * 4 + direction as usize] {
                Some(edge) if edge.edge_cost.get() <= entry.heuristic_cost => Some(edge),
                precomputed => {
                    jump_toward_goal(grid, entry.index, direction, request.goal, goal_index)
                        .or(precomputed)
                }
            };
            let Some(edge) = edge else { continue };
            let Some(next_cost) = entry.cost_so_far.checked_add(edge.edge_weight) else {
                continue;
            };
            if parents[edge.target_index] != UNSEEN && next_cost >= best_costs[edge.target_index] {
                continue;
            }
            best_costs[edge.target_index] = next_cost;
            parents[edge.target_index] = entry.index;
            let target = grid.point_from_index(edge.target_index);
            let heuristic_cost = manhattan_distance(target, request.goal);
            let candidate = FrontierEntry {
                estimated_total_cost: next_cost.saturating_add(heuristic_cost),
                heuristic_cost,
                cost_so_far: next_cost,
                index: edge.target_index,
            };
            // A successor outranking the popped entry also beats the old heap.
            // Keep the best such successor out of the heap for the next pop.
            if candidate > entry && preferred.is_none_or(|best| candidate > best) {
                if let Some(displaced) = preferred.replace(candidate) {
                    frontier.push(displaced);
                }
            } else {
                frontier.push(candidate);
            }
        }
    }

    if parents[goal_index] != UNSEEN {
        let goal_cost = best_costs[goal_index];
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
    let mut edge_cost = 0usize;
    let mut edge_weight = 0usize;
    loop {
        let (next_point, weight) = step(grid, point, direction)?;
        point = next_point;
        edge_cost = edge_cost.checked_add(1)?;
        edge_weight = edge_weight.checked_add(weight)?;
        if point == goal {
            return Some(JumpEdge {
                target_index: goal_index,
                edge_cost: NonZeroUsize::new(edge_cost)?,
                edge_weight,
            });
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct FrontierEntry {
    estimated_total_cost: usize,
    heuristic_cost: usize,
    cost_so_far: usize,
    index: usize,
}

impl Ord for FrontierEntry {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .estimated_total_cost
            .cmp(&self.estimated_total_cost)
            .then_with(|| other.heuristic_cost.cmp(&self.heuristic_cost))
            .then_with(|| self.cost_so_far.cmp(&other.cost_so_far))
            .then_with(|| other.index.cmp(&self.index))
    }
}

impl PartialOrd for FrontierEntry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AStar, JumpPointSearch, Pathfinder, SearchRequest};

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
