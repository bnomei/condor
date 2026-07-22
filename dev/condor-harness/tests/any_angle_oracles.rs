use condor_core::Point2;
use condor_grid::{AnyAnglePathfinder, AnyAngleSearchRequest, Grid, LazyThetaStar, ThetaStar};

#[path = "any_angle_oracles/anya_oracle_parity.rs"]
mod anya_oracle_parity;
#[path = "any_angle_oracles/baseline_harness.rs"]
mod baseline_harness;
#[path = "any_angle_oracles/exact_oracle.rs"]
mod exact_oracle;
#[path = "any_angle_oracles/prepared_oracle_parity.rs"]
mod prepared_oracle_parity;
#[path = "any_angle_oracles/prepared_parity.rs"]
mod prepared_parity;
#[path = "any_angle_oracles/story_any_angle_lab.rs"]
mod story_any_angle_lab;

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
