//! Dynamic-grid [`GridReplanner`](crate::GridReplanner) entrypoint (D* Lite surface).
//!
//! Lifecycle: [`GridReplanner::initialize`] seeds LPA* state, then
//! [`GridReplanner::update_cell`] /
//! [`GridReplanner::update_cost`] invalidate vertices and
//! [`GridReplanner::replan`] repairs incrementally.
//! Product name matches D* Lite; implementation reuses
//! [`LifelongPlanningAStar`] (`g`/`rhs` + priority queue).
//!
//! Cost model: per-cell [`traversal_cost`](crate::Grid::traversal_cost) on 4-connected
//! edges with Manhattan heuristic keys.
//!
//! # Examples
//!
//! ```
//! use condor_grid::{algorithms::d_star_lite::DStarLite, Grid, GridReplanner, Point, SearchRequest};
//!
//! let mut replanner = DStarLite::default();
//! let grid = Grid::new(3, 3).expect("grid dimensions are valid");
//! let request = SearchRequest::new(Point::new(0, 0), Point::new(2, 2));
//! let initial = replanner.initialize(&grid, request).expect("request is valid");
//! assert!(initial.is_found());
//! ```
use crate::algorithms::lifelong_planning_astar::LifelongPlanningAStar;
use crate::{
    grid::{Grid, GridEditError},
    point::Point,
    replanning::GridReplanner,
    search::{SearchRequest, SearchResult},
};

/// Curated dynamic-grid [`GridReplanner`](crate::GridReplanner) (D* Lite product name).
///
/// Implementation reuses [`super::lifelong_planning_astar::LifelongPlanningAStar`]
/// (`g`/`rhs` + priority queue). Cost model: per-cell `traversal_cost` on 4-connected
/// edges with Manhattan keys. Prefer for discrete cell/cost updates between replans.
pub struct DStarLite {
    replanner: LifelongPlanningAStar,
}

impl Default for DStarLite {
    fn default() -> Self {
        Self::new()
    }
}

impl DStarLite {
    /// Creates an uninitialized replanner; call [`GridReplanner::initialize`] before replan.
    #[must_use]
    pub fn new() -> Self {
        Self {
            replanner: LifelongPlanningAStar::new(),
        }
    }
}

impl GridReplanner for DStarLite {
    fn name(&self) -> &'static str {
        "d-star-lite"
    }

    fn initialize(&mut self, grid: &Grid, request: SearchRequest) -> SearchResult {
        self.replanner.initialize(grid, request)
    }

    fn update_cell(&mut self, point: Point, cell: crate::grid::Cell) {
        self.replanner.update_cell(point, cell)
    }

    fn update_cost(&mut self, point: Point, cost: usize) -> Result<(), GridEditError> {
        self.replanner.update_cost(point, cost)
    }

    fn replan(&mut self) -> SearchResult {
        self.replanner.replan()
    }
}
