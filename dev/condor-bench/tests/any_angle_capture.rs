use condor_core::Point2;
use condor_grid::{AnyAnglePathfinder, AnyAngleSearchRequest, Grid, ThetaStar};

#[test]
fn mature_any_angle_solver_returns_a_direct_cost() {
    let grid = Grid::new(3, 3).expect("small grid is valid");
    let result = ThetaStar
        .search(
            &grid,
            AnyAngleSearchRequest::new(Point2::new(0.0, 0.0), Point2::new(3.0, 3.0)),
        )
        .expect("open vertices are valid");

    assert!(result.is_found());
    assert!((result.path().expect("result is found").cost() - 18.0_f64.sqrt()).abs() < 1e-9);
}
