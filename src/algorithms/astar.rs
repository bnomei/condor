use std::{
    cmp::Ordering,
    collections::{BTreeMap, BinaryHeap, VecDeque},
};

use crate::{
    grid::Grid,
    path::Path,
    point::Point,
    search::{Pathfinder, SearchRequest, SearchResult},
};

#[derive(Debug, Default, Clone, Copy)]
pub struct AStar;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct AStarDiagnostics {
    pub frontier_pushes: usize,
    pub frontier_pops: usize,
    pub stale_pops_skipped: usize,
    pub peak_frontier_len: usize,
    pub relaxation_attempts: usize,
    pub relaxations_accepted: usize,
    pub distinct_estimated_total_costs_popped: usize,
    pub max_equal_f_pop_run: usize,
    pub goal_cost_plateau_pops: usize,
    pub heuristic_slack_zero_pops: usize,
    pub heuristic_slack_1_to_4_pops: usize,
    pub heuristic_slack_5_to_16_pops: usize,
    pub heuristic_slack_17_plus_pops: usize,
    pub heuristic_slack_sum: usize,
    pub max_heuristic_slack: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AStarInspection {
    pub result: SearchResult,
    pub diagnostics: AStarDiagnostics,
}

impl AStar {
    #[must_use]
    pub fn inspect(&self, grid: &Grid, request: SearchRequest) -> AStarInspection {
        let execution = search_impl::<true>(grid, request);
        AStarInspection {
            result: execution.result,
            diagnostics: execution.diagnostics,
        }
    }
}

impl Pathfinder for AStar {
    fn name(&self) -> &'static str {
        "astar"
    }

    fn search(&self, grid: &Grid, request: SearchRequest) -> SearchResult {
        search_impl::<false>(grid, request).result
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct SearchExecution {
    result: SearchResult,
    diagnostics: AStarDiagnostics,
}

fn search_impl<const TRACK_DIAGNOSTICS: bool>(
    grid: &Grid,
    request: SearchRequest,
) -> SearchExecution {
    let mut diagnostics = AStarDiagnostics::default();

    let Some(start_index) = grid.index_of(request.start) else {
        return SearchExecution {
            result: SearchResult::not_found(0),
            diagnostics,
        };
    };
    let Some(goal_index) = grid.index_of(request.goal) else {
        return SearchExecution {
            result: SearchResult::not_found(0),
            diagnostics,
        };
    };

    if !grid.is_walkable(request.start) || !grid.is_walkable(request.goal) {
        return SearchExecution {
            result: SearchResult::not_found(0),
            diagnostics,
        };
    }

    if request.start == request.goal {
        return SearchExecution {
            result: SearchResult::found(Path::from_steps(vec![request.start]), 1),
            diagnostics,
        };
    }

    let initial_heuristic = manhattan_distance(request.start, request.goal);
    let mut frontier = BinaryHeap::from([FrontierEntry {
        heuristic_cost: initial_heuristic,
        estimated_total_cost: initial_heuristic,
        cost_so_far: 0,
        index: start_index,
    }]);
    let mut best_costs = vec![usize::MAX; grid.cell_count()];
    let mut parents = vec![None; grid.cell_count()];
    let mut visited_nodes = 0;
    let mut last_popped_estimated_total_cost = None;
    let mut current_equal_f_pop_run = 0usize;
    let mut popped_by_estimated_total_cost = TRACK_DIAGNOSTICS.then(BTreeMap::new);
    let goal_distance_map =
        TRACK_DIAGNOSTICS.then(|| reverse_distance_map_from_goal(grid, request.goal));

    best_costs[start_index] = 0;

    if TRACK_DIAGNOSTICS {
        diagnostics.frontier_pushes = 1;
        diagnostics.peak_frontier_len = 1;
    }

    while let Some(entry) = frontier.pop() {
        if TRACK_DIAGNOSTICS {
            diagnostics.frontier_pops += 1;
        }

        if entry.cost_so_far != best_costs[entry.index] {
            if TRACK_DIAGNOSTICS {
                diagnostics.stale_pops_skipped += 1;
            }
            continue;
        }

        if TRACK_DIAGNOSTICS {
            if last_popped_estimated_total_cost == Some(entry.estimated_total_cost) {
                current_equal_f_pop_run += 1;
            } else {
                last_popped_estimated_total_cost = Some(entry.estimated_total_cost);
                current_equal_f_pop_run = 1;
                diagnostics.distinct_estimated_total_costs_popped += 1;
            }

            diagnostics.max_equal_f_pop_run =
                diagnostics.max_equal_f_pop_run.max(current_equal_f_pop_run);

            if let Some(histogram) = &mut popped_by_estimated_total_cost {
                *histogram.entry(entry.estimated_total_cost).or_default() += 1;
            }
        }

        let current = grid.point_from_index(entry.index);
        if let Some(goal_distances) = &goal_distance_map
            && let Some(true_remaining_cost) = goal_distances[entry.index]
        {
            let heuristic_slack =
                true_remaining_cost.saturating_sub(manhattan_distance(current, request.goal));
            diagnostics.heuristic_slack_sum += heuristic_slack;
            diagnostics.max_heuristic_slack = diagnostics.max_heuristic_slack.max(heuristic_slack);

            match heuristic_slack {
                0 => diagnostics.heuristic_slack_zero_pops += 1,
                1..=4 => diagnostics.heuristic_slack_1_to_4_pops += 1,
                5..=16 => diagnostics.heuristic_slack_5_to_16_pops += 1,
                _ => diagnostics.heuristic_slack_17_plus_pops += 1,
            }
        }

        visited_nodes += 1;

        if entry.index == goal_index {
            break;
        }

        for neighbor in ordered_neighbors4(grid, current, request.goal)
            .into_iter()
            .flatten()
        {
            if TRACK_DIAGNOSTICS {
                diagnostics.relaxation_attempts += 1;
            }

            let neighbor_index = grid
                .index_of(neighbor)
                .expect("walkable neighbors must exist inside the grid");
            let next_cost = entry.cost_so_far + 1;

            if next_cost >= best_costs[neighbor_index] {
                continue;
            }

            best_costs[neighbor_index] = next_cost;
            parents[neighbor_index] = Some(entry.index);
            let heuristic_cost = manhattan_distance(neighbor, request.goal);
            frontier.push(FrontierEntry {
                heuristic_cost,
                estimated_total_cost: next_cost + heuristic_cost,
                cost_so_far: next_cost,
                index: neighbor_index,
            });

            if TRACK_DIAGNOSTICS {
                diagnostics.relaxations_accepted += 1;
                diagnostics.frontier_pushes += 1;
                diagnostics.peak_frontier_len = diagnostics.peak_frontier_len.max(frontier.len());
            }
        }
    }

    let result = if best_costs[goal_index] == usize::MAX {
        SearchResult::not_found(visited_nodes)
    } else {
        if let Some(histogram) = popped_by_estimated_total_cost {
            diagnostics.goal_cost_plateau_pops =
                histogram.get(&best_costs[goal_index]).copied().unwrap_or(0);
        }

        SearchResult::found(
            reconstruct_path(grid, &parents, start_index, goal_index),
            visited_nodes,
        )
    };

    SearchExecution {
        result,
        diagnostics,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct FrontierEntry {
    heuristic_cost: usize,
    estimated_total_cost: usize,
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

fn reconstruct_path(
    grid: &Grid,
    parents: &[Option<usize>],
    start_index: usize,
    goal_index: usize,
) -> Path {
    let mut current_index = goal_index;
    let mut steps = vec![grid.point_from_index(goal_index)];

    while current_index != start_index {
        current_index =
            parents[current_index].expect("a discovered goal must have a complete parent chain");
        steps.push(grid.point_from_index(current_index));
    }

    steps.reverse();
    Path::from_steps(steps)
}

fn reverse_distance_map_from_goal(grid: &Grid, goal: Point) -> Vec<Option<usize>> {
    let mut distances = vec![None; grid.cell_count()];
    let Some(goal_index) = grid.index_of(goal) else {
        return distances;
    };
    if !grid.is_walkable(goal) {
        return distances;
    }

    let mut queue = VecDeque::from([goal_index]);
    distances[goal_index] = Some(0);

    while let Some(index) = queue.pop_front() {
        let point = grid.point_from_index(index);
        let distance = distances[index].expect("queued nodes must have a distance");

        for neighbor in grid.neighbors4(point) {
            let neighbor_index = grid
                .index_of(neighbor)
                .expect("walkable neighbors must exist inside the grid");
            if distances[neighbor_index].is_some() {
                continue;
            }

            distances[neighbor_index] = Some(distance + 1);
            queue.push_back(neighbor_index);
        }
    }

    distances
}

fn manhattan_distance(from: Point, to: Point) -> usize {
    from.x.abs_diff(to.x) + from.y.abs_diff(to.y)
}

fn ordered_neighbors4(grid: &Grid, current: Point, goal: Point) -> [Option<Point>; 4] {
    let mut ordered = [None; 4];
    let mut count = 0;

    let mut push_direction = |direction| {
        if let Some(candidate) = step(current, direction)
            && grid.is_walkable(candidate)
            && !ordered[..count]
                .iter()
                .flatten()
                .any(|point| *point == candidate)
        {
            ordered[count] = Some(candidate);
            count += 1;
        }
    };

    match current.x.cmp(&goal.x) {
        Ordering::Less => push_direction(Direction::Right),
        Ordering::Greater => push_direction(Direction::Left),
        Ordering::Equal => {}
    }

    match current.y.cmp(&goal.y) {
        Ordering::Less => push_direction(Direction::Down),
        Ordering::Greater => push_direction(Direction::Up),
        Ordering::Equal => {}
    }

    push_direction(Direction::Right);
    push_direction(Direction::Left);
    push_direction(Direction::Down);
    push_direction(Direction::Up);

    ordered
}

fn step(point: Point, direction: Direction) -> Option<Point> {
    match direction {
        Direction::Left if point.x > 0 => Some(Point::new(point.x - 1, point.y)),
        Direction::Right => Some(Point::new(point.x + 1, point.y)),
        Direction::Up if point.y > 0 => Some(Point::new(point.x, point.y - 1)),
        Direction::Down => Some(Point::new(point.x, point.y + 1)),
        _ => None,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Direction {
    Left,
    Right,
    Up,
    Down,
}

#[cfg(test)]
mod tests {
    use crate::{
        algorithms::astar::AStar,
        grid::{Cell, Grid},
        point::Point,
        search::{Pathfinder, SearchRequest},
    };

    #[test]
    fn finds_a_shortest_path_through_the_only_gap() {
        let mut grid = Grid::new(5, 5);
        for y in 0..5 {
            if y != 2 {
                assert!(grid.set_cell(Point::new(2, y), Cell::Blocked));
            }
        }

        let astar = AStar;
        let result = astar.search(
            &grid,
            SearchRequest::new(Point::new(0, 0), Point::new(4, 4)),
        );

        assert!(result.is_found());
        assert_eq!(result.stats.path_cost, Some(8));

        let path = result.path.expect("path should exist");
        assert_eq!(path.start(), Point::new(0, 0));
        assert_eq!(path.goal(), Point::new(4, 4));
        assert!(path.steps().contains(&Point::new(2, 2)));
    }

    #[test]
    fn reports_when_no_path_exists() {
        let mut grid = Grid::new(3, 3);
        for x in 0..3 {
            assert!(grid.set_cell(Point::new(x, 1), Cell::Blocked));
        }

        let astar = AStar;
        let result = astar.search(
            &grid,
            SearchRequest::new(Point::new(0, 0), Point::new(2, 2)),
        );

        assert!(!result.is_found());
        assert_eq!(result.stats.path_cost, None);
        assert!(result.stats.visited_nodes > 0);
    }

    #[test]
    fn inspection_tracks_frontier_churn_metrics() {
        let mut grid = Grid::new(5, 5);
        for y in 0..5 {
            if y != 2 {
                assert!(grid.set_cell(Point::new(2, y), Cell::Blocked));
            }
        }

        let inspection = AStar.inspect(
            &grid,
            SearchRequest::new(Point::new(0, 0), Point::new(4, 4)),
        );

        assert!(inspection.result.is_found());
        assert_eq!(inspection.result.stats.path_cost, Some(8));
        assert!(inspection.diagnostics.frontier_pushes > 0);
        assert!(inspection.diagnostics.frontier_pops > 0);
        assert!(inspection.diagnostics.peak_frontier_len > 0);
        assert!(inspection.diagnostics.distinct_estimated_total_costs_popped > 0);
        assert!(inspection.diagnostics.max_equal_f_pop_run > 0);
        assert!(inspection.diagnostics.goal_cost_plateau_pops > 0);
        assert_eq!(
            inspection.diagnostics.heuristic_slack_zero_pops
                + inspection.diagnostics.heuristic_slack_1_to_4_pops
                + inspection.diagnostics.heuristic_slack_5_to_16_pops
                + inspection.diagnostics.heuristic_slack_17_plus_pops,
            inspection.result.stats.visited_nodes
        );
        assert!(
            inspection.diagnostics.frontier_pushes > inspection.diagnostics.relaxations_accepted
        );
        assert!(
            inspection.diagnostics.frontier_pops
                >= inspection.result.stats.visited_nodes
                    + inspection.diagnostics.stale_pops_skipped
        );
    }
}
