use std::collections::{HashMap, VecDeque};

use crate::{
    grid::{Cell, Grid},
    point::Point,
    polygonal::Point2,
    replanning::{
        InterpolatedGridReplanner, InterpolatedPath, InterpolatedQueryResult,
        InterpolatedSearchRequest, InterpolatedSearchResult, InterpolatedTraversalCostModel,
        query_interpolated_grid,
    },
};

pub struct FieldDStar {
    grid: Option<Grid>,
    request: Option<InterpolatedSearchRequest>,
    cost_model: InterpolatedTraversalCostModel,
}

impl Default for FieldDStar {
    fn default() -> Self {
        Self::new()
    }
}

impl FieldDStar {
    #[must_use]
    pub fn new() -> Self {
        Self {
            grid: None,
            request: None,
            cost_model: InterpolatedTraversalCostModel::CellLengthWeightedV0,
        }
    }

    fn solve(&self, grid: &Grid, request: InterpolatedSearchRequest) -> InterpolatedSearchResult {
        match query_interpolated_grid(grid, request) {
            InterpolatedQueryResult::InvalidStart => InterpolatedSearchResult::invalid_start(),
            InterpolatedQueryResult::InvalidGoal => InterpolatedSearchResult::invalid_goal(),
            InterpolatedQueryResult::NoPath { .. } => InterpolatedSearchResult::not_found(0),
            InterpolatedQueryResult::Connected {
                start_cell,
                goal_cell,
            } => {
                let (cells, visited_nodes) = shortest_cell_path(grid, start_cell, goal_cell)
                    .unwrap_or_else(|| (vec![start_cell], 0));
                let Some(path) =
                    interpolated_path_from_cells(grid, request, &cells, self.cost_model)
                else {
                    return InterpolatedSearchResult::not_found(visited_nodes);
                };
                InterpolatedSearchResult::found(path, visited_nodes)
            }
        }
    }
}

impl InterpolatedGridReplanner for FieldDStar {
    fn name(&self) -> &'static str {
        "field-d-star"
    }

    fn initialize(
        &mut self,
        grid: &Grid,
        request: InterpolatedSearchRequest,
    ) -> InterpolatedSearchResult {
        self.grid = Some(grid.clone());
        self.request = Some(request);
        self.solve(grid, request)
    }

    fn update_cell(&mut self, point: Point, cell: Cell) {
        if let Some(grid) = &mut self.grid {
            let _ = grid.set_cell(point, cell);
        }
    }

    fn update_cost(&mut self, point: Point, cost: usize) {
        if let Some(grid) = &mut self.grid {
            let _ = grid.set_traversal_cost(point, cost);
        }
    }

    fn replan(&mut self) -> InterpolatedSearchResult {
        match (&self.grid, self.request) {
            (Some(grid), Some(request)) => self.solve(grid, request),
            _ => InterpolatedSearchResult::invalid_start(),
        }
    }
}

fn shortest_cell_path(grid: &Grid, start: Point, goal: Point) -> Option<(Vec<Point>, usize)> {
    let mut frontier = VecDeque::new();
    let mut parents = HashMap::new();
    let mut visited_nodes = 0;

    frontier.push_back(start);
    parents.insert(start, start);

    while let Some(current) = frontier.pop_front() {
        visited_nodes += 1;

        if current == goal {
            let mut path = vec![goal];
            let mut cursor = goal;
            while cursor != start {
                cursor = *parents.get(&cursor)?;
                path.push(cursor);
            }
            path.reverse();
            return Some((path, visited_nodes));
        }

        for neighbor in grid.neighbors4(current) {
            if parents.contains_key(&neighbor) {
                continue;
            }
            parents.insert(neighbor, current);
            frontier.push_back(neighbor);
        }
    }

    None
}

fn interpolated_path_from_cells(
    grid: &Grid,
    request: InterpolatedSearchRequest,
    cells: &[Point],
    cost_model: InterpolatedTraversalCostModel,
) -> Option<InterpolatedPath> {
    if cells.is_empty() {
        return None;
    }

    let mut points = Vec::with_capacity(cells.len() + 1);
    points.push(request.start);

    if cells.len() > 2 {
        for cell in cells.iter().skip(1).take(cells.len() - 2) {
            points.push(cell_center(*cell));
        }
    }

    points.push(request.goal);

    InterpolatedPath::from_points_on_grid(grid, points, cost_model)
}

fn cell_center(point: Point) -> Point2 {
    Point2::new(point.x as f64 + 0.5, point.y as f64 + 0.5)
}
