//! Static-grid [`Pathfinder`]: Rectangular Symmetry Reduction (RSR).
//!
//! Each search builds a transient room decomposition, searches perimeter and macro
//! edges, and materializes a concrete path with the standard invalid/found/no-path
//! outcome. Its final cost recomputes per-cell [`traversal_cost`](crate::Grid::traversal_cost)
//! over path steps. Prefer [`super::astar::AStar`] as the general default; use RSR
//! only when the grid’s rectangular free space is the relevant structure.

use std::{cmp::Reverse, collections::BinaryHeap};

use super::{
    UNSEEN,
    bfs::check_first_expansion,
    dijkstra::{Dijkstra, first_budget_check},
    jps_cardinal::manhattan_distance,
};
use crate::{
    grid::{Cell, Grid},
    path::Path,
    point::Point,
    search::{Pathfinder, SearchRequest, SearchResult},
};

/// Searches room perimeters and shortcuts across rectangular open space.
///
/// Each query builds its own rooms. Within one room, a direct path costs one
/// visit unless its entry costs exceed its hop count, in which case the query
/// restarts with [`Dijkstra`]. Across rooms, the search ranks paths by hops
/// and charges cell costs only on the returned path. Use [`Dijkstra`] or
/// [`super::astar::AStar`] when you need the cheapest weighted route.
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

        let mut estimate = manhattan_distance(request.start, request.goal);
        if start_room_id == goal_room_id {
            let path = room_path(grid, request.goal, estimate, [request.start]);
            if path.cost() > estimate {
                return Dijkstra.search(grid, request);
            }
            return crate::search::found(path, 1);
        }

        check_first_expansion(request.budget)?;
        let check_at = first_budget_check(request.budget);
        let goal = SearchGoal {
            point: request.goal,
            index: goal_index,
            interior_room: (!decomposition.is_perimeter(goal_index)).then_some(goal_room_id),
        };
        let mut cost = 0;
        let mut current = vec![start_index];
        let mut next = Vec::new();
        let mut later = Deferred::new(grid.cell_count());
        // Complement the hop counts so an untouched zero means usize::MAX.
        // Both tables can share one zeroed allocation, even on a short search.
        let mut records = vec![0usize; 2 * grid.cell_count()];
        let (inverse_costs, parents) = records.split_at_mut(grid.cell_count());
        let mut visited_nodes = 0;
        let watch = crate::search::BudgetWatch::start(request.budget);

        inverse_costs[start_index] = !cost;
        // Every other queued cell gets its parent during relaxation.
        parents[start_index] = UNSEEN;

        'search: loop {
            next.clear();
            for &index in &current {
                if cost != !inverse_costs[index] {
                    continue;
                }

                visited_nodes += 1;
                if index == goal_index {
                    break 'search;
                }

                if visited_nodes >= check_at {
                    watch
                        .check(visited_nodes)
                        .map_err(crate::search::budget_error)?;
                }

                for_each_successor(
                    grid,
                    &decomposition,
                    index,
                    parents[index],
                    goal,
                    |target_index, edge_cost| {
                        let next_cost = cost + edge_cost;
                        if next_cost >= !inverse_costs[target_index] {
                            return;
                        }

                        inverse_costs[target_index] = !next_cost;
                        parents[target_index] = index;

                        let target = grid.point_from_index(target_index);
                        let estimated_total_cost =
                            next_cost + manhattan_distance(target, request.goal);
                        if edge_cost == 1 && estimated_total_cost == estimate {
                            next.push(target_index);
                        } else {
                            later.push(estimated_total_cost, next_cost, target_index);
                        }
                    },
                );
            }

            // Manhattan edges cannot decrease the estimate. A unit step that
            // preserves it belongs to the very next (estimate, cost) group.
            let heap_only = next.is_empty();
            if heap_only {
                let Some(layer) = later.first_layer() else {
                    break;
                };
                (estimate, cost) = layer;
            } else {
                cost += 1;
            }
            later.drain_layer(estimate, cost, &mut next);
            if !heap_only {
                next.sort_unstable();
            }
            std::mem::swap(&mut current, &mut next);
        }

        if inverse_costs[goal_index] == 0 {
            return crate::search::not_found(visited_nodes);
        }

        let ancestors = std::iter::successors(Some(goal_index), |&index| {
            let parent = parents[index];
            (parent != UNSEEN).then_some(parent)
        })
        .skip(1)
        .map(|index| grid.point_from_index(index));
        crate::search::found(
            room_path(grid, request.goal, cost, ancestors),
            visited_nodes,
        )
    }
}

struct Deferred {
    compact: BinaryHeap<Reverse<u64>>,
    full: BinaryHeap<Reverse<(usize, usize, usize)>>,
    compact_limit: usize,
}

impl Deferred {
    // Rank by estimate, distance, then row-major cell. Distance never
    // exceeds the estimate, so one limit covers both 21-bit fields.
    const COST_BITS: u32 = 21;
    const INDEX_BITS: u32 = u64::BITS - 2 * Self::COST_BITS;
    const COST_MASK: usize = (1 << Self::COST_BITS) - 1;
    const INDEX_MASK: usize = (1 << Self::INDEX_BITS) - 1;

    fn new(cells: usize) -> Self {
        Self {
            compact: BinaryHeap::new(),
            full: BinaryHeap::new(),
            compact_limit: if cells - 1 <= Self::INDEX_MASK {
                Self::COST_MASK
            } else {
                0
            },
        }
    }

    fn push(&mut self, estimate: usize, cost: usize, index: usize) {
        if estimate <= self.compact_limit {
            // A room crossing can enqueue an entire side. Reserve the first
            // batch lazily so straight corridors still need no heap storage.
            if self.compact.capacity() == 0 {
                self.compact.reserve(128);
            }
            let layer = ((estimate as u64) << Self::COST_BITS) | cost as u64;
            self.compact
                .push(Reverse((layer << Self::INDEX_BITS) | index as u64));
        } else {
            self.full.push(Reverse((estimate, cost, index)));
        }
    }

    fn first_layer(&self) -> Option<(usize, usize)> {
        // Every compact estimate precedes every full-width estimate.
        if let Some(&Reverse(rank)) = self.compact.peek() {
            let layer = rank >> Self::INDEX_BITS;
            Some((
                (layer >> Self::COST_BITS) as usize,
                layer as usize & Self::COST_MASK,
            ))
        } else {
            self.full
                .peek()
                .map(|&Reverse((estimate, cost, _))| (estimate, cost))
        }
    }

    fn drain_layer(&mut self, estimate: usize, cost: usize, next: &mut Vec<usize>) {
        if estimate <= self.compact_limit {
            let layer = ((estimate as u64) << Self::COST_BITS) | cost as u64;
            while let Some(&Reverse(rank)) = self.compact.peek()
                && rank >> Self::INDEX_BITS == layer
            {
                next.push(rank as usize & Self::INDEX_MASK);
                self.compact.pop();
            }
        } else {
            while let Some(&Reverse((total, distance, index))) = self.full.peek()
                && (total, distance) == (estimate, cost)
            {
                next.push(index);
                self.full.pop();
            }
        }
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
}

impl Room {
    fn connections(&self, point: Point) -> [Point; 4] {
        [
            Point::new(self.x1, point.y),
            Point::new(self.x2, point.y),
            Point::new(point.x, self.y1),
            Point::new(point.x, self.y2),
        ]
    }

    fn emit_macro_edges(&self, point: Point, stride: usize, mut f: impl FnMut(usize, usize)) {
        let opposite_x = if point.x == self.x1 {
            Some(self.x2)
        } else if point.x == self.x2 {
            Some(self.x1)
        } else {
            None
        };
        if let Some(x) = opposite_x {
            for y in self.y1..=self.y2 {
                f(y * stride + x, self.x2 - self.x1 + point.y.abs_diff(y));
            }
        }

        let y = if point.y == self.y1 {
            self.y2
        } else if point.y == self.y2 {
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

#[derive(Debug, Clone, PartialEq, Eq)]
struct RoomDecomposition {
    rooms: Vec<Room>,
    room_by_index: Vec<usize>,
}

impl RoomDecomposition {
    fn new(grid: &Grid) -> Self {
        let mut room_by_index = vec![UNSEEN; grid.cell_count()];
        let mut rooms: Vec<Room> = Vec::new();
        // A trivial room needs only a unique ID and its right edge for
        // skipping assigned runs. Encode its top-right corner in a second,
        // padded grid after all possible room indices. Both grids together
        // use fewer than four IDs per cell, which fits given the usize table.
        let trivial_stride = grid.width().next_power_of_two();

        for y in 0..grid.height() {
            let mut x = 0;
            while x < grid.width() {
                let assigned = room_by_index[y * grid.width() + x];
                if assigned != UNSEEN {
                    let right = rooms
                        .get(assigned)
                        .map_or(assigned & (trivial_stride - 1), |room| room.x2);
                    x = right + 1;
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
                let room_id = if width <= 2 || height <= 2 {
                    (grid.height() + y) * trivial_stride + x2
                } else {
                    let id = rooms.len();
                    rooms.push(Room {
                        x1: x,
                        y1: y,
                        x2,
                        y2,
                    });
                    id
                };

                for yy in y..=y2 {
                    let left = yy * grid.width() + x;
                    let right = left + width - 1;
                    // Both construction scans encounter the left edge before
                    // any interior cell. Only the perimeter needs room IDs.
                    let ids = &mut room_by_index[left..=right];
                    if yy == y || yy == y2 {
                        ids.fill(room_id);
                    } else {
                        ids[0] = room_id;
                        ids[width - 1] = room_id;
                    }
                }

                x += width;
            }
        }

        Self {
            rooms,
            room_by_index,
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

    fn is_perimeter(&self, index: usize) -> bool {
        self.room_by_index[index] != UNSEEN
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
    if min_width == 1 {
        // A single column can only grow taller, never gain an interior.
        let below = (origin.y + 1..grid.height())
            .take_while(|&y| grid.row(y)[origin.x] == Cell::Open)
            .count();
        return (1, below + 1);
    }
    let mut best = (min_width, 1);
    let mut best_score = (0, min_width);
    let mut consider = |width, height| {
        let score = (interior_node_count(width, height), width * height);
        if score > best_score {
            best_score = score;
            best = (width, height);
        }
    };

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
        let Some(wall) = row[clear..].iter().position(|&cell| cell == Cell::Blocked) else {
            continue;
        };
        // At a fixed width the tallest rectangle wins on interior or area.
        // Score it just before a wall narrows the next row.
        consider(min_width, y - origin.y);
        min_width = clear + wall;
        if min_width == 0 {
            return best;
        }
    }

    consider(min_width, grid.height() - origin.y);
    best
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

    if !decomposition.is_perimeter(current_index) {
        // Only an interior start is expanded. Its four projections include
        // any adjacent perimeter cells; no edge can improve the start cost.
        for target in decomposition.rooms[room_id].connections(current) {
            f(
                target.y * grid.width() + target.x,
                manhattan_distance(current, target),
            );
        }
        return;
    }

    for_each_cardinal_successor(grid, decomposition, current, current_index, &mut f);
    let Some(room) = decomposition.rooms.get(room_id) else {
        return;
    };

    // Only the first node in a room needs to cross it. A parent on this
    // side already offered the opposite targets. From anywhere else in
    // the room, going to this side and back is strictly longer.
    if parent_index == UNSEEN || decomposition.room_id(parent_index) != room_id {
        room.emit_macro_edges(current, grid.width(), &mut f);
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
        if decomposition.is_perimeter(target_index) {
            f(target_index, 1);
        }
    }

    if current.x + 1 < grid.width() {
        let target_index = current_index + 1;
        if decomposition.is_perimeter(target_index) {
            f(target_index, 1);
        }
    }

    if current.y > 0 {
        let target_index = current_index - grid.width();
        if decomposition.is_perimeter(target_index) {
            f(target_index, 1);
        }
    }

    if current.y + 1 < grid.height() {
        let target_index = current_index + grid.width();
        if decomposition.is_perimeter(target_index) {
            f(target_index, 1);
        }
    }
}

fn room_path(
    grid: &Grid,
    goal: Point,
    hops: usize,
    ancestors: impl IntoIterator<Item = Point>,
) -> Path {
    let mut steps = Vec::with_capacity(hops + 1);
    let mut current = goal;
    steps.push(current);
    for parent in ancestors {
        // Trace vertically first so each forward macro edge still moves
        // horizontally first, including which weighted cells it crosses.
        while current.y != parent.y {
            if current.y < parent.y {
                current.y += 1;
            } else {
                current.y -= 1;
            }
            steps.push(current);
        }
        while current.x != parent.x {
            if current.x < parent.x {
                current.x += 1;
            } else {
                current.x -= 1;
            }
            steps.push(current);
        }
    }

    steps.reverse();
    let cost = steps.iter().skip(1).fold(0usize, |total, point| {
        total.saturating_add(grid.traversal_cost(*point).unwrap_or(1))
    });
    Path::from_steps_with_cost(steps, cost).expect("path contains at least one point")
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
    fn checks_the_first_expansion_only_when_room_search_is_needed() {
        use crate::{BudgetExhausted, GridSearchError, SearchBudget};

        let grid = Grid::try_from_rows(["..#", "...", "..#", "..."]).unwrap();
        let request = SearchRequest::new(Point::new(0, 1), Point::new(1, 0))
            .with_budget(SearchBudget::max_expansions(1));
        let direct = RectangularSymmetryReduction.search(&grid, request).unwrap();
        assert_eq!(direct.cost(), Some(2));
        assert_eq!(direct.stats().visited_nodes, 1);

        // The two singletons share a right edge but belong to different rooms.
        for start in [request.start, Point::new(2, 3)] {
            let across = SearchRequest {
                start,
                goal: Point::new(2, 1),
                ..request
            };
            assert_eq!(
                RectangularSymmetryReduction
                    .search(&grid, across)
                    .unwrap_err(),
                GridSearchError::BudgetExhausted(BudgetExhausted::Expansions {
                    limit: 1,
                    expansions: 1,
                })
            );
        }
    }

    #[test]
    fn orders_deferred_layers_across_cost_and_cell_limits() {
        use super::Deferred;

        let limit = Deferred::COST_MASK;
        for last in [Deferred::INDEX_MASK, Deferred::INDEX_MASK + 1] {
            let mut later = Deferred::new(last + 1);
            later.push(limit + 1, 1, 0);
            later.push(limit, limit, last);
            later.push(limit, limit - 1, last - 1);
            later.push(limit, limit, 2);

            let mut layer = Vec::new();
            for (total, cost, expected) in [
                (limit, limit - 1, &[last - 1][..]),
                (limit, limit, &[2, last]),
                (limit + 1, 1, &[0]),
            ] {
                assert_eq!(later.first_layer(), Some((total, cost)));
                layer.clear();
                later.drain_layer(total, cost, &mut layer);
                assert_eq!(layer, expected);
            }
            assert_eq!(later.first_layer(), None);
        }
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
        let start = Point::new(1, 1);
        let goal = Point::new(4, 3);
        let result = RectangularSymmetryReduction
            .search(&grid, SearchRequest::new(start, goal))
            .expect("valid search request");

        assert_eq!(result.cost(), Some(5));
        assert_eq!(result.stats().visited_nodes, 1);
        assert_eq!(
            result.path().expect("reachable goal").steps(),
            &[
                start,
                Point::new(2, 1),
                Point::new(3, 1),
                Point::new(4, 1),
                Point::new(4, 2),
                goal,
            ]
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
        let room = &decomposition.rooms[0];

        let edges = |index| {
            let mut edges = Vec::new();
            room.emit_macro_edges(
                grid.point_from_index(index),
                grid.width(),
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

        assert!(decomposition.is_perimeter(top_left));
        assert!(!decomposition.is_perimeter(center));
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
        let goal = super::SearchGoal {
            point: Point::new(1, 1),
            index: 3,
            interior_room: None,
        };

        for index in 0..grid.cell_count() {
            assert!(decomposition.is_perimeter(index));
            let mut targets = Vec::new();
            super::for_each_successor(
                &grid,
                &decomposition,
                index,
                super::UNSEEN,
                goal,
                |i, cost| targets.push((i, cost)),
            );
            assert_eq!(targets, [(index ^ 1, 1), (index ^ 2, 1)]);
        }
    }
}
