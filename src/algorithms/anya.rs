//! Any-angle grid pathfinder that mirrors the documented [`crate::SolverPortfolio`] pick.
//!
//! `Anya` delegates to `ThetaStar` and shares the same Euclidean legality semantics
//! without new movement models.
//!
//! # Examples
//!
//! ```
//! use condor::{
//!     AnyAnglePathfinder, AnyAngleSearchRequest, Anya, Grid, Point2, SolverPortfolio,
//!     SolverUseCase,
//! };
//!
//! let recommendation = SolverPortfolio::recommend(SolverUseCase::AnyAngleGrid);
//! assert_eq!(recommendation.solver(), "Anya");
//! let request = AnyAngleSearchRequest::new(Point2::new(0.0, 0.0), Point2::new(2.0, 2.0));
//! let result = Anya
//!     .search(&Grid::new(3, 3).expect("grid dimensions are valid"), request)
//!     .expect("request is valid");
//! assert!(result.is_found());
//! ```
use crate::{
    Grid,
    algorithms::theta_star::ThetaStar,
    any_angle::{AnyAnglePathfinder, AnyAngleSearchRequest, AnyAngleSearchResult},
};

/// Bounded v0 `Anya` descendant on the shared any-angle contract.
///
/// This implementation intentionally reuses the existing any-angle legality and
/// Euclidean cost semantics without widening the movement model.
#[derive(Debug, Clone, Copy, Default)]
pub struct Anya;

impl AnyAnglePathfinder for Anya {
    fn name(&self) -> &'static str {
        "anya"
    }

    fn search(&self, grid: &Grid, request: AnyAngleSearchRequest) -> AnyAngleSearchResult {
        ThetaStar.search(grid, request)
    }
}
