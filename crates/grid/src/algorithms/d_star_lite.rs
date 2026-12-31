//! D* Lite replanning for changing walkability and traversal costs.
//!
//! [`DStarLite`] delegates to forward [`LifelongPlanningAStar`]. Both endpoints
//! stay fixed between calls to [`GridReplanner::initialize`]; moving the start
//! or goal requires a new search. For fractional endpoints and moving goals,
//! see [`super::field_d_star::FieldDStar`].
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

/// Repairs a four-connected path on an owned grid snapshot.
///
/// Each step charges the destination cell's traversal cost. Edits refresh
/// local lookahead costs. [`GridReplanner::replan`] resumes the LPA* queue
/// with Manhattan keys and retries from scratch if repair returns `NoPath`.
/// The precision limits and iteration cap of [`LifelongPlanningAStar`] apply;
/// the request budget is not used.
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
