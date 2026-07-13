#[path = "support/mod.rs"]
mod support;

use condor::{
    AnyAnglePathfinder, AnyAngleSearchRequest, Anya, Grid, LazyThetaStar, Point, ThetaStar,
    any_angle::{
        AnyAngleOracleLevel,
        exact_oracle_v0::{
            AnyAngleSamplingReferenceOracle, AnyAngleVisibilityGraphOracle, approximately_equal,
            extract_boundary_edges, sampling_segment_is_legal, segment_is_legal,
            validate_sampling_path,
        },
        load_any_angle_correctness_pack, validate_any_angle_correctness_pack_witnesses,
    },
    grid::Cell,
    polygonal::Point2,
};

use support::anya_oracle_parity::{
    assert_anya_matches_oracle, grid_from_mask, reflect_horizontal, rotate_quarter,
    translate_request,
};

fn require_oracle_exhaustive_opt_in() {
    assert!(
        std::env::var_os("CONDOR_ORACLE_EXHAUSTIVE").is_some(),
        "set CONDOR_ORACLE_EXHAUSTIVE=1 before running expensive oracle differentials"
    );
}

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
            for pair in path.points().windows(2) {
                assert!(
                    segment_is_legal(&scenario.grid, pair[0], pair[1]),
                    "{name} returned segment illegal under the independent kernel on {}",
                    scenario.scenario_id
                );
            }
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
fn capture_witness_validation_rejects_unreachable_witness_and_production_flag() {
    let corrupt = r#"
pack_id = "any-angle-correctness-pack-v0-alpha"
format_version = 1

[[scenarios]]
scenario_id = "aa-unreachable-metadata"
family = "aa-contract"
oracle_level = "reachability"
width = 3
height = 3
start = [0, 0]
goal = [2, 2]
expected_found = false
production_no_path = true
witness_path = [[0, 0], [2, 2]]
"#;
    let error = validate_any_angle_correctness_pack_witnesses(corrupt).unwrap_err();
    assert!(error.to_string().contains("witness_path"));

    let production_only = corrupt.replace("witness_path = [[0, 0], [2, 2]]\n", "");
    let error = validate_any_angle_correctness_pack_witnesses(&production_only).unwrap_err();
    assert!(error.to_string().contains("production_no_path"));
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
        assert!(validate_sampling_path(&scenario.grid, path.points()));
        for pair in path.points().windows(2) {
            assert!(segment_is_legal(&scenario.grid, pair[0], pair[1]));
        }
    }
}

#[test]
fn anya_correctness_pack_matches_oracle_reachability_and_legal_cost() {
    let pack = load_any_angle_correctness_pack().expect("correctness pack should load");
    let oracle = AnyAngleVisibilityGraphOracle;
    for scenario in &pack.scenarios {
        let oracle_result = oracle
            .search(&scenario.grid, scenario.request)
            .expect("valid request");
        let anya = AnyAnglePathfinder::search(&Anya, &scenario.grid, scenario.request)
            .expect("valid request");
        assert_eq!(
            anya.is_found(),
            oracle_result.is_found(),
            "reachability mismatch on {}",
            scenario.scenario_id
        );
        if !oracle_result.is_found() {
            continue;
        }
        let oracle_cost = oracle_result.path().expect("oracle path").cost();
        let path = anya.path().expect("anya path");
        for pair in path.points().windows(2) {
            assert!(
                segment_is_legal(&scenario.grid, pair[0], pair[1]),
                "illegal segment on {}",
                scenario.scenario_id
            );
        }
        assert!(
            path.cost() + 1e-9 >= oracle_cost,
            "anya cost {} below oracle {} on {}",
            path.cost(),
            oracle_cost,
            scenario.scenario_id
        );
    }
}

#[test]
fn anya_matches_oracle_exact_cost_on_correctness_fixtures() {
    let pack = load_any_angle_correctness_pack().expect("correctness pack should load");
    for scenario in &pack.scenarios {
        if matches!(scenario.oracle_level, AnyAngleOracleLevel::Reachability) {
            continue;
        }
        assert_anya_matches_oracle(&scenario.grid, scenario.request, &scenario.scenario_id);
    }
}

#[test]
#[ignore = "expensive exhaustive differential; run with CONDOR_ORACLE_EXHAUSTIVE=1 and --ignored"]
fn exhaustive_3x3_anya_matches_oracle() {
    require_oracle_exhaustive_opt_in();
    for mask in 0u16..(1 << 9) {
        let grid = grid_from_mask(3, 3, u64::from(mask), 9);
        for sy in 0..=3 {
            for sx in 0..=3 {
                for gy in 0..=3 {
                    for gx in 0..=3 {
                        let request = AnyAngleSearchRequest::new(
                            Point2::new(sx as f64, sy as f64),
                            Point2::new(gx as f64, gy as f64),
                        );
                        assert_anya_matches_oracle(
                            &grid,
                            request,
                            &format!("3x3 mask={mask:09b} ({sx},{sy})->({gx},{gy})"),
                        );
                    }
                }
            }
        }
    }
}

#[test]
#[ignore = "expensive stratified differential; run with CONDOR_ORACLE_EXHAUSTIVE=1 and --ignored"]
fn stratified_4x4_anya_matches_oracle() {
    require_oracle_exhaustive_opt_in();
    let endpoints = [
        (0, 0, 4, 4),
        (0, 4, 4, 0),
        (2, 0, 2, 4),
        (0, 2, 4, 2),
        (1, 1, 3, 3),
        (4, 0, 0, 4),
    ];
    for mask in (0u16..=u16::MAX).step_by(1024) {
        let grid = grid_from_mask(4, 4, u64::from(mask), 16);
        for (sx, sy, gx, gy) in endpoints {
            let request = AnyAngleSearchRequest::new(
                Point2::new(sx as f64, sy as f64),
                Point2::new(gx as f64, gy as f64),
            );
            assert_anya_matches_oracle(
                &grid,
                request,
                &format!("4x4 mask={mask:016b} ({sx},{sy})->({gx},{gy})"),
            );
        }
    }
}

#[test]
#[ignore = "expensive seeded differential; run with CONDOR_ORACLE_EXHAUSTIVE=1 and --ignored"]
fn seeded_differential_anya_matches_oracle() {
    require_oracle_exhaustive_opt_in();
    let sizes = [(5usize, 5usize), (8, 8), (12, 12), (16, 16)];
    let seeds = [11_u64, 29, 101, 503];
    for (width, height) in sizes {
        for seed in seeds {
            let mut grid = Grid::new(width, height).expect("grid");
            let mut state = seed;
            let cells = width * height;
            for cell in 0..cells {
                state = state.wrapping_mul(1_103_515_245).wrapping_add(12_345);
                if state % 4 == 0 {
                    let x = cell % width;
                    let y = cell / width;
                    grid.set_cell(Point::new(x, y), Cell::Blocked)
                        .expect("block");
                }
            }
            for sy in [0, height / 2, height] {
                for sx in [0, width / 2, width] {
                    for gy in [0, height / 2, height] {
                        for gx in [0, width / 2, width] {
                            let request = AnyAngleSearchRequest::new(
                                Point2::new(sx as f64, sy as f64),
                                Point2::new(gx as f64, gy as f64),
                            );
                            assert_anya_matches_oracle(
                                &grid,
                                request,
                                &format!("{width}x{height} seed={seed} ({sx},{sy})->({gx},{gy})"),
                            );
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn metamorphic_anya_matches_oracle_under_reflection_and_rotation() {
    let pack = load_any_angle_correctness_pack().expect("correctness pack should load");
    for scenario in &pack.scenarios {
        if !scenario.expected_found
            || matches!(scenario.oracle_level, AnyAngleOracleLevel::Reachability)
        {
            continue;
        }
        let reflected = reflect_horizontal(&scenario.grid);
        let request = scenario.request;
        let reflected_request = AnyAngleSearchRequest::new(
            Point2::new(reflected.width() as f64 - request.start.x, request.start.y),
            Point2::new(reflected.width() as f64 - request.goal.x, request.goal.y),
        );
        assert_anya_matches_oracle(
            &reflected,
            reflected_request,
            &format!("{}-reflect", scenario.scenario_id),
        );

        let rotated = rotate_quarter(&scenario.grid);
        let rotated_request = AnyAngleSearchRequest::new(
            Point2::new(request.start.y, request.start.x),
            Point2::new(request.goal.y, request.goal.x),
        );
        assert_anya_matches_oracle(
            &rotated,
            rotated_request,
            &format!("{}-rotate", scenario.scenario_id),
        );

        let swapped = AnyAngleSearchRequest::new(request.goal, request.start);
        assert_anya_matches_oracle(
            &scenario.grid,
            swapped,
            &format!("{}-swap", scenario.scenario_id),
        );
    }
}

#[test]
fn metamorphic_anya_matches_oracle_under_padded_translation() {
    let mut grid = Grid::new(8, 8).expect("grid");
    grid.set_cell(Point::new(3, 3), Cell::Blocked)
        .expect("block");
    let request = AnyAngleSearchRequest::new(Point2::new(1.0, 1.0), Point2::new(6.0, 6.0));
    let mut padded = Grid::new(12, 12).expect("padded");
    for y in 0..8 {
        for x in 0..8 {
            if grid.cell(Point::new(x, y)) == Some(Cell::Blocked) {
                padded
                    .set_cell(Point::new(x + 2, y + 2), Cell::Blocked)
                    .expect("block");
            }
        }
    }
    let translated = translate_request(request, 2.0, 2.0);
    assert_anya_matches_oracle(&padded, translated, "padded-translate");
}

trait AnyAnglePathfinderDyn {
    fn search(&self, grid: &Grid, request: AnyAngleSearchRequest) -> condor::AnyAngleSearchResult;
}

impl<T: AnyAnglePathfinder> AnyAnglePathfinderDyn for T {
    fn search(&self, grid: &Grid, request: AnyAngleSearchRequest) -> condor::AnyAngleSearchResult {
        AnyAnglePathfinder::search(self, grid, request)
    }
}
