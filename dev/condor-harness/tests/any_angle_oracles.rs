//! Any-angle **oracle** and promotion-corpus differentials (conformance lane).
//!
//! Opt-in exactness evidence against the independent corner-visibility oracle:
//! Theta*/Lazy Theta*/Anya parity, prepared any-angle graph parity, and the
//! baseline promotion corpus. Not a Criterion capture or report-writer target;
//! heavy oracle cases stay behind `just test-oracle` / named filters.

use condor_core::Point2;
use condor_grid::{AnyAnglePathfinder, AnyAngleSearchRequest, Grid, LazyThetaStar, ThetaStar};

#[path = "any_angle_oracles/anya_oracle_parity.rs"]
mod anya_oracle_parity;
#[path = "any_angle_oracles/exact_oracle.rs"]
mod exact_oracle;
#[path = "any_angle_oracles/prepared_oracle_parity.rs"]
mod prepared_oracle_parity;
#[path = "any_angle_oracles/prepared_parity.rs"]
mod prepared_parity;
#[path = "any_angle/promotion_corpus.rs"]
mod promotion_corpus;

#[test]
fn mature_any_angle_solvers_agree_on_an_open_grid() {
    let grid = Grid::new(3, 3).expect("small grid is valid");
    let request = AnyAngleSearchRequest::new(Point2::new(0.0, 0.0), Point2::new(3.0, 3.0));

    let theta = ThetaStar
        .search(&grid, request)
        .expect("open vertices are valid");
    let lazy = LazyThetaStar
        .search(&grid, request)
        .expect("open vertices are valid");

    assert!(theta.is_found());
    assert!(lazy.is_found());
    let theta_cost = theta.path().expect("result is found").cost();
    let lazy_cost = lazy.path().expect("result is found").cost();
    assert!((theta_cost - lazy_cost).abs() < 1e-9);
}
