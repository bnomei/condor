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
