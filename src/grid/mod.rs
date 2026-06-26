use std::{error::Error, fmt};

use crate::point::Point;

pub mod reachability;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cell {
    Open,
    Blocked,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GridBuildError {
    message: &'static str,
}

impl GridBuildError {
    const fn new(message: &'static str) -> Self {
        Self { message }
    }

    #[must_use]
    pub const fn message(&self) -> &'static str {
        self.message
    }
}

impl fmt::Display for GridBuildError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.message)
    }
}

impl Error for GridBuildError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GridTraversalCostError {
    message: &'static str,
}

impl GridTraversalCostError {
    const fn new(message: &'static str) -> Self {
        Self { message }
    }

    #[must_use]
    pub const fn message(&self) -> &'static str {
        self.message
    }
}

impl fmt::Display for GridTraversalCostError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.message)
    }
}

impl Error for GridTraversalCostError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grid {
    width: usize,
    height: usize,
    cells: Vec<Cell>,
    traversal_costs: Vec<usize>,
    reachability: Option<reachability::GridReachabilityIndex>,
}

impl Grid {
    pub fn try_new(width: usize, height: usize) -> Result<Self, GridBuildError> {
        Self::new(width, height)
    }

    /// Creates a grid with non-zero dimensions.
    pub fn new(width: usize, height: usize) -> Result<Self, GridBuildError> {
        if width == 0 {
            return Err(GridBuildError::new("grid width must be greater than zero"));
        }
        if height == 0 {
            return Err(GridBuildError::new("grid height must be greater than zero"));
        }
        let Some(cell_count) = width.checked_mul(height) else {
            return Err(GridBuildError::new("grid cell count overflows usize"));
        };

        let mut cells = Vec::new();
        cells
            .try_reserve_exact(cell_count)
            .map_err(|_| GridBuildError::new("grid cells exceed available capacity"))?;
        cells.resize(cell_count, Cell::Open);

        let mut traversal_costs = Vec::new();
        traversal_costs
            .try_reserve_exact(cell_count)
            .map_err(|_| GridBuildError::new("grid traversal costs exceed available capacity"))?;
        traversal_costs.resize(cell_count, 1);

        Ok(Self {
            width,
            height,
            cells,
            traversal_costs,
            reachability: None,
        })
    }

    pub fn index_reachability(&mut self) {
        self.reachability = Some(reachability::GridReachabilityIndex::from_grid(self));
    }

    #[must_use]
    pub fn is_reachable(&self, start: Point, goal: Point) -> bool {
        if let Some(reachability) = &self.reachability {
            reachability.is_reachable(start, goal)
        } else {
            // Default to true if not indexed, or should we flood fill?
            // Spec says "optional no-path precheck".
            // If we don't have the index, we just don't short-circuit.
            true
        }
    }

    #[must_use]
    pub const fn width(&self) -> usize {
        self.width
    }

    #[must_use]
    pub const fn height(&self) -> usize {
        self.height
    }

    #[must_use]
    pub fn cell_count(&self) -> usize {
        self.cells.len()
    }

    #[must_use]
    pub fn contains(&self, point: Point) -> bool {
        self.index_of(point).is_some()
    }

    #[must_use]
    pub fn cell(&self, point: Point) -> Option<Cell> {
        self.index_of(point).map(|index| self.cells[index])
    }

    pub fn set_cell(&mut self, point: Point, cell: Cell) -> bool {
        let Some(index) = self.index_of(point) else {
            return false;
        };

        if self.cells[index] == cell {
            return true;
        }

        self.cells[index] = cell;
        // Preserve the cell's custom traversal cost across block/reopen cycles.
        // `traversal_cost` already gates on `is_walkable`, so a blocked cell's
        // stored weight is never exposed; resetting it here would silently drop
        // weighted terrain when a temporarily blocked cell is reopened.
        self.reachability = None;
        true
    }

    #[must_use]
    pub fn is_walkable(&self, point: Point) -> bool {
        matches!(self.cell(point), Some(Cell::Open))
    }

    #[must_use]
    pub fn path_is_walkable(&self, points: &[Point]) -> bool {
        points.iter().all(|&p| self.is_walkable(p))
            && points
                .windows(2)
                .all(|pair| self.segment_is_walkable(pair[0], pair[1]))
    }

    #[must_use]
    pub fn segment_is_walkable(&self, start: Point, end: Point) -> bool {
        if start == end {
            return self.is_walkable(start);
        }

        let dx = (start.x as i64 - end.x as i64).abs();
        let dy = (start.y as i64 - end.y as i64).abs();

        if (dx == 1 && dy == 0) || (dx == 0 && dy == 1) {
            self.is_walkable(start) && self.is_walkable(end)
        } else {
            false
        }
    }

    #[must_use]
    pub fn traversal_cost(&self, point: Point) -> Option<usize> {
        let index = self.index_of(point)?;
        self.is_walkable(point)
            .then_some(self.traversal_costs[index])
    }

    pub fn try_set_traversal_cost(
        &mut self,
        point: Point,
        cost: usize,
    ) -> Result<bool, GridTraversalCostError> {
        self.set_traversal_cost(point, cost)
    }

    /// Sets a positive traversal cost for a walkable cell.
    pub fn set_traversal_cost(
        &mut self,
        point: Point,
        cost: usize,
    ) -> Result<bool, GridTraversalCostError> {
        if cost == 0 {
            return Err(GridTraversalCostError::new(
                "traversal cost must be greater than zero",
            ));
        }

        let Some(index) = self.index_of(point) else {
            return Ok(false);
        };
        if !matches!(self.cells[index], Cell::Open) {
            return Ok(false);
        }

        self.traversal_costs[index] = cost;
        Ok(true)
    }

    #[must_use]
    pub fn neighbors4(&self, point: Point) -> Vec<Point> {
        let mut neighbors = Vec::with_capacity(4);

        if point.x > 0 {
            let candidate = Point::new(point.x - 1, point.y);
            if self.is_walkable(candidate) {
                neighbors.push(candidate);
            }
        }

        if point.x + 1 < self.width {
            let candidate = Point::new(point.x + 1, point.y);
            if self.is_walkable(candidate) {
                neighbors.push(candidate);
            }
        }

        if point.y > 0 {
            let candidate = Point::new(point.x, point.y - 1);
            if self.is_walkable(candidate) {
                neighbors.push(candidate);
            }
        }

        if point.y + 1 < self.height {
            let candidate = Point::new(point.x, point.y + 1);
            if self.is_walkable(candidate) {
                neighbors.push(candidate);
            }
        }

        neighbors
    }

    #[must_use]
    pub(crate) fn index_of(&self, point: Point) -> Option<usize> {
        if point.x >= self.width || point.y >= self.height {
            return None;
        }

        Some((point.y * self.width) + point.x)
    }

    #[must_use]
    pub(crate) fn point_from_index(&self, index: usize) -> Point {
        let x = index % self.width;
        let y = index / self.width;
        Point::new(x, y)
    }
}

#[cfg(test)]
mod tests {
    use super::{Cell, Grid, Point};

    #[test]
    fn blocking_and_reopening_preserves_custom_traversal_cost() {
        let mut grid = Grid::new(3, 1).expect("grid dimensions are valid");
        let point = Point::new(1, 0);

        assert_eq!(grid.set_traversal_cost(point, 5), Ok(true));
        assert_eq!(grid.traversal_cost(point), Some(5));

        // While blocked, no traversal cost is exposed.
        assert!(grid.set_cell(point, Cell::Blocked));
        assert_eq!(grid.traversal_cost(point), None);

        // Reopening must restore the custom weight, not reset it to 1.
        assert!(grid.set_cell(point, Cell::Open));
        assert_eq!(grid.traversal_cost(point), Some(5));
    }
}
