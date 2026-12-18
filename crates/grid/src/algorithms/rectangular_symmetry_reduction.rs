//! Static-grid [`Pathfinder`]: Rectangular Symmetry Reduction (RSR).
//!
//! Each search builds a transient room decomposition, searches perimeter and macro
//! edges, and materializes a concrete path with the standard invalid/found/no-path
//! outcome. Its final cost recomputes per-cell [`traversal_cost`](crate::Grid::traversal_cost)
//! over path steps. Prefer [`super::astar::AStar`] as the general default; use RSR
//! only when the grid’s rectangular free space is the relevant structure.

use std::{cmp::Reverse, collections::BinaryHeap};

use super::{UNSEEN, dijkstra::Dijkstra};
use crate::{
    grid::{Cell, Grid},
    path::Path,
    point::Point,
    search::{Pathfinder, SearchRequest, SearchResult},
};

/// Online [`Pathfinder`]: Rectangular Symmetry Reduction (RSR).
///
/// Per-search room decomposition (no durable preprocess); searches perimeter/macro
/// edges then materializes cardinal segments. Final path cost recomputes `traversal_cost`
/// over steps. Prefer on large rectangular free spaces; falls back to Dijkstra on
/// mismatched room-path costs.
#[derive(Debug, Default, Clone, Copy)]
pub struct RectangularSymmetryReduction;

impl Pathfinder for RectangularSymmetryReduction {
    fn name(&self) -> &'static str {
        "rectangular-symmetry-reduction"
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

        let decomposition = RoomDecomposition::new(grid);
        let start_room_id = decomposition.room_id(start_index);
        let goal_room_id = decomposition.room_id(goal_index);

        if start_room_id == goal_room_id {
            let steps = direct_room_path(request.start, request.goal);
            let cost = weighted_path_cost(grid, &steps);
            if cost > manhattan_distance(request.start, request.goal) {
                return Dijkstra.search(grid, request);
            }
            return crate::search::found(
                Path::from_steps_with_cost(steps, cost).expect("path contains at least one point"),
                1,
            );
        }

        let goal = SearchGoal {
            point: request.goal,
            index: goal_index,
            interior_room: (decomposition.side_mask(goal_index) == 0).then_some(goal_room_id),
        };
        let mut estimate = manhattan_distance(request.start, request.goal);
        let mut cost = 0;
        let mut current = vec![start_index];
        let mut next = Vec::new();
        let mut later = BinaryHeap::new();
        let mut best_costs = vec![usize::MAX; grid.cell_count()];
        let mut parents = vec![0; grid.cell_count()];
        let mut visited_nodes = 0;
        let watch = crate::search::BudgetWatch::start(request.budget);

        best_costs[start_index] = 0;
        // Every other queued cell gets its parent during relaxation.
        parents[start_index] = UNSEEN;

        'search: loop {
            next.clear();
            for &index in &current {
                if cost != best_costs[index] {
                    continue;
                }

                visited_nodes += 1;
                if index == goal_index {
                    break 'search;
                }

                if let Err(reason) = watch.check(visited_nodes) {
                    return Err(crate::search::budget_error(reason));
                }

                for_each_successor(
                    grid,
                    &decomposition,
                    index,
                    parents[index],
                    goal,
                    |target_index, edge_cost| {
                        let next_cost = cost + edge_cost;
                        if next_cost >= best_costs[target_index] {
                            return;
                        }

                        best_costs[target_index] = next_cost;
                        parents[target_index] = index;

                        let target = grid.point_from_index(target_index);
                        let estimated_total_cost =
                            next_cost + manhattan_distance(target, request.goal);
                        if edge_cost == 1 && estimated_total_cost == estimate {
                            next.push(target_index);
                        } else {
                            later.push(Reverse((estimated_total_cost, next_cost, target_index)));
                        }
                    },
                );
            }

            // Manhattan edges cannot decrease the estimate. A unit step that
            // preserves it belongs to the very next (estimate, cost) group.
            let heap_only = next.is_empty();
            if heap_only {
                let Some(&Reverse((total, distance, _))) = later.peek() else {
                    break;
                };
                estimate = total;
                cost = distance;
            } else {
                cost += 1;
            }
            while let Some(&Reverse((total, distance, index))) = later.peek()
                && (total, distance) == (estimate, cost)
            {
                next.push(index);
                later.pop();
            }
            if !heap_only {
                next.sort_unstable();
            }
            std::mem::swap(&mut current, &mut next);
        }

        if best_costs[goal_index] == usize::MAX {
            return crate::search::not_found(visited_nodes);
        }

        crate::search::found(
            reconstruct_path(grid, request.start, goal_index, &parents),
            visited_nodes,
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SearchGoal {
    point: Point,
    index: usize,
    interior_room: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Room {
    x1: usize,
    y1: usize,
    x2: usize,
    y2: usize,
    trivial: bool,
}

impl Room {
    fn is_trivial(&self) -> bool {
        self.trivial
    }

    fn connections(&self, point: Point) -> [Point; 4] {
        [
            Point::new(self.x1, point.y),
            Point::new(self.x2, point.y),
            Point::new(point.x, self.y1),
            Point::new(point.x, self.y2),
        ]
    }

    fn emit_macro_edges(
        &self,
        point: Point,
        stride: usize,
        side_mask: u8,
        mut f: impl FnMut(usize, usize),
    ) {
        if self.is_trivial() || side_mask == 0 {
            return;
        }

        let opposite_x = if side_mask & SIDE_LEFT != 0 {
            Some(self.x2)
        } else if side_mask & SIDE_RIGHT != 0 {
            Some(self.x1)
        } else {
            None
        };
        if let Some(x) = opposite_x {
            for y in self.y1..=self.y2 {
                f(y * stride + x, self.x2 - self.x1 + point.y.abs_diff(y));
            }
        }

        let y = if side_mask & SIDE_TOP != 0 {
            self.y2
        } else if side_mask & SIDE_BOTTOM != 0 {
            self.y1
        } else {
            return;
        };
        for x in self.x1..=self.x2 {
            // At a corner, the opposite column already emitted the diagonal corner.
            if Some(x) != opposite_x {
                f(y * stride + x, self.y2 - self.y1 + point.x.abs_diff(x));
            }
        }
    }
}

const SIDE_LEFT: u8 = 1;
const SIDE_RIGHT: u8 = 1 << 1;
const SIDE_TOP: u8 = 1 << 2;
const SIDE_BOTTOM: u8 = 1 << 3;

#[derive(Debug, Clone, PartialEq, Eq)]
struct RoomDecomposition {
    rooms: Vec<Room>,
    room_by_index: Vec<usize>,
    side_mask_by_index: Vec<u8>,
}

impl RoomDecomposition {
    fn new(grid: &Grid) -> Self {
        let mut room_by_index = vec![UNSEEN; grid.cell_count()];
        let mut side_mask_by_index = vec![0u8; grid.cell_count()];
        let mut rooms: Vec<Room> = Vec::new();

        for y in 0..grid.height() {
            let mut x = 0;
            while x < grid.width() {
                let assigned = room_by_index[y * grid.width() + x];
                if assigned != UNSEEN {
                    x = rooms[assigned].x2 + 1;
                    continue;
                }
                let point = Point::new(x, y);
                if !grid.is_walkable(point) {
                    x += 1;
                    continue;
                }

                let (width, height) = best_room_from(grid, &room_by_index, point);
                let x2 = x + width - 1;
                let y2 = y + height - 1;
                let trivial = width <= 2 || height <= 2;
                let room = Room {
                    x1: x,
                    y1: y,
                    x2,
                    y2,
                    trivial,
                };
                let room_id = rooms.len();

                for yy in room.y1..=room.y2 {
                    let left = yy * grid.width() + x;
                    let right = left + width - 1;
                    // Both construction scans encounter the left edge before
                    // any interior cell. Only the perimeter needs room IDs.
                    let ids = &mut room_by_index[left..=right];
                    let sides = &mut side_mask_by_index[left..=right];
                    if yy == room.y1 {
                        ids.fill(room_id);
                        sides.fill(if height == 1 {
                            SIDE_TOP | SIDE_BOTTOM
                        } else {
                            SIDE_TOP
                        });
                    } else if yy == room.y2 {
                        ids.fill(room_id);
                        sides.fill(SIDE_BOTTOM);
                    } else {
                        ids[0] = room_id;
                        ids[width - 1] = room_id;
                    }
                    sides[0] |= SIDE_LEFT;
                    sides[width - 1] |= SIDE_RIGHT;
                }

                rooms.push(room);
                x += width;
            }
        }

        Self {
            rooms,
            room_by_index,
            side_mask_by_index,
        }
    }

    // All search nodes are walkable. Only an interior endpoint needs to
    // look left to its room's perimeter; other nodes already have an ID.
    fn room_id(&self, index: usize) -> usize {
        self.room_by_index[..=index]
            .iter()
            .rev()
            .copied()
            .find(|&id| id != UNSEEN)
            .expect("a walkable cell has a left perimeter")
    }

    fn room(&self, room_id: usize) -> &Room {
        &self.rooms[room_id]
    }

    fn side_mask(&self, index: usize) -> u8 {
        self.side_mask_by_index[index]
    }
}

fn best_room_from(grid: &Grid, room_by_index: &[usize], origin: Point) -> (usize, usize) {
    // Earlier rooms start at or above this row. Any that overlap a lower
    // row in these columns must already occupy the first row here.
    let first = origin.y * grid.width() + origin.x;
    let mut min_width = grid.row(origin.y)[origin.x..]
        .iter()
        .zip(&room_by_index[first..])
        .take_while(|&(&cell, &room)| cell == Cell::Open && room == UNSEEN)
        .count();
    let mut best_width = min_width;
    let mut best_height = 1;
    let mut best_interior = 0usize;
    let mut best_area = min_width;

    for y in origin.y + 1..grid.height() {
        let row = &grid.row(y)[origin.x..origin.x + min_width];
        // Test complete blocks without branching on each cell, then locate
        // the first wall in the remaining prefix.
        let (blocks, _) = row.as_chunks::<16>();
        let clear = blocks
            .iter()
            .take_while(|block| {
                block
                    .iter()
                    .fold(true, |open, &cell| open & (cell == Cell::Open))
            })
            .count()
            * 16;
        if let Some(wall) = row[clear..].iter().position(|&cell| cell == Cell::Blocked) {
            min_width = clear + wall;
        }
        if min_width == 0 {
            break;
        }

        let height = y - origin.y + 1;
        let area = min_width * height;
        let interior = interior_node_count(min_width, height);

        if (interior, area) > (best_interior, best_area) {
            best_interior = interior;
            best_area = area;
            best_width = min_width;
            best_height = height;
        }
    }

    (best_width, best_height)
}

fn interior_node_count(width: usize, height: usize) -> usize {
    width.saturating_sub(2) * height.saturating_sub(2)
}

fn for_each_successor(
    grid: &Grid,
    decomposition: &RoomDecomposition,
    current_index: usize,
    parent_index: usize,
    goal: SearchGoal,
    mut f: impl FnMut(usize, usize),
) {
    let current = grid.point_from_index(current_index);
    let room_id = decomposition.room_id(current_index);
    let room = decomposition.room(room_id);

    let side_mask = decomposition.side_mask(current_index);
    if side_mask == 0 {
        // Only an interior start is expanded. Its four projections include
        // any adjacent perimeter cells; no edge can improve the start cost.
        for target in room.connections(current) {
            f(
                target.y * grid.width() + target.x,
                manhattan_distance(current, target),
            );
        }
        return;
    }

    for_each_cardinal_successor(grid, decomposition, current, current_index, &mut f);
    if room.is_trivial() {
        return;
    }

    // Only the first node in a room needs to cross it. A parent on this
    // side already offered the opposite targets. From anywhere else in
    // the room, going to this side and back is strictly longer.
    if parent_index == UNSEEN || decomposition.room_id(parent_index) != room_id {
        room.emit_macro_edges(current, grid.width(), side_mask, &mut f);
    }

    if goal.interior_room == Some(room_id)
        && (current.x == goal.point.x || current.y == goal.point.y)
    {
        f(goal.index, manhattan_distance(current, goal.point));
    }
}

fn for_each_cardinal_successor(
    grid: &Grid,
    decomposition: &RoomDecomposition,
    current: Point,
    current_index: usize,
    mut f: impl FnMut(usize, usize),
) {
    if current.x > 0 {
        let target_index = current_index - 1;
        if decomposition.side_mask(target_index) != 0 {
            f(target_index, 1);
        }
    }

    if current.x + 1 < grid.width() {
        let target_index = current_index + 1;
        if decomposition.side_mask(target_index) != 0 {
            f(target_index, 1);
        }
    }

    if current.y > 0 {
        let target_index = current_index - grid.width();
        if decomposition.side_mask(target_index) != 0 {
            f(target_index, 1);
        }
    }

    if current.y + 1 < grid.height() {
        let target_index = current_index + grid.width();
        if decomposition.side_mask(target_index) != 0 {
            f(target_index, 1);
        }
    }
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

fn direct_room_path(start: Point, goal: Point) -> Vec<Point> {
    let mut steps = vec![start];
    steps.extend(straight_segment(start, goal));
    steps
}

fn reconstruct_path(grid: &Grid, start: Point, goal_index: usize, parents: &[usize]) -> Path {
    let mut segments = Vec::new();
    let mut current_index = goal_index;

    while parents[current_index] != UNSEEN {
        let parent_index = parents[current_index];
        let parent = grid.point_from_index(parent_index);
        let current = grid.point_from_index(current_index);
        segments.push(straight_segment(parent, current));
        current_index = parent_index;
    }

    let mut steps = vec![start];
    for segment in segments.iter().rev() {
        steps.extend(segment.iter().copied());
    }

    let cost = weighted_path_cost(grid, &steps);
    Path::from_steps_with_cost(steps, cost).expect("path contains at least one point")
}

fn weighted_path_cost(grid: &Grid, steps: &[Point]) -> usize {
    steps.iter().skip(1).fold(0usize, |total, point| {
        total.saturating_add(grid.traversal_cost(*point).unwrap_or(1))
    })
}

fn manhattan_distance(from: Point, to: Point) -> usize {
    from.x.abs_diff(to.x) + from.y.abs_diff(to.y)
}

#[cfg(test)]
mod tests {
    use crate::{
        algorithms::rectangular_symmetry_reduction::RectangularSymmetryReduction,
        grid::{Cell, Grid},
        point::Point,
        search::{Pathfinder, SearchRequest},
    };

    #[test]
    fn charges_per_cell_traversal_cost_matching_dijkstra() {
        let mut grid = Grid::new(8, 1).expect("grid dimensions are valid");
        assert_eq!(grid.set_traversal_cost(Point::new(4, 0), 5), Ok(()));

        let request = SearchRequest::new(Point::new(0, 0), Point::new(7, 0));
        let result = RectangularSymmetryReduction.search(&grid, request);

        assert!(result.as_ref().expect("valid search request").is_found());
        assert_eq!(
            result.as_ref().expect("valid search request").cost(),
            Some(11)
        );

        let path = result
            .as_ref()
            .expect("valid search request")
            .path()
            .expect("path should exist");
        let manual: usize = path
            .steps()
            .iter()
            .skip(1)
            .map(|p| grid.traversal_cost(*p).expect("walkable cell has cost"))
            .sum();
        assert_eq!(
            Some(manual),
            result.as_ref().expect("valid search request").cost()
        );

        let dijkstra_cost = crate::Dijkstra
            .search(&grid, request)
            .as_ref()
            .expect("valid search request")
            .cost();
        assert_eq!(
            result.as_ref().expect("valid search request").cost(),
            dijkstra_cost
        );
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

        let rsr = RectangularSymmetryReduction;
        let result = rsr.search(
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
    fn breaks_equal_estimate_and_distance_ties_by_cell_index() {
        let grid = Grid::try_from_rows(["....", "..##"]).expect("valid grid");
        let start = Point::new(0, 1);
        let goal = Point::new(2, 0);
        let result = RectangularSymmetryReduction
            .search(&grid, SearchRequest::new(start, goal))
            .expect("valid request");

        // The right neighbor is generated first, but the upper one wins the tie.
        let path = result.path().expect("reachable goal");
        assert_eq!(
            path.steps(),
            &[start, Point::new(0, 0), Point::new(1, 0), goal]
        );
        assert_eq!(result.stats().visited_nodes, 5);
    }

    #[test]
    fn reports_when_no_path_exists() {
        let mut grid = Grid::new(3, 3).expect("grid dimensions are valid");
        for x in 0..3 {
            grid.set_cell(Point::new(x, 1), Cell::Blocked)
                .expect("valid grid edit");
        }

        let rsr = RectangularSymmetryReduction;
        let result = rsr.search(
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

    #[test]
    fn directly_connects_points_inside_the_same_empty_room() {
        let grid = Grid::new(6, 5).expect("grid dimensions are valid");
        let rsr = RectangularSymmetryReduction;
        let result = rsr.search(
            &grid,
            SearchRequest::new(Point::new(1, 1), Point::new(4, 3)),
        );

        assert!(result.as_ref().expect("valid search request").is_found());
        assert_eq!(
            result.as_ref().expect("valid search request").cost(),
            Some(5)
        );
        assert_eq!(
            result
                .as_ref()
                .expect("valid search request")
                .stats()
                .visited_nodes,
            1
        );
    }

    #[test]
    fn same_room_weighted_route_matches_dijkstra() {
        let mut grid = Grid::new(3, 3).expect("grid dimensions are valid");
        assert_eq!(grid.set_traversal_cost(Point::new(1, 1), 100), Ok(()));

        let request = SearchRequest::new(Point::new(0, 1), Point::new(2, 1));
        let result = RectangularSymmetryReduction.search(&grid, request);
        let dijkstra = crate::Dijkstra.search(&grid, request);

        assert!(result.as_ref().expect("valid search request").is_found());
        assert_eq!(
            result.as_ref().expect("valid search request").cost(),
            Some(4)
        );
        assert_eq!(
            result.as_ref().expect("valid search request").cost(),
            dijkstra.as_ref().expect("valid search request").cost()
        );
        assert!(
            !result
                .as_ref()
                .expect("valid search request")
                .path()
                .expect("path should exist")
                .steps()
                .contains(&Point::new(1, 1))
        );
    }

    #[test]
    fn connects_inserted_room_endpoints_through_a_doorway() {
        let mut grid = Grid::new(8, 5).expect("grid dimensions are valid");
        for y in 0..5 {
            if y != 2 {
                grid.set_cell(Point::new(4, y), Cell::Blocked)
                    .expect("valid grid edit");
            }
        }

        let rsr = RectangularSymmetryReduction;
        let result = rsr.search(
            &grid,
            SearchRequest::new(Point::new(1, 1), Point::new(6, 3)),
        );

        assert!(result.as_ref().expect("valid search request").is_found());
        assert_eq!(
            result.as_ref().expect("valid search request").cost(),
            Some(7)
        );

        let path = result
            .as_ref()
            .expect("valid search request")
            .path()
            .expect("path should exist");
        assert_eq!(path.start(), Point::new(1, 1));
        assert_eq!(path.goal(), Point::new(6, 3));
        assert!(path.steps().contains(&Point::new(4, 2)));
    }

    #[test]
    fn materializes_non_trivial_room_perimeter_metadata() {
        let grid = Grid::new(4, 3).expect("grid dimensions are valid");
        let decomposition = super::RoomDecomposition::new(&grid);
        let room = decomposition.room(0);

        assert!(!room.is_trivial());
        let edges = |index| {
            let mut edges = Vec::new();
            room.emit_macro_edges(
                grid.point_from_index(index),
                grid.width(),
                decomposition.side_mask(index),
                |target, cost| edges.push((target, cost)),
            );
            edges
        };
        assert_eq!(edges(0), [(3, 3), (7, 4), (11, 5), (8, 2), (9, 3), (10, 4)]);
        assert_eq!(edges(11), [(0, 5), (4, 4), (8, 3), (1, 4), (2, 3), (3, 2)]);

        let top_left = grid
            .index_of(Point::new(0, 0))
            .expect("top-left should exist");
        let center = grid
            .index_of(Point::new(1, 1))
            .expect("center should exist");

        assert_eq!(
            decomposition.side_mask(top_left),
            super::SIDE_LEFT | super::SIDE_TOP
        );
        assert_eq!(decomposition.side_mask(center), 0);
        let goal = super::SearchGoal {
            point: grid.point_from_index(center),
            index: center,
            interior_room: Some(0),
        };
        let mut targets = Vec::new();
        super::for_each_successor(&grid, &decomposition, 1, 0, goal, |i, cost| {
            targets.push((i, cost))
        });
        assert_eq!(targets, [(top_left, 1), (2, 1), (center, 1)]);
    }

    #[test]
    fn materializes_trivial_rooms_as_search_nodes_without_macro_sides() {
        let grid = Grid::new(2, 2).expect("grid dimensions are valid");
        let decomposition = super::RoomDecomposition::new(&grid);
        let room = decomposition.room(0);

        assert!(room.is_trivial());

        for y in 0..grid.height() {
            for x in 0..grid.width() {
                let index = grid
                    .index_of(Point::new(x, y))
                    .expect("grid point should exist");
                assert_ne!(decomposition.side_mask(index), 0);
                room.emit_macro_edges(
                    Point::new(x, y),
                    grid.width(),
                    decomposition.side_mask(index),
                    |_, _| panic!("trivial rooms only have cardinal edges"),
                );
            }
        }
    }
}
