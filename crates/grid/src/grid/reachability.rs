//! Optional connected-component index for walkable cells on a [`Grid`].
//!
//! [`Grid::index_reachability`] builds it with the same 4-connected neighborhood as
//! online search, letting solvers reject a valid but disconnected pair before their
//! own work begins. It is an optimization only: rebuild it after a walkability edit,
//! or omit it when queries are too sparse to justify preprocessing.

use super::{Cell, Grid};
use crate::Point;

/// Maximal horizontal run of open cells in columns `start..end`. Its position
/// in row-major order is also its union-find node.
#[derive(Clone, Copy)]
struct OpenRun {
    row_offset: usize,
    start: usize,
    end: usize,
}

#[inline(always)]
fn uf_find(parent: &mut [u32], mut x: u32) -> u32 {
    while parent[x as usize] != x {
        let p = parent[x as usize];
        let gp = parent[p as usize];
        parent[x as usize] = gp;
        x = gp;
    }
    x
}

#[inline(always)]
fn uf_union(parent: &mut [u32], a: u32, b: u32) {
    let ra = uf_find(parent, a);
    let rb = uf_find(parent, b);
    if ra != rb {
        if ra < rb {
            parent[rb as usize] = ra;
        } else {
            parent[ra as usize] = rb;
        }
    }
}

/// Maps each walkable cell to a 4-connected component id for cheap reachability.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GridReachabilityIndex {
    width: usize,
    height: usize,
    /// `0` means blocked/no component; `id + 1` means component `id`.
    components: Vec<u32>,
    component_count: u32,
}

impl GridReachabilityIndex {
    /// Labels four-connected components by merging overlapping horizontal runs.
    ///
    /// IDs belong to this snapshot. Changing entry costs preserves connectivity;
    /// changing walkability requires a rebuild. Blocked cells have no component.
    ///
    /// # Panics
    ///
    /// Panics if the grid has more horizontal runs of open cells than `u32` can number.
    #[must_use]
    pub fn from_grid(grid: &Grid) -> Self {
        let width = grid.width();
        let height = grid.height();
        let cell_count = grid.cell_count();
        if grid.is_all_open() {
            return Self {
                width,
                height,
                components: vec![1; cell_count],
                component_count: 1,
            };
        }
        if grid.blocked_count == cell_count {
            return Self {
                width,
                height,
                components: vec![0; cell_count],
                component_count: 0,
            };
        }

        let initial_cap = height.saturating_mul(4).min(cell_count / 2 + 1).min(8192);
        let mut runs: Vec<OpenRun> = Vec::with_capacity(initial_cap);
        let mut parent: Vec<u32> = Vec::with_capacity(initial_cap);
        let cells = grid.cells();
        let mut prev_start = 0usize;
        let mut prev_end = 0usize;

        for y in 0..height {
            let row_offset = y * width;
            let row = &cells[row_offset..row_offset + width];
            let curr_start = runs.len();
            let mut x = 0usize;
            while x < width {
                if row[x] == Cell::Blocked {
                    x += 1;
                    while x + 8 <= width && row[x..x + 8] == [Cell::Blocked; 8] {
                        x += 8;
                    }
                    while x < width && row[x] == Cell::Blocked {
                        x += 1;
                    }
                    if x >= width {
                        break;
                    }
                }
                let start = x;
                x += 1;
                while x + 8 <= width && row[x..x + 8] == [Cell::Open; 8] {
                    x += 8;
                }
                while x < width && row[x] == Cell::Open {
                    x += 1;
                }
                let run_idx = u32::try_from(parent.len()).expect("run count fits in u32");
                runs.push(OpenRun {
                    row_offset,
                    start,
                    end: x,
                });
                parent.push(run_idx);
            }
            let curr_end = runs.len();

            // Runs in adjacent rows connect only through a shared column. Both
            // rows are sorted, so advance whichever run ends first.
            let mut pi = prev_start;
            let mut ci = curr_start;
            while pi < prev_end && ci < curr_end {
                let p = runs[pi];
                let c = runs[ci];
                if p.end <= c.start {
                    pi += 1;
                } else if c.end <= p.start {
                    ci += 1;
                } else {
                    uf_union(&mut parent, pi as u32, ci as u32);
                    if p.end < c.end {
                        pi += 1;
                    } else if c.end < p.end {
                        ci += 1;
                    } else {
                        pi += 1;
                        ci += 1;
                    }
                }
            }
            prev_start = curr_start;
            prev_end = curr_end;
        }

        // Every union links the larger root to the smaller root, so `parent[i] <= i`
        // and each component's root is its minimum-index run. One forward pass can
        // therefore replace each parent with its stored label (`id + 1`), numbering
        // components by their first cell in row-major order.
        let mut components = vec![0u32; cell_count];
        let mut component_count = 0u32;
        for (i, run) in runs.iter().enumerate() {
            let p = parent[i] as usize;
            let label = if p == i {
                component_count += 1;
                component_count
            } else {
                parent[p]
            };
            parent[i] = label;
            components[run.row_offset + run.start..run.row_offset + run.end].fill(label);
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
        self.components[index].checked_sub(1)
    }

    /// Whether `start` and `goal` share a walkable 4-connected component.
    ///
    /// Returns `false` if either point is blocked, out of bounds, or the pair
    /// lies in different components. A walkable cell is reachable from itself.
    #[must_use]
    pub fn is_reachable(&self, start: Point, goal: Point) -> bool {
        if start.x >= self.width
            || start.y >= self.height
            || goal.x >= self.width
            || goal.y >= self.height
        {
            return false;
        }
        let s = self.components[start.y * self.width + start.x];
        s != 0 && s == self.components[goal.y * self.width + goal.x]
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
