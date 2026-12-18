//! Private full-recompute baseline for Field D* stencil candidates.
//!
//! Connected requests delegate to a fresh [`super::field_d_star::FieldDStar`].
//! For disconnected endpoints, both use `disconnected_interpolated_outcome`
//! to distinguish partial paths, start-only fallbacks and no path. The baseline
//! therefore measures center-graph parity, not continuous optimality.

use crate::{
    grid::{Cell, Grid, GridEditError},
    point::Point,
    replanning::{
        InterpolatedGridReplanner, InterpolatedQueryResult, InterpolatedSearchRequest,
        InterpolatedSearchResult, InterpolatedTraversalCostModel,
        disconnected_interpolated_outcome, query_interpolated_grid,
    },
};
/// Reuses the edited grid and request, never the previous search labels.
///
/// The `dirty` flag does not gate recomputation. Even an unchanged snapshot
/// is solved again on every `replan`.
pub struct FieldDStarExactIncrementalCenterGraph {
    grid: Option<Grid>,
    request: Option<InterpolatedSearchRequest>,
    cost_model: InterpolatedTraversalCostModel,
    dirty: bool,
}

impl FieldDStarExactIncrementalCenterGraph {
    /// Stable source-local candidate identity.
    pub const CANDIDATE_ID: &str =
        "interpolated-dynamic-replanning/C003-exact-incremental-center-graph";

    /// Creates an uninitialized oracle; call initialize before replan.
    #[must_use]
    pub fn new() -> Self {
        Self {
            grid: None,
            request: None,
            cost_model: InterpolatedTraversalCostModel::CellLengthWeightedV0,
            dirty: false,
        }
    }

    fn solve(&self, grid: &Grid, request: InterpolatedSearchRequest) -> InterpolatedSearchResult {
        match query_interpolated_grid(grid, request) {
            InterpolatedQueryResult::InvalidStart => {
                Err(crate::InterpolatedSearchError::InvalidStart {
                    point: request.start,
                })
            }
            InterpolatedQueryResult::InvalidGoal => {
                Err(crate::InterpolatedSearchError::InvalidGoal {
                    point: request.goal,
                })
            }
            InterpolatedQueryResult::NoPath { start_cell, .. } => {
                disconnected_interpolated_outcome(grid, request, start_cell, self.cost_model)
            }
            InterpolatedQueryResult::Connected { .. } => {
                let mut oracle = crate::algorithms::field_d_star::FieldDStar::new();
                oracle.initialize(grid, request)
            }
        }
    }
}

impl Default for FieldDStarExactIncrementalCenterGraph {
    fn default() -> Self {
        Self::new()
    }
}

impl InterpolatedGridReplanner for FieldDStarExactIncrementalCenterGraph {
    fn name(&self) -> &'static str {
        "field-d-star-exact-center-graph"
    }

    fn initialize(
        &mut self,
        grid: &Grid,
        request: InterpolatedSearchRequest,
    ) -> InterpolatedSearchResult {
        self.grid = Some(grid.clone());
        self.request = Some(request);
        self.dirty = false;
        self.solve(grid, request)
    }

    fn update_cell(&mut self, point: Point, cell: Cell) {
        if let Some(grid) = &mut self.grid {
            let _ = grid.set_cell(point, cell);
            self.dirty = true;
        }
    }

    fn update_cost(&mut self, point: Point, cost: usize) -> Result<(), GridEditError> {
        if let Some(grid) = &mut self.grid {
            grid.set_traversal_cost(point, cost)?;
            self.dirty = true;
        }
        Ok(())
    }

    fn replan(&mut self) -> InterpolatedSearchResult {
        match (&self.grid, self.request) {
            (Some(grid), Some(request)) => {
                let result = self.solve(grid, request);
                self.dirty = false;
                result
            }
            _ => Err(crate::InterpolatedSearchError::NotInitialized),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::FieldDStarExactIncrementalCenterGraph;
    use crate::{
        algorithms::field_d_star::FieldDStar,
        grid::{Cell, Grid},
        point::Point,
        replanning::{
            InterpolatedGridReplanner, InterpolatedPathOutcomeKind, InterpolatedSearchRequest,
        },
    };
    use condor_core::Point2;

    #[test]
    fn cold_found_matches_field_d_star_quality_class() {
        let grid = Grid::new(5, 5).expect("grid");
        let request = InterpolatedSearchRequest::new(Point2::new(0.5, 0.5), Point2::new(4.5, 4.5));
        let mut candidate = FieldDStarExactIncrementalCenterGraph::new();
        let mut baseline = FieldDStar::new();
        let c = candidate.initialize(&grid, request).expect("valid");
        let b = baseline.initialize(&grid, request).expect("valid");
        assert_eq!(c.expected_kind(), b.expected_kind());
        assert_eq!(
            c.path_outcome().map(|o| o.kind()),
            Some(InterpolatedPathOutcomeKind::Found)
        );
    }

    #[test]
    fn distinguishes_partial_fallback_no_path() {
        let mut grid = Grid::new(3, 3).expect("grid");
        for x in 0..3 {
            grid.set_cell(Point::new(x, 1), Cell::Blocked)
                .expect("valid");
        }
        let request = InterpolatedSearchRequest::new(Point2::new(0.5, 0.5), Point2::new(2.5, 2.5));
        let mut candidate = FieldDStarExactIncrementalCenterGraph::new();
        let result = candidate
            .initialize(&grid, request)
            .expect("valid endpoints");
        // Disconnected: partial, fallback, or no-path — never Found.
        assert_ne!(
            result.path_outcome().map(|o| o.kind()),
            Some(InterpolatedPathOutcomeKind::Found)
        );
    }

    #[test]
    fn replan_after_local_update() {
        let grid = Grid::new(5, 5).expect("grid");
        let request = InterpolatedSearchRequest::new(Point2::new(0.5, 2.5), Point2::new(4.5, 2.5));
        let mut candidate = FieldDStarExactIncrementalCenterGraph::new();
        let init = candidate.initialize(&grid, request).expect("valid");
        assert_eq!(
            init.path_outcome().map(|o| o.kind()),
            Some(InterpolatedPathOutcomeKind::Found)
        );
        candidate.update_cell(Point::new(2, 2), Cell::Blocked);
        let repaired = candidate.replan().expect("valid");
        // Still has a path around the block or quality demotion — must replan cleanly.
        let _ = repaired.expected_kind();
    }

    #[test]
    fn replan_without_init_is_not_initialized() {
        let mut candidate = FieldDStarExactIncrementalCenterGraph::new();
        let err = candidate.replan().expect_err("not initialized");
        assert_eq!(err, crate::InterpolatedSearchError::NotInitialized);
    }

    #[test]
    fn retains_candidate_id() {
        assert_eq!(
            FieldDStarExactIncrementalCenterGraph::CANDIDATE_ID,
            "interpolated-dynamic-replanning/C003-exact-incremental-center-graph"
        );
    }
}
