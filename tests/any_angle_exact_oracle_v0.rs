use condor::{
    AnyAnglePathfinder, AnyAngleSearchRequest, Anya, Grid, LazyThetaStar, Point, ThetaStar,
    any_angle::{
        AnyAngleOracleLevel,
        exact_oracle_v0::{
            AnyAngleSamplingReferenceOracle, AnyAngleVisibilityGraphOracle, approximately_equal,
            extract_boundary_edges, sampling_segment_is_legal, segment_is_legal, validate_path,
        },
        load_any_angle_correctness_pack, validate_any_angle_correctness_pack_witnesses,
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
fn production_no_path_scenarios_reject_theta_star() {
    let pack = load_any_angle_correctness_pack().expect("correctness pack should load");
    for scenario in &pack.scenarios {
        if !scenario.expected_found || !scenario.production_no_path {
            continue;
        }
        let result = AnyAnglePathfinder::search(&ThetaStar, &scenario.grid, scenario.request)
            .expect("valid request");
        assert!(
            !result.is_found(),
            "Theta* should not find a path on {}",
            scenario.scenario_id
        );
    }
}

#[test]
fn production_solvers_find_legal_paths_at_oracle_cost_or_longer() {
    let pack = load_any_angle_correctness_pack().expect("correctness pack should load");
    let oracle = AnyAngleVisibilityGraphOracle;
    for scenario in &pack.scenarios {
        if !scenario.expected_found || scenario.production_no_path {
            continue;
        }
        let oracle_result = oracle
            .search(&scenario.grid, scenario.request)
            .expect("valid request");
        let oracle_cost = oracle_result.path().expect("oracle path").cost();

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
            assert!(
                result.is_found(),
                "{name} must find a path on {}",
                scenario.scenario_id
            );
            let path = result.path().expect("path");
            assert_eq!(path.points().first(), Some(&scenario.request.start));
            assert_eq!(path.points().last(), Some(&scenario.request.goal));
            let cost = path.cost();
            assert!(
                cost + 1e-9 >= oracle_cost || approximately_equal(cost, oracle_cost),
                "{name} cost {cost} is shorter than oracle {oracle_cost} on {}",
                scenario.scenario_id
            );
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

    let near_integer = oracle
        .search(
            &grid,
            AnyAngleSearchRequest::new(
                Point2::new(2.0000000001, 2.0),
                Point2::new(3.9999999999, 3.0),
            ),
        )
        .expect("canonical near-integer endpoints should be valid");
    assert!(near_integer.is_found());

    for solver in [&ThetaStar as &dyn AnyAnglePathfinderDyn, &LazyThetaStar] {
        let same_vertex = solver
            .search(
                &grid,
                AnyAngleSearchRequest::new(
                    Point2::new(2.0000000001, 2.0),
                    Point2::new(2.0, 2.0000000001),
                ),
            )
            .expect("near-integer endpoints should canonicalize");
        assert!(same_vertex.is_found());
        assert!(approximately_equal(
            same_vertex.path().expect("path").cost(),
            0.0
        ));

        let detour = solver
            .search(
                &grid,
                AnyAngleSearchRequest::new(
                    Point2::new(2.0000000001, 2.0),
                    Point2::new(3.9999999999, 3.9999999999),
                ),
            )
            .expect("near-integer endpoints should canonicalize");
        let points = detour.path().expect("path").points();
        assert_eq!(points.first(), Some(&Point2::new(2.0, 2.0)));
        assert_eq!(points.last(), Some(&Point2::new(4.0, 4.0)));
    }
}

#[test]
fn perimeter_blocked_cells_emit_world_boundary_edges() {
    let mut grid = Grid::new(3, 3).expect("grid");
    grid.set_cell(Point::new(0, 0), Cell::Blocked)
        .expect("block");
    grid.set_cell(Point::new(2, 2), Cell::Blocked)
        .expect("block");

    let edges = extract_boundary_edges(&grid);
    assert!(edges.iter().any(|edge| {
        approximately_equal(edge.start.x, 0.0)
            && approximately_equal(edge.start.y, 0.0)
            && approximately_equal(edge.end.x, 1.0)
            && approximately_equal(edge.end.y, 0.0)
    }));
    assert!(edges.iter().any(|edge| {
        approximately_equal(edge.start.x, 0.0)
            && approximately_equal(edge.start.y, 0.0)
            && approximately_equal(edge.end.x, 0.0)
            && approximately_equal(edge.end.y, 1.0)
    }));
}

#[test]
fn capture_witness_validation_rejects_illegal_manifest_witness() {
    let corrupt = r#"
pack_id = "any-angle-correctness-pack-v0-alpha"
format_version = 1

[[scenarios]]
scenario_id = "aa-corrupt-witness"
family = "aa-open"
oracle_level = "exact-cost"
width = 3
height = 3
start = [0, 0]
goal = [2, 2]
expected_found = true
expected_cost = 2.82842712474619010
witness_path = [[0, 0], [1, 1], [2, 2]]
blocked_cells = [[1, 1]]
"#;
    let error = validate_any_angle_correctness_pack_witnesses(corrupt).unwrap_err();
    assert!(error.to_string().contains("witness_path/legality"));
}

#[test]
fn exhaustive_3x3_segment_legality_matches_sampling_reference() {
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
                        let start = Point2::new(sx as f64, sy as f64);
                        let end = Point2::new(gx as f64, gy as f64);
                        let kernel = segment_is_legal(&grid, start, end);
                        let sampling = sampling_segment_is_legal(&grid, start, end);
                        assert_eq!(
                            kernel, sampling,
                            "legality mismatch mask={mask:09b} ({sx},{sy})->({gx},{gy})"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn exhaustive_2x2_oracle_matches_sampling_reference() {
    let oracle = AnyAngleVisibilityGraphOracle;
    let reference = AnyAngleSamplingReferenceOracle;
    for mask in 0u16..(1 << 4) {
        let mut grid = Grid::new(2, 2).expect("grid");
        for y in 0..2 {
            for x in 0..2 {
                if mask & (1 << (y * 2 + x)) != 0 {
                    grid.set_cell(Point::new(x, y), Cell::Blocked)
                        .expect("block");
                }
            }
        }
        for sy in 0..=2 {
            for sx in 0..=2 {
                for gy in 0..=2 {
                    for gx in 0..=2 {
                        let request = AnyAngleSearchRequest::new(
                            Point2::new(sx as f64, sy as f64),
                            Point2::new(gx as f64, gy as f64),
                        );
                        let sparse = oracle.search(&grid, request).expect("valid");
                        let sampled = reference.search(&grid, request).expect("valid");
                        assert_eq!(
                            sparse.is_found(),
                            sampled.is_found(),
                            "reachability mismatch mask={mask:04b} ({sx},{sy})->({gx},{gy})"
                        );
                        if sparse.is_found() {
                            let left = sparse.path().expect("path").cost();
                            let right = sampled.path().expect("path").cost();
                            assert!(
                                approximately_equal(left, right),
                                "cost mismatch mask={mask:04b}: oracle {left}, sampling {right}"
                            );
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn seeded_adversarial_4x4_oracle_matches_sampling_reference() {
    let seeds = [7_u64, 42];
    let oracle = AnyAngleVisibilityGraphOracle;
    let reference = AnyAngleSamplingReferenceOracle;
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
                        let sampled = reference.search(&grid, request).expect("valid");
                        assert_eq!(sparse.is_found(), sampled.is_found());
                        if sparse.is_found() {
                            assert!(approximately_equal(
                                sparse.path().expect("path").cost(),
                                sampled.path().expect("path").cost(),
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
