use crate::point::Point;

pub mod reachability;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cell {
    Open,
    Blocked,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grid {
    width: usize,
    height: usize,
    cells: Vec<Cell>,
    traversal_costs: Vec<usize>,
    reachability: Option<reachability::GridReachabilityIndex>,
}

impl Grid {
    #[must_use]
    pub fn new(width: usize, height: usize) -> Self {
        assert!(width > 0, "grid width must be greater than zero");
        assert!(height > 0, "grid height must be greater than zero");

        Self {
            width,
            height,
            cells: vec![Cell::Open; width * height],
            traversal_costs: vec![1; width * height],
            reachability: None,
        }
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
        if matches!(cell, Cell::Blocked) {
            self.traversal_costs[index] = 1;
        }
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

    pub fn set_traversal_cost(&mut self, point: Point, cost: usize) -> bool {
        assert!(cost > 0, "traversal cost must be greater than zero");

        let Some(index) = self.index_of(point) else {
            return false;
        };
        if !matches!(self.cells[index], Cell::Open) {
            return false;
        }

        self.traversal_costs[index] = cost;
        true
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
