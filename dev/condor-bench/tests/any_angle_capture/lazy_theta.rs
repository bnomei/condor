use condor::{
    AnyAnglePathfinder, AnyAngleSearchRequest, Grid, LazyThetaStar, Point, Point2, ThetaStar,
};
use condor_bench::any_angle_packs::load_any_angle_hand_authored_benchmark;

const EPSILON: f64 = 1e-9;

#[test]
fn theta_star_matches_current_any_angle_scenarios() {
    assert_any_angle_scenarios("theta-star", ThetaStar);
}

#[test]
fn lazy_theta_star_matches_current_any_angle_scenarios() {
    assert_any_angle_scenarios("lazy-theta-star", LazyThetaStar);
}

#[test]
fn any_angle_descendants_report_no_path_for_blocked_grid() {
    assert_no_path("theta-star", ThetaStar);
    assert_no_path("lazy-theta-star", LazyThetaStar);
}

fn assert_any_angle_scenarios<P: AnyAnglePathfinder + Copy>(algorithm_name: &str, algorithm: P) {
    let pack =
        load_any_angle_hand_authored_benchmark().expect("any-angle benchmark pack should load");
    for scenario in &pack.scenarios {
        let result = algorithm
            .search(&scenario.grid, scenario.request)
            .expect("test request should be valid");
        assert!(
            result.is_found(),
            "{algorithm_name} should find scenario '{}'",
            scenario.scenario_id
        );

        let path = result
            .path()
            .unwrap_or_else(|| panic!("{algorithm_name} should return a path"));
        assert_eq!(
            path.points().first(),
            Some(&scenario.request.start),
            "{algorithm_name} path should start at the request start for '{}'",
            scenario.scenario_id
        );
        assert_eq!(
            path.points().last(),
            Some(&scenario.request.goal),
            "{algorithm_name} path should end at the request goal for '{}'",
            scenario.scenario_id
        );

        for pair in path.points().windows(2) {
            assert!(
                condor::any_angle::has_line_of_sight(&scenario.grid, pair[0], pair[1]),
                "{algorithm_name} path should keep line of sight for '{}'",
                scenario.scenario_id
            );
        }

        if scenario.scenario_id == "any-angle-open-10x10" {
            let expected_cost = 9.0 * 2.0f64.sqrt();
            let actual_cost = result
                .path()
                .map(|path| path.cost())
                .unwrap_or_else(|| panic!("{algorithm_name} should report a path cost"));
            assert!(
                (actual_cost - expected_cost).abs() <= EPSILON,
                "{algorithm_name} should preserve exact cost for '{}': expected {expected_cost}, got {actual_cost}",
                scenario.scenario_id
            );
        }
    }
}

fn assert_no_path<P: AnyAnglePathfinder + Copy>(algorithm_name: &str, algorithm: P) {
    let mut grid = Grid::new(2, 2).expect("grid dimensions are valid");
    for x in 0..2 {
        for y in 0..2 {
            grid.set_cell(Point::new(x, y), condor::Cell::Blocked)
                .expect("cell should be in bounds");
        }
    }

    let request = AnyAngleSearchRequest::new(Point2::new(0.0, 0.0), Point2::new(2.0, 2.0));
    let result = algorithm
        .search(&grid, request)
        .expect("test request should be valid");
    assert!(
        !result.is_found(),
        "{algorithm_name} should report no path for a fully blocked grid"
    );
    assert!(
        result.path().is_none(),
        "{algorithm_name} should not return a path for a fully blocked grid"
    );
    assert_eq!(
        result.path().map(|path| path.cost()),
        None,
        "{algorithm_name} should not report a path cost for a fully blocked grid"
    );
}
