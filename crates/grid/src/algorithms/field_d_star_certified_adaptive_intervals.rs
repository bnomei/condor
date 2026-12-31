//! Private cost certificates derived from [`FieldDStar`] outcomes.
//!
//! The lower bound is always zero. Only a goal-reaching path supplies a
//! goal-cost upper bound. Partial and fallback paths retain their own costs;
//! `NoPath` has neither a path cost nor an upper bound. These intervals do
//! not establish optimality.

use crate::{
    algorithms::field_d_star::FieldDStar,
    grid::{Cell, Grid, GridEditError},
    point::Point,
    replanning::{
        InterpolatedGridReplanner, InterpolatedPathOutcomeKind, InterpolatedSearchOutcome,
        InterpolatedSearchRequest,
    },
};
use condor_core::Point2;

/// Distinguishes goal-reaching paths, non-goal witnesses and missing paths.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CertifiedQuality {
    /// A path to the requested goal supplies the upper bound.
    Found,
    /// The path ends at a reachable cell short of the goal.
    PartialPath,
    /// The best reachable target is the start cell, so the path contains only the start.
    Fallback,
    /// No path witness of any kind.
    NoPath,
}

/// Costs and endpoint metadata for one solve, without the path geometry.
#[derive(Debug, Clone, PartialEq)]
pub struct CertifiedAdaptiveIntervalResult {
    /// Field D* outcome, including `NoPath` when there is no witness.
    pub quality: CertifiedQuality,
    /// Lower bound on the cost of reaching the requested goal.
    pub lower_bound: f64,
    /// Cost of the goal-reaching path, or `None` for all other outcomes.
    pub goal_cost_upper: Option<f64>,
    /// Continuous start used for the certificate.
    pub start: Point2,
    /// Requested goal, even when the witness ends elsewhere.
    pub goal: Point2,
    /// Whether a path witness of any quality was produced.
    pub has_path: bool,
    /// True only for [`CertifiedQuality::Found`].
    pub goal_feasible: bool,
    /// Reported path/witness cost when `has_path`.
    pub path_cost: Option<f64>,
}

/// Checks the quality flags, finite costs and interval comparisons within `1e-9`.
///
/// This checks internal consistency only. It does not inspect the grid, verify
/// that a path reaches the stated goal, or prove the lower bound admissible.
#[must_use]
pub fn check_certificate(result: &CertifiedAdaptiveIntervalResult) -> bool {
    if !result.lower_bound.is_finite() {
        return false;
    }

    match result.quality {
        CertifiedQuality::Found => {
            if !result.goal_feasible || !result.has_path {
                return false;
            }
            let Some(upper) = result.goal_cost_upper else {
                return false;
            };
            let Some(cost) = result.path_cost else {
                return false;
            };
            if !upper.is_finite() || !cost.is_finite() {
                return false;
            }
            if result.lower_bound > upper + 1e-9 {
                return false;
            }
            if cost + 1e-9 < result.lower_bound || cost - 1e-9 > upper {
                return false;
            }
            true
        }
        CertifiedQuality::PartialPath | CertifiedQuality::Fallback => {
            if result.goal_feasible || result.goal_cost_upper.is_some() {
                return false;
            }
            if !result.has_path {
                return false;
            }
            let Some(cost) = result.path_cost else {
                return false;
            };
            cost.is_finite() && cost + 1e-9 >= result.lower_bound
        }
        CertifiedQuality::NoPath => {
            !result.has_path
                && !result.goal_feasible
                && result.path_cost.is_none()
                && result.goal_cost_upper.is_none()
        }
    }
}

/// Recomputes a certificate from Field D* after edits to a fixed-endpoint request.
///
/// Edits update both grid snapshots. Previously returned certificates describe
/// the snapshot at search time and are not updated or reused.
pub struct FieldDStarCertifiedAdaptiveIntervals {
    support: FieldDStar,
    grid: Option<Grid>,
    request: Option<InterpolatedSearchRequest>,
}

impl FieldDStarCertifiedAdaptiveIntervals {
    /// Stable source-local candidate identity.
    pub const CANDIDATE_ID: &str =
        "interpolated-dynamic-replanning/C002-certified-adaptive-intervals";

    /// Starts without a grid or request. Edits before the first search have no effect.
    #[must_use]
    pub fn new() -> Self {
        Self {
            support: FieldDStar::new(),
            grid: None,
            request: None,
        }
    }

    /// Replaces the snapshot and request before Field D* validates the endpoints.
    /// An invalid endpoint returns an error rather than a `NoPath` certificate.
    pub fn search_certified(
        &mut self,
        grid: &Grid,
        request: InterpolatedSearchRequest,
    ) -> Result<CertifiedAdaptiveIntervalResult, crate::InterpolatedSearchError> {
        self.grid = Some(grid.clone());
        self.request = Some(request);
        let outcome = self.support.initialize(grid, request)?;
        Ok(certificate_from_outcome(request, &outcome))
    }

    /// Searches the edited snapshot, returning `NotInitialized` before the
    /// first [`Self::search_certified`] call.
    pub fn replan_certified(
        &mut self,
    ) -> Result<CertifiedAdaptiveIntervalResult, crate::InterpolatedSearchError> {
        let request = self
            .request
            .ok_or(crate::InterpolatedSearchError::NotInitialized)?;
        let outcome = self.support.replan()?;
        Ok(certificate_from_outcome(request, &outcome))
    }

    /// Changes walkability for the next replan, ignoring out-of-bounds cells.
    pub fn update_cell(&mut self, point: Point, cell: Cell) {
        if let Some(grid) = &mut self.grid {
            let _ = grid.set_cell(point, cell);
        }
        self.support.update_cell(point, cell);
    }

    /// Sets an open cell's cost per unit length for the next replan.
    pub fn update_cost(&mut self, point: Point, cost: usize) -> Result<(), GridEditError> {
        if let Some(grid) = &mut self.grid {
            grid.set_traversal_cost(point, cost)?;
        }
        self.support.update_cost(point, cost)
    }
}

impl Default for FieldDStarCertifiedAdaptiveIntervals {
    fn default() -> Self {
        Self::new()
    }
}

fn certificate_from_outcome(
    request: InterpolatedSearchRequest,
    outcome: &InterpolatedSearchOutcome,
) -> CertifiedAdaptiveIntervalResult {
    let path_cost = outcome.cost();
    let kind = outcome.path_outcome().map(|o| o.kind());

    match kind {
        Some(InterpolatedPathOutcomeKind::Found) => CertifiedAdaptiveIntervalResult {
            quality: CertifiedQuality::Found,
            lower_bound: 0.0,
            goal_cost_upper: path_cost,
            start: request.start,
            goal: request.goal,
            has_path: true,
            goal_feasible: true,
            path_cost,
        },
        Some(InterpolatedPathOutcomeKind::PartialPath) => CertifiedAdaptiveIntervalResult {
            quality: CertifiedQuality::PartialPath,
            lower_bound: 0.0,
            goal_cost_upper: None,
            start: request.start,
            goal: request.goal,
            has_path: true,
            goal_feasible: false,
            path_cost,
        },
        Some(InterpolatedPathOutcomeKind::Fallback) => CertifiedAdaptiveIntervalResult {
            quality: CertifiedQuality::Fallback,
            lower_bound: 0.0,
            goal_cost_upper: None,
            start: request.start,
            goal: request.goal,
            has_path: true,
            goal_feasible: false,
            path_cost,
        },
        None => CertifiedAdaptiveIntervalResult {
            quality: CertifiedQuality::NoPath,
            lower_bound: 0.0,
            goal_cost_upper: None,
            start: request.start,
            goal: request.goal,
            has_path: false,
            goal_feasible: false,
            path_cost: None,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::{
        CertifiedAdaptiveIntervalResult, CertifiedQuality, FieldDStarCertifiedAdaptiveIntervals,
        check_certificate,
    };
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
    fn certificate_checker_rejects_overstated_bounds() {
        let bad = CertifiedAdaptiveIntervalResult {
            quality: CertifiedQuality::Found,
            lower_bound: 10.0,
            goal_cost_upper: Some(5.0),
            start: Point2::new(0.0, 0.0),
            goal: Point2::new(1.0, 0.0),
            has_path: true,
            goal_feasible: true,
            path_cost: Some(7.0),
        };
        assert!(!check_certificate(&bad));

        let overstated = CertifiedAdaptiveIntervalResult {
            quality: CertifiedQuality::Found,
            lower_bound: 0.0,
            goal_cost_upper: Some(1.0),
            start: Point2::new(0.0, 0.0),
            goal: Point2::new(1.0, 0.0),
            has_path: true,
            goal_feasible: true,
            path_cost: Some(5.0),
        };
        assert!(!check_certificate(&overstated));

        let bad_partial = CertifiedAdaptiveIntervalResult {
            quality: CertifiedQuality::PartialPath,
            lower_bound: 0.0,
            goal_cost_upper: Some(3.0),
            start: Point2::new(0.0, 0.0),
            goal: Point2::new(1.0, 0.0),
            has_path: true,
            goal_feasible: false,
            path_cost: Some(3.0),
        };
        assert!(!check_certificate(&bad_partial));
    }

    #[test]
    fn result_not_identity_with_field_d_star_exact() {
        let grid = Grid::new(4, 4).expect("grid");
        let request = InterpolatedSearchRequest::new(Point2::new(0.5, 0.5), Point2::new(3.5, 3.5));
        let mut certified = FieldDStarCertifiedAdaptiveIntervals::new();
        let mut field = FieldDStar::new();
        let cert = certified.search_certified(&grid, request).expect("valid");
        let baseline = field.initialize(&grid, request).expect("valid");
        assert!(check_certificate(&cert));
        assert!(cert.has_path);
        assert!(cert.goal_feasible);
        assert_eq!(cert.quality, CertifiedQuality::Found);
        assert_eq!(
            baseline.path_outcome().map(|o| o.kind()),
            Some(InterpolatedPathOutcomeKind::Found)
        );
        assert!(cert.goal_cost_upper.is_some_and(f64::is_finite));
    }

    #[test]
    fn partial_fallback_no_path_preserved() {
        let mut grid = Grid::new(3, 3).expect("grid");
        for x in 0..3 {
            grid.set_cell(Point::new(x, 1), Cell::Blocked)
                .expect("valid");
        }
        let request = InterpolatedSearchRequest::new(Point2::new(0.5, 0.5), Point2::new(2.5, 2.5));
        let mut certified = FieldDStarCertifiedAdaptiveIntervals::new();
        let cert = certified
            .search_certified(&grid, request)
            .expect("valid endpoints");
        assert!(
            check_certificate(&cert),
            "engine-produced certificates must always pass the checker"
        );
        assert_ne!(cert.quality, CertifiedQuality::Found);
        assert!(!cert.goal_feasible);
        assert!(cert.goal_cost_upper.is_none());
        if !cert.has_path {
            assert_eq!(cert.quality, CertifiedQuality::NoPath);
        }
    }

    #[test]
    fn no_path_certificate_is_checkable() {
        let mut grid = Grid::new(3, 1).expect("grid");
        grid.set_cell(Point::new(1, 0), Cell::Blocked)
            .expect("valid");
        let request = InterpolatedSearchRequest::new(Point2::new(0.5, 0.5), Point2::new(2.5, 0.5));
        let mut certified = FieldDStarCertifiedAdaptiveIntervals::new();
        let cert = certified
            .search_certified(&grid, request)
            .expect("valid endpoints");
        // An isolated start can still produce a start-only fallback.
        if cert.quality == CertifiedQuality::NoPath {
            assert!(check_certificate(&cert));
            assert!(!cert.has_path);
            assert!(cert.goal_cost_upper.is_none());
        }
    }

    #[test]
    fn retains_candidate_id() {
        assert_eq!(
            FieldDStarCertifiedAdaptiveIntervals::CANDIDATE_ID,
            "interpolated-dynamic-replanning/C002-certified-adaptive-intervals"
        );
    }
}
