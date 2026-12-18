//! Optional connected-component index for walkable cells on a [`Grid`].
//!
//! [`Grid::index_reachability`] builds it with the same 4-connected neighborhood as
//! online search, letting solvers reject a valid but disconnected pair before their
//! own work begins. It is an optimization only: rebuild it after a walkability edit,
//! or omit it when queries are too sparse to justify preprocessing.

use std::collections::VecDeque;

use super::{Cell, Grid};
use crate::Point;

/// Maps each walkable cell to a 4-connected component id for cheap reachability.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GridReachabilityIndex {
    width: usize,
    height: usize,
    components: Vec<Option<u32>>,
    component_count: u32,
}

impl GridReachabilityIndex {
    /// Labels four-connected components by flooding overlapping horizontal runs.
    ///
    /// IDs belong to this snapshot. Changing entry costs preserves connectivity;
    /// changing walkability requires a rebuild. Blocked cells have no component.
    #[must_use]
    pub fn from_grid(grid: &Grid) -> Self {
        let width = grid.width();
        let height = grid.height();
        if !grid.cells.contains(&Cell::Blocked) {
            return Self {
                width,
                height,
                components: vec![Some(0); grid.cell_count()],
                component_count: 1,
            };
        }
        let mut components = vec![None; width * height];
        let mut component_count = 0;
        let mut queue = VecDeque::new();

        for seed in 0..grid.cell_count() {
            if components[seed].is_some() || grid.cells[seed] == Cell::Blocked {
                continue;
            }
            let id = component_count;
            component_count += 1;

            // Mark whole horizontal runs on discovery. Only overlapping columns
            // in the adjacent rows can connect two runs by a cardinal step.
            let mark_run =
                |left: usize, index: usize, row: usize, components: &mut [Option<u32>]| {
                    let mut end = index + 1;
                    while end < row + width && grid.cells[end] == Cell::Open {
                        end += 1;
                    }
                    components[left..end].fill(Some(id));
                    (row, left - row..end - row)
                };
            let mut active = Some(mark_run(seed, seed, seed / width * width, &mut components));
            while let Some((row, span)) = active {
                for next in [row.wrapping_sub(width), row + width] {
                    if next >= grid.cell_count() {
                        continue;
                    }
                    let mut index = next + span.start;
                    while index < next + span.end {
                        if components[index].is_none() && grid.cells[index] == Cell::Open {
                            // Only the first column can enter a run midway. Seeds
                            // and later runs already start at their left edge.
                            let mut left = index;
                            if index == next + span.start {
                                while left > next && grid.cells[left - 1] == Cell::Open {
                                    left -= 1;
                                }
                            }
                            let run = mark_run(left, index, next, &mut components);
                            // The first cell beyond the marked run is a wall or the row end.
                            index = next + run.1.end + 1;
                            queue.push_back(run);
                        } else {
                            index += 1;
                        }
                    }
                }
                active = queue.pop_front();
            }
        }

        Self {
            width,
            height,
            components,
            component_count,
        }
    }

    /// Returns the component id for a walkable in-bounds cell; blocked and OOB cells return `None`.
    #[must_use]
    pub fn component_id(&self, point: Point) -> Option<u32> {
        if point.x >= self.width || point.y >= self.height {
            return None;
        }
        let index = (point.y * self.width) + point.x;
        self.components[index]
    }

    /// Whether `start` and `goal` share a walkable 4-connected component.
    ///
    /// Returns `false` if either point is blocked, out of bounds, or the pair
    /// lies in different components. A walkable cell is reachable from itself.
    #[must_use]
    pub fn is_reachable(&self, start: Point, goal: Point) -> bool {
        let start_comp = self.component_id(start);
        let goal_comp = self.component_id(goal);

        match (start_comp, goal_comp) {
            (Some(s), Some(g)) => s == g,
            _ => false,
        }
    }

    /// Number of distinct walkable components in the indexed grid.
    #[must_use]
    pub fn component_count(&self) -> u32 {
        self.component_count
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        AStar, Bfs, BidirectionalBfs, Cell, Dijkstra, JumpPointSearch, Pathfinder,
        RectangularSymmetryReduction, SearchRequest,
    };

    #[test]
    fn open_field_has_one_component() {
        let grid = Grid::new(10, 10).expect("grid dimensions are valid");
        let index = GridReachabilityIndex::from_grid(&grid);
        assert_eq!(index.component_count(), 1);
        assert!(index.is_reachable(Point::new(0, 0), Point::new(9, 9)));
    }

    #[test]
    fn overlapping_runs_connect_without_wrapping_or_crossing_diagonals() {
        let grid = Grid::try_from_rows(["##.#.", "...##", "###..", ".##.#"]).unwrap();
        let index = GridReachabilityIndex::from_grid(&grid);
        assert_eq!(index.component_count(), 4);
        assert_eq!(index.component_id(Point::new(0, 1)), Some(0));
        assert_eq!(index.component_id(Point::new(4, 0)), Some(1));
        assert_eq!(index.component_id(Point::new(3, 3)), Some(2));
        assert_eq!(index.component_id(Point::new(0, 3)), Some(3));
    }

    #[test]
    fn blocked_wall_splits_components() {
        let mut grid = Grid::new(10, 10).expect("grid dimensions are valid");
        for y in 0..10 {
            grid.set_cell(Point::new(5, y), Cell::Blocked)
                .expect("valid grid edit");
        }
        let index = GridReachabilityIndex::from_grid(&grid);
        assert_eq!(index.component_count(), 2);
        assert!(!index.is_reachable(Point::new(0, 0), Point::new(9, 9)));
        assert!(index.is_reachable(Point::new(0, 0), Point::new(4, 9)));
        assert!(index.is_reachable(Point::new(6, 0), Point::new(9, 9)));
    }

    #[test]
    fn blocked_cells_have_no_component() {
        let mut grid = Grid::new(10, 10).expect("grid dimensions are valid");
        grid.set_cell(Point::new(5, 5), Cell::Blocked)
            .expect("valid grid edit");
        let index = GridReachabilityIndex::from_grid(&grid);
        assert_eq!(index.component_id(Point::new(5, 5)), None);
    }

    #[test]
    fn out_of_bounds_points_have_no_component() {
        let grid = Grid::new(4, 4).expect("grid dimensions are valid");
        let index = GridReachabilityIndex::from_grid(&grid);
        assert_eq!(index.component_id(Point::new(4, 0)), None);
        assert_eq!(index.component_id(Point::new(0, 4)), None);
    }

    #[test]
    fn pathfinders_short_circuit_on_disconnected_islands() {
        let mut grid = Grid::new(10, 10).expect("grid dimensions are valid");
        for y in 0..10 {
            grid.set_cell(Point::new(5, y), Cell::Blocked)
                .expect("wall cell should be valid");
        }
        grid.index_reachability();

        let request = SearchRequest::new(Point::new(0, 0), Point::new(9, 9));
        let algorithms: Vec<Box<dyn Pathfinder>> = vec![
            Box::new(Bfs),
            Box::new(AStar),
            Box::new(BidirectionalBfs),
            Box::new(Dijkstra),
            Box::new(JumpPointSearch),
            Box::new(RectangularSymmetryReduction),
        ];

        for algorithm in algorithms {
            let result = algorithm
                .search(&grid, request)
                .expect("test request should be valid");
            assert!(
                !result.is_found(),
                "Algorithm {} should not find a path",
                algorithm.name()
            );
            assert_eq!(
                result.stats().visited_nodes,
                0,
                "Algorithm {} should have 0 visited nodes due to short-circuit",
                algorithm.name()
            );
        }
    }

    #[test]
    fn pathfinders_work_normally_when_no_index_present() {
        let mut grid = Grid::new(3, 3).expect("grid dimensions are valid");
        for x in 0..3 {
            grid.set_cell(Point::new(x, 1), Cell::Blocked)
                .expect("wall cell should be valid");
        }

        let request = SearchRequest::new(Point::new(0, 0), Point::new(2, 2));
        let result = AStar
            .search(&grid, request)
            .expect("test request should be valid");

        assert!(!result.is_found());
        assert!(result.stats().visited_nodes > 0);
    }
}
