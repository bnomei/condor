use condor::{
    AnyAnglePathfinder, AnyAngleSearchRequest, Anya, Grid, LazyThetaStar, Point, ThetaStar,
    any_angle::has_line_of_sight,
    any_angle::{
        AnyAngleOracleLevel,
        exact_oracle_v0::{
            AnyAngleDenseVertexOracle, AnyAngleVisibilityGraphOracle, approximately_equal,
            segment_is_legal, validate_path,
        },
        load_any_angle_correctness_pack,
    },
    grid::Cell,
    polygonal::Point2,
};

#[test]
fn correctness_pack_loads_with_oracle_validation() {
    let pack = load_any_angle_correctness_pack().expect("correctness pack should load");
    assert_eq!(pack.pack_id, "any-angle-correctness-pack-v0-alpha");
    assert_eq!(pack.scenarios.len(), 10);
}

#[test]
fn semantic_fixtures_match_oracle_expectations() {
    let pack = load_any_angle_correctness_pack().expect("correctness pack should load");
    let oracle = AnyAngleVisibilityGraphOracle;
    for scenario in &pack.scenarios {
        let result = oracle
            .search(&scenario.grid, scenario.request)
            .expect("fixture request should be valid");
        if scenario.scenario_id == "aa-disconnected" {
            let theta = AnyAnglePathfinder::search(&ThetaStar, &scenario.grid, scenario.request)
                .expect("valid request");
            assert!(
                !theta.is_found(),
                "Theta* should report no path for {}",
                scenario.scenario_id
            );
            continue;
        }
        assert_eq!(
            result.is_found(),
            scenario.expected_found,
            "reachability mismatch for {}",
            scenario.scenario_id
        );
        if scenario.expected_found {
            let cost = result.path().expect("path").cost();
            let expected = scenario
                .expected_cost
                .expect("expected cost should be present");
            assert!(
                approximately_equal(cost, expected),
                "cost mismatch for {}: oracle {cost}, expected {expected}",
                scenario.scenario_id
            );
            if matches!(scenario.oracle_level, AnyAngleOracleLevel::ExactPathAndCost) {
                let witness = scenario.witness_path.as_ref().expect("witness path");
                assert_eq!(result.path().expect("path").points(), witness.as_slice());
            }
        }
    }
}

#[test]
fn production_solvers_return_legal_paths_on_correctness_pack() {
    let pack = load_any_angle_correctness_pack().expect("correctness pack should load");
    for scenario in &pack.scenarios {
        if !scenario.expected_found {
            continue;
        }
        for (name, solver) in [
            ("theta-star", &ThetaStar as &dyn AnyAnglePathfinderDyn),
            (
                "lazy-theta-star",
                &LazyThetaStar as &dyn AnyAnglePathfinderDyn,
            ),
            ("anya", &Anya as &dyn AnyAnglePathfinderDyn),
        ] {
            let result = solver
                .search(&scenario.grid, scenario.request)
                .expect("valid request");
            if !result.is_found() {
                continue;
            }
            let path = result.path().expect("path");
            assert_eq!(path.points().first(), Some(&scenario.request.start));
            assert_eq!(path.points().last(), Some(&scenario.request.goal));
            for pair in path.points().windows(2) {
                assert!(
                    has_line_of_sight(&scenario.grid, pair[0], pair[1]),
                    "{name} returned illegal segment on {}",
                    scenario.scenario_id
                );
            }
        }
    }
}

#[test]
fn invalid_start_goal_and_start_equals_goal() {
    let grid = Grid::new(4, 4).expect("grid");
    let oracle = AnyAngleVisibilityGraphOracle;
    let invalid_start = oracle.search(
        &grid,
        AnyAngleSearchRequest::new(Point2::new(0.25, 0.0), Point2::new(3.0, 3.0)),
    );
    assert!(matches!(
        invalid_start,
        Err(condor::AnyAngleSearchError::InvalidStart { .. })
    ));

    let invalid_goal = oracle.search(
        &grid,
        AnyAngleSearchRequest::new(Point2::new(0.0, 0.0), Point2::new(3.25, 3.0)),
    );
    assert!(matches!(
        invalid_goal,
        Err(condor::AnyAngleSearchError::InvalidGoal { .. })
    ));

    let same = oracle
        .search(
            &grid,
            AnyAngleSearchRequest::new(Point2::new(2.0, 2.0), Point2::new(2.0, 2.0)),
        )
        .expect("valid");
    assert!(same.is_found());
    assert!(approximately_equal(same.path().expect("path").cost(), 0.0));
}

#[test]
fn exhaustive_3x3_masks_match_dense_reference() {
    let oracle = AnyAngleVisibilityGraphOracle;
    let dense = AnyAngleDenseVertexOracle;
    for mask in 0u16..(1 << 9) {
        let mut grid = Grid::new(3, 3).expect("grid");
        for y in 0..3 {
            for x in 0..3 {
                if mask & (1 << (y * 3 + x)) != 0 {
                    grid.set_cell(Point::new(x, y), Cell::Blocked)
                        .expect("block");
                }
            }
        }
        for sy in 0..=3 {
            for sx in 0..=3 {
                for gy in 0..=3 {
                    for gx in 0..=3 {
                        let request = AnyAngleSearchRequest::new(
                            Point2::new(sx as f64, sy as f64),
                            Point2::new(gx as f64, gy as f64),
                        );
                        let sparse = oracle.search(&grid, request).expect("valid");
                        let reference = dense.search(&grid, request).expect("valid");
                        assert_eq!(
                            sparse.is_found(),
                            reference.is_found(),
                            "reachability mismatch mask={mask:03b} ({sx},{sy})->({gx},{gy})"
                        );
                        if sparse.is_found() {
                            let left = sparse.path().expect("path").cost();
                            let right = reference.path().expect("path").cost();
                            assert!(
                                approximately_equal(left, right),
                                "cost mismatch mask={mask:03b}: sparse {left}, dense {right}"
                            );
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn seeded_adversarial_4x4_maps_match_dense_reference() {
    let seeds = [1_u64, 7, 42, 99, 2026];
    let oracle = AnyAngleVisibilityGraphOracle;
    let dense = AnyAngleDenseVertexOracle;
    for seed in seeds {
        let mut grid = Grid::new(4, 4).expect("grid");
        let mut state = seed;
        for cell in 0..16 {
            state = state.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            if state % 3 == 0 {
                let x = cell % 4;
                let y = cell / 4;
                grid.set_cell(Point::new(x, y), Cell::Blocked)
                    .expect("block");
            }
        }
        for sy in 0..=4 {
            for sx in 0..=4 {
                for gy in 0..=4 {
                    for gx in 0..=4 {
                        let request = AnyAngleSearchRequest::new(
                            Point2::new(sx as f64, sy as f64),
                            Point2::new(gx as f64, gy as f64),
                        );
                        let sparse = oracle.search(&grid, request).expect("valid");
                        let reference = dense.search(&grid, request).expect("valid");
                        assert_eq!(sparse.is_found(), reference.is_found());
                        if sparse.is_found() {
                            assert!(approximately_equal(
                                sparse.path().expect("path").cost(),
                                reference.path().expect("path").cost(),
                            ));
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn independent_validator_accepts_oracle_segments() {
    let pack = load_any_angle_correctness_pack().expect("correctness pack should load");
    let oracle = AnyAngleVisibilityGraphOracle;
    for scenario in &pack.scenarios {
        if !scenario.expected_found {
            continue;
        }
        let result = oracle
            .search(&scenario.grid, scenario.request)
            .expect("valid");
        let path = result.path().expect("path");
        assert!(validate_path(&scenario.grid, path.points()));
        for pair in path.points().windows(2) {
            assert!(segment_is_legal(&scenario.grid, pair[0], pair[1]));
        }
    }
}

trait AnyAnglePathfinderDyn {
    fn search(&self, grid: &Grid, request: AnyAngleSearchRequest) -> condor::AnyAngleSearchResult;
}

impl<T: AnyAnglePathfinder> AnyAnglePathfinderDyn for T {
    fn search(&self, grid: &Grid, request: AnyAngleSearchRequest) -> condor::AnyAngleSearchResult {
        AnyAnglePathfinder::search(self, grid, request)
    }
}
