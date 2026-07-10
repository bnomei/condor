//! JPS+ (4-way): precomputed jump lengths on uniform or weighted cardinal grids.
//!
//! Preprocess stores, for every walkable cell and cardinal direction, the next
//! primary jump stop (branch / elbow / dead-end). Queries use table lookup and
//! still stop early when the goal lies on the jump ray. Path costs match online
//! [`JumpPointSearch`] / A\* on Condor 4-way packs.

use std::cmp::Ordering;
use std::collections::BinaryHeap;

use crate::{
    Grid, Path, Point,
    preprocessed_grid::{
        PreparedGridSearch, PreprocessedGridBuildError, PreprocessedGridBuilder,
        PreprocessedGridMetadata, metadata_for_grid,
    },
    search::{SearchRequest, SearchResult},
};

/// Builds a [`PreparedJpsPlus`] map with precomputed jump stops.
#[derive(Debug, Clone, Copy, Default)]
pub struct JpsPlusBuilder;

impl JpsPlusBuilder {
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
        // 4 directions × cells: next jump stop independent of goal.
        let mut jumps = vec![None; cell_count * 4];

        for index in 0..cell_count {
            let point = grid.point_from_index(index);
            if !grid.is_walkable(point) {
                continue;
            }
            for (dir_i, direction) in Direction::ALL.iter().enumerate() {
                jumps[index * 4 + dir_i] = precompute_jump(grid, point, index, *direction);
            }
        }

        Ok(PreparedJpsPlus {
            grid: grid.clone(),
            jumps,
            metadata: metadata_for_grid(grid, "jps-plus", "jps-plus"),
        })
    }
}

/// Prepared JPS+ map.
#[derive(Debug, Clone)]
pub struct PreparedJpsPlus {
    grid: Grid,
    /// `jumps[index * 4 + dir]` = jump stop from this cell in that direction.
    jumps: Vec<Option<JumpEdge>>,
    metadata: PreprocessedGridMetadata,
}

impl PreparedJpsPlus {
    /// Convenience constructor matching other prepared-grid builders.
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
        search_with_tables(&self.grid, &self.jumps, request)
    }
}

#[derive(Debug, Clone, Copy)]
struct JumpEdge {
    target_index: usize,
    edge_cost: usize,
    edge_weight: usize,
}

fn precompute_jump(
    grid: &Grid,
    start: Point,
    start_index: usize,
    direction: Direction,
) -> Option<JumpEdge> {
    let mut point = start;
    let mut index = start_index;
    let mut edge_cost = 0usize;
    let mut edge_weight = 0usize;

    loop {
        let (next_point, next_index) = step(grid, point, index, direction)?;
        point = next_point;
        index = next_index;
        edge_cost = edge_cost.checked_add(1)?;
        edge_weight = edge_weight.checked_add(grid.traversal_cost(point).unwrap_or(1))?;

        let point_kind = classify_point_kind(grid, point);
        if point_kind != PointKind::StraightCorridor {
            return Some(JumpEdge {
                target_index: index,
                edge_cost,
                edge_weight,
            });
        }
    }
}

fn search_with_tables(
    grid: &Grid,
    jumps: &[Option<JumpEdge>],
    request: SearchRequest,
) -> SearchResult {
    let Some(start_index) = grid.index_of(request.start) else {
        return SearchResult::not_found(0);
    };
    let Some(goal_index) = grid.index_of(request.goal) else {
        return SearchResult::not_found(0);
    };
    if !grid.is_walkable(request.start) || !grid.is_walkable(request.goal) {
        return SearchResult::not_found(0);
    }
    if !grid.is_reachable(request.start, request.goal) {
        return SearchResult::not_found(0);
    }
    if request.start == request.goal {
        return SearchResult::found(
            Path::from_steps(vec![request.start]).expect("path contains at least one point"),
            1,
        );
    }

    let initial_heuristic = manhattan_distance(request.start, request.goal);
    let mut frontier = BinaryHeap::from([FrontierEntry {
        estimated_total_cost: initial_heuristic,
        heuristic_cost: initial_heuristic,
        cost_so_far: 0,
        index: start_index,
    }]);
    let mut best_costs = vec![None; grid.cell_count()];
    let mut parents = vec![None; grid.cell_count()];
    let mut visited_nodes = 0usize;
    best_costs[start_index] = Some(0);

    while let Some(entry) = frontier.pop() {
        if best_costs[entry.index] != Some(entry.cost_so_far) {
            continue;
        }
        visited_nodes += 1;
        if entry.index == goal_index {
            break;
        }

        let current = grid.point_from_index(entry.index);
        for (dir_i, direction) in Direction::ALL.iter().enumerate() {
            let Some(edge) = resolve_jump(
                grid,
                jumps,
                current,
                entry.index,
                *direction,
                dir_i,
                goal_index,
            ) else {
                continue;
            };
            let Some(next_cost) = entry.cost_so_far.checked_add(edge.edge_weight) else {
                continue;
            };
            if best_costs[edge.target_index].is_some_and(|best| next_cost >= best) {
                continue;
            }
            best_costs[edge.target_index] = Some(next_cost);
            parents[edge.target_index] = Some(entry.index);
            let target = grid.point_from_index(edge.target_index);
            let heuristic_cost = manhattan_distance(target, request.goal);
            frontier.push(FrontierEntry {
                estimated_total_cost: next_cost.saturating_add(heuristic_cost),
                heuristic_cost,
                cost_so_far: next_cost,
                index: edge.target_index,
            });
        }
    }

    if let Some(goal_cost) = best_costs[goal_index] {
        SearchResult::found(
            reconstruct_path(grid, &parents, start_index, goal_index, goal_cost),
            visited_nodes,
        )
    } else {
        SearchResult::not_found(visited_nodes)
    }
}

/// Use precomputed jump, but stop at the goal if it lies on the ray first.
fn resolve_jump(
    grid: &Grid,
    jumps: &[Option<JumpEdge>],
    start: Point,
    start_index: usize,
    direction: Direction,
    dir_i: usize,
    goal_index: usize,
) -> Option<JumpEdge> {
    // Prefer goal if on ray within precomputed jump (or unlimited if no jump stop).
    if let Some(to_goal) = jump_toward_goal(grid, start, start_index, direction, goal_index) {
        if let Some(pre) = jumps[start_index * 4 + dir_i] {
            if to_goal.edge_cost <= pre.edge_cost {
                return Some(to_goal);
            }
            return Some(pre);
        }
        return Some(to_goal);
    }
    jumps[start_index * 4 + dir_i]
}

fn jump_toward_goal(
    grid: &Grid,
    start: Point,
    start_index: usize,
    direction: Direction,
    goal_index: usize,
) -> Option<JumpEdge> {
    let goal = grid.point_from_index(goal_index);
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
    let mut index = start_index;
    let mut edge_cost = 0usize;
    let mut edge_weight = 0usize;
    // Walk the axis-aligned ray until the goal; any blocked cell aborts.
    loop {
        let (next_point, next_index) = step(grid, point, index, direction)?;
        point = next_point;
        index = next_index;
        edge_cost = edge_cost.checked_add(1)?;
        edge_weight = edge_weight.checked_add(grid.traversal_cost(point).unwrap_or(1))?;
        if index == goal_index {
            return Some(JumpEdge {
                target_index: index,
                edge_cost,
                edge_weight,
            });
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PointKind {
    StraightCorridor,
    Branch,
    ElbowTurn,
    DeadEnd,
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Direction {
    Left,
    Right,
    Up,
    Down,
}

impl Direction {
    const ALL: [Self; 4] = [Self::Left, Self::Right, Self::Up, Self::Down];
}

fn step(grid: &Grid, point: Point, index: usize, direction: Direction) -> Option<(Point, usize)> {
    match direction {
        Direction::Left if point.x > 0 => {
            let next = Point::new(point.x - 1, point.y);
            grid.is_walkable(next).then_some((next, index - 1))
        }
        Direction::Right if point.x + 1 < grid.width() => {
            let next = Point::new(point.x + 1, point.y);
            grid.is_walkable(next).then_some((next, index + 1))
        }
        Direction::Up if point.y > 0 => {
            let next = Point::new(point.x, point.y - 1);
            grid.is_walkable(next)
                .then_some((next, index - grid.width()))
        }
        Direction::Down if point.y + 1 < grid.height() => {
            let next = Point::new(point.x, point.y + 1);
            grid.is_walkable(next)
                .then_some((next, index + grid.width()))
        }
        _ => None,
    }
}

fn classify_point_kind(grid: &Grid, point: Point) -> PointKind {
    let neighbors = walkable_neighbor_mask(grid, point);
    let degree = neighbors.iter().filter(|w| **w).count();
    if degree != 2 {
        return if degree <= 1 {
            PointKind::DeadEnd
        } else {
            PointKind::Branch
        };
    }
    if neighbors[0] && neighbors[1] || neighbors[2] && neighbors[3] {
        PointKind::StraightCorridor
    } else {
        PointKind::ElbowTurn
    }
}

fn walkable_neighbor_mask(grid: &Grid, point: Point) -> [bool; 4] {
    [
        point.x > 0 && grid.is_walkable(Point::new(point.x - 1, point.y)),
        point.x + 1 < grid.width() && grid.is_walkable(Point::new(point.x + 1, point.y)),
        point.y > 0 && grid.is_walkable(Point::new(point.x, point.y - 1)),
        point.y + 1 < grid.height() && grid.is_walkable(Point::new(point.x, point.y + 1)),
    ]
}

fn reconstruct_path(
    grid: &Grid,
    parents: &[Option<usize>],
    start_index: usize,
    goal_index: usize,
    goal_cost: usize,
) -> Path {
    let mut segments = Vec::new();
    let mut current_index = goal_index;
    while let Some(parent_index) = parents[current_index] {
        let parent = grid.point_from_index(parent_index);
        let current = grid.point_from_index(current_index);
        segments.push(straight_segment(parent, current));
        current_index = parent_index;
    }
    let mut steps = vec![grid.point_from_index(start_index)];
    for segment in segments.iter().rev() {
        steps.extend(segment.iter().copied());
    }
    Path::from_steps_with_cost(steps, goal_cost).expect("path contains at least one point")
}

fn straight_segment(from: Point, to: Point) -> Vec<Point> {
    let mut points = Vec::with_capacity(manhattan_distance(from, to));
    let mut current = from;
    while current.x != to.x {
        current = if current.x < to.x {
            Point::new(current.x + 1, current.y)
        } else {
            Point::new(current.x - 1, current.y)
        };
        points.push(current);
    }
    while current.y != to.y {
        current = if current.y < to.y {
            Point::new(current.x, current.y + 1)
        } else {
            Point::new(current.x, current.y - 1)
        };
        points.push(current);
    }
    points
}

fn manhattan_distance(from: Point, to: Point) -> usize {
    from.x.abs_diff(to.x) + from.y.abs_diff(to.y)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AStar, JumpPointSearch, Pathfinder, SearchRequest};

    #[test]
    fn jps_plus_matches_astar_and_online_jps_on_open_field() {
        let grid = Grid::new(32, 32).unwrap();
        let prepared = JpsPlusBuilder::new().preprocess(&grid).unwrap();
        let request = SearchRequest::new(Point::new(0, 0), Point::new(31, 31));
        let plus = prepared.search(request);
        let jps = JumpPointSearch.search(&grid, request);
        let astar = AStar.search(&grid, request);
        assert!(plus.is_found() && jps.is_found() && astar.is_found());
        assert_eq!(plus.stats.path_cost, astar.stats.path_cost);
        assert_eq!(plus.stats.path_cost, jps.stats.path_cost);
    }
}
