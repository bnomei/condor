//! Any-angle [`AnyAnglePathfinder`](crate::AnyAnglePathfinder) portfolio pick (`Anya`).
//!
//! No preprocess; each search is independent. v0 delegates to [`ThetaStar`](crate::ThetaStar) and
//! shares its Euclidean legality / no-corner-cut semantics without a separate movement model.
//!
//! Cost model: Euclidean segment length (identical to Theta*).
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

/// Portfolio any-angle pathfinder; v0 delegates to [`ThetaStar`](crate::ThetaStar).
///
/// Shares Theta* legality and Euclidean cost semantics without a separate movement model.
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
