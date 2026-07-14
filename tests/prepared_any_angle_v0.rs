#[path = "support/mod.rs"]
mod support;

use condor::{
    AnyAngleSearchRequest, Grid, Point, PreparedAnyAngleBenchmarkAdmission,
    PreparedAnyAngleGridBuildError, PreparedAnyAngleGridBuilder,
    any_angle::{
        exact_oracle_v0::{
            AnyAngleVisibilityGraphOracle, approximately_equal, sampling_segment_is_legal,
            segment_is_legal,
        },
        load_any_angle_baseline_corpus_v2, load_any_angle_correctness_pack,
    },
    grid::Cell,
    polygonal::Point2,
};

use support::{
    anya_oracle_parity::grid_from_mask,
    prepared_oracle_parity::{
        assert_prepared_matches_oracle_with, assert_prepared_matches_sampling_oracle_with,
        preprocess_grid,
    },
};

fn require_oracle_exhaustive_opt_in() {
    assert!(
        std::env::var_os("CONDOR_ORACLE_EXHAUSTIVE").is_some(),
        "set CONDOR_ORACLE_EXHAUSTIVE=1 before running expensive oracle differentials"
    );
}

#[test]
fn open_128_and_256_rejected_before_pair_enumeration() {
    let pack = load_any_angle_baseline_corpus_v2().expect("v2 corpus should load");
    for scenario_id in ["aa-v2-open-128", "aa-v2-open-256"] {
        let scenario = pack
            .scenarios
            .iter()
            .find(|scenario| scenario.scenario_id == scenario_id)
            .unwrap_or_else(|| panic!("missing scenario {scenario_id}"));
        let error = PreparedAnyAngleGridBuilder::new()
            .preprocess(&scenario.grid)
            .expect_err("large open scenario should be rejected at preflight");
        assert!(
            matches!(
                error,
                PreparedAnyAngleGridBuildError::NodeBudgetExceeded { .. }
                    | PreparedAnyAngleGridBuildError::DirectedEdgeBudgetExceeded { .. }
                    | PreparedAnyAngleGridBuildError::RetainedBytesBudgetExceeded { .. }
                    | PreparedAnyAngleGridBuildError::CsrIndexCapacityExceeded { .. }
            ),
            "unexpected rejection for {scenario_id}: {error}"
        );
    }
}

#[test]
fn default_benchmark_lane_defers_safe_but_heavy_open_64() {
    let pack = load_any_angle_baseline_corpus_v2().expect("v2 corpus should load");
    let builder = PreparedAnyAngleGridBuilder::new();
    let admission_for = |scenario_id: &str| {
        let scenario = pack
            .scenarios
            .iter()
            .find(|scenario| scenario.scenario_id == scenario_id)
            .unwrap_or_else(|| panic!("missing scenario {scenario_id}"));
        builder.default_benchmark_admission(&scenario.grid)
    };

    assert!(matches!(
        admission_for("aa-v2-open-32"),
        PreparedAnyAngleBenchmarkAdmission::Measure { .. }
    ));
    assert!(matches!(
        admission_for("aa-v2-open-64"),
        PreparedAnyAngleBenchmarkAdmission::DeferredHeavy { .. }
    ));
    assert!(matches!(
        admission_for("aa-v2-open-128"),
        PreparedAnyAngleBenchmarkAdmission::Unsupported { .. }
    ));
}

#[test]
fn correctness_pack_prepared_matches_oracle() {
    let pack = load_any_angle_correctness_pack().expect("correctness pack should load");
    for scenario in &pack.scenarios {
        let prepared = preprocess_grid(&scenario.grid);
        assert_prepared_matches_oracle_with(
            &prepared,
            &scenario.grid,
            scenario.request,
            &scenario.scenario_id,
        );
    }
}

#[test]
#[ignore = "resource-intensive V2 slice; run `just test-any-angle-prepared-v2 prepared_any_angle_v0::v2_direct_los_prepared_matches_oracle`"]
fn v2_direct_los_prepared_matches_oracle() {
    let pack = load_any_angle_baseline_corpus_v2().expect("v2 corpus should load");
    for scenario in pack
        .scenarios
        .iter()
        .filter(|scenario| scenario.slice == "v2-direct-los")
    {
        let prepared = preprocess_grid(&scenario.grid);
        assert_prepared_matches_oracle_with(
            &prepared,
            &scenario.grid,
            scenario.request,
            &scenario.scenario_id,
        );
    }
}

#[test]
#[ignore = "resource-intensive V2 slice; run `just test-any-angle-prepared-v2 prepared_any_angle_v0::v2_density_prepared_matches_oracle`"]
fn v2_density_prepared_matches_oracle() {
    let pack = load_any_angle_baseline_corpus_v2().expect("v2 corpus should load");
    for scenario in pack
        .scenarios
        .iter()
        .filter(|scenario| scenario.slice == "v2-density")
    {
        let prepared = preprocess_grid(&scenario.grid);
        assert_prepared_matches_oracle_with(
            &prepared,
            &scenario.grid,
            scenario.request,
            &scenario.scenario_id,
        );
    }
}

#[test]
#[ignore = "resource-intensive V2 slice; run `just test-any-angle-prepared-v2 prepared_any_angle_v0::v2_corridor_slalom_prepared_matches_oracle`"]
fn v2_corridor_slalom_prepared_matches_oracle() {
    let pack = load_any_angle_baseline_corpus_v2().expect("v2 corpus should load");
    for scenario in pack.scenarios.iter().filter(|scenario| {
        scenario.scenario_id == "aa-v2-corridor-slalom-48" || scenario.family == "aa-corridor"
    }) {
        let prepared = preprocess_grid(&scenario.grid);
        assert_prepared_matches_oracle_with(
            &prepared,
            &scenario.grid,
            scenario.request,
            &scenario.scenario_id,
        );
    }
}

#[test]
fn v2_no_path_prepared_matches_oracle() {
    let pack = load_any_angle_baseline_corpus_v2().expect("v2 corpus should load");
    for scenario in pack
        .scenarios
        .iter()
        .filter(|scenario| scenario.slice == "v2-no-path")
    {
        let prepared = preprocess_grid(&scenario.grid);
        assert_prepared_matches_oracle_with(
            &prepared,
            &scenario.grid,
            scenario.request,
            &scenario.scenario_id,
        );
    }
}

#[test]
fn correctness_pack_prepared_matches_sampling_oracle() {
    let pack = load_any_angle_correctness_pack().expect("correctness pack should load");
    for scenario in &pack.scenarios {
        let prepared = preprocess_grid(&scenario.grid);
        assert_prepared_matches_sampling_oracle_with(
            &prepared,
            &scenario.grid,
            scenario.request,
            &scenario.scenario_id,
        );
    }
}

#[test]
#[ignore = "resource-intensive V2 slice; run `just test-any-angle-prepared-v2 prepared_any_angle_v0::v2_direct_los_prepared_matches_sampling_oracle`"]
fn v2_direct_los_prepared_matches_sampling_oracle() {
    let pack = load_any_angle_baseline_corpus_v2().expect("v2 corpus should load");
    for scenario in pack
        .scenarios
        .iter()
        .filter(|scenario| scenario.slice == "v2-direct-los")
    {
        let prepared = preprocess_grid(&scenario.grid);
        assert_prepared_matches_sampling_oracle_with(
            &prepared,
            &scenario.grid,
            scenario.request,
            &scenario.scenario_id,
        );
    }
}

#[test]
#[ignore = "resource-intensive V2 slice; run `just test-any-angle-prepared-v2 prepared_any_angle_v0::v2_corner_stress_prepared_matches_oracle`"]
fn v2_corner_stress_prepared_matches_oracle() {
    let pack = load_any_angle_baseline_corpus_v2().expect("v2 corpus should load");
    for scenario in pack.scenarios.iter().filter(|scenario| {
        scenario.generator_kind.as_deref() == Some("checkerboard")
            || scenario.benchmark_reason.contains("corner")
    }) {
        let prepared = preprocess_grid(&scenario.grid);
        assert_prepared_matches_oracle_with(
            &prepared,
            &scenario.grid,
            scenario.request,
            &scenario.scenario_id,
        );
    }
}

#[test]
fn invalid_endpoints_preserve_oracle_errors() {
    let grid = Grid::new(4, 4).expect("grid");
    let cases = [
        (
            AnyAngleSearchRequest::new(Point2::new(-1.0, 0.0), Point2::new(2.0, 2.0)),
            "invalid start",
        ),
        (
            AnyAngleSearchRequest::new(Point2::new(0.0, 0.0), Point2::new(5.0, 0.0)),
            "invalid goal",
        ),
    ];
    let prepared = preprocess_grid(&grid);
    let oracle = AnyAngleVisibilityGraphOracle;
    for (request, label) in cases {
        let oracle_result = oracle.search(&grid, request);
        let prepared_result = prepared.search(request);
        assert_eq!(
            oracle_result.is_err(),
            prepared_result.is_err(),
            "{label} error parity"
        );
    }

    let mut blocked = Grid::new(4, 4).expect("grid");
    blocked
        .set_cell(Point::new(0, 0), Cell::Blocked)
        .expect("block");
    let request = AnyAngleSearchRequest::new(Point2::new(0.0, 0.0), Point2::new(3.0, 3.0));
    let prepared_blocked = preprocess_grid(&blocked);
    assert_eq!(
        oracle.search(&blocked, request).is_err(),
        prepared_blocked.search(request).is_err(),
        "blocked start should be invalid"
    );
}

#[test]
fn start_equals_goal_prepared_matches_oracle() {
    let pack = load_any_angle_correctness_pack().expect("correctness pack should load");
    for scenario in &pack.scenarios {
        let prepared = preprocess_grid(&scenario.grid);
        let request = AnyAngleSearchRequest::new(scenario.request.start, scenario.request.start);
        assert_prepared_matches_oracle_with(
            &prepared,
            &scenario.grid,
            request,
            &scenario.scenario_id,
        );
    }
}

#[test]
fn repeated_identical_queries_stable() {
    let pack = load_any_angle_correctness_pack().expect("correctness pack should load");
    let scenario = &pack.scenarios[0];
    let prepared = preprocess_grid(&scenario.grid);
    let first = prepared.search(scenario.request).expect("valid request");
    for _ in 0..8 {
        let result = prepared.search(scenario.request).expect("valid request");
        assert_eq!(first.is_found(), result.is_found());
        if result.is_found() {
            assert!(approximately_equal(
                first.path().expect("path").cost(),
                result.path().expect("path").cost(),
            ));
        }
    }
}

#[test]
fn mixed_batch_queries_match_oracle() {
    let grid = Grid::new(4, 4).expect("grid");
    let prepared = preprocess_grid(&grid);
    let requests = [
        AnyAngleSearchRequest::new(Point2::new(0.0, 0.0), Point2::new(4.0, 4.0)),
        AnyAngleSearchRequest::new(Point2::new(4.0, 4.0), Point2::new(0.0, 0.0)),
        AnyAngleSearchRequest::new(Point2::new(0.0, 4.0), Point2::new(4.0, 0.0)),
        AnyAngleSearchRequest::new(Point2::new(0.0, 0.0), Point2::new(4.0, 4.0)),
    ];
    for request in requests.iter().rev().chain(requests.iter()) {
        assert_prepared_matches_oracle_with(&prepared, &grid, *request, "mixed batch");
    }
}

#[test]
fn endpoint_overlay_does_not_contaminate_later_queries() {
    let pack = load_any_angle_correctness_pack().expect("correctness pack should load");
    let scenario = &pack.scenarios[0];
    let prepared = preprocess_grid(&scenario.grid);

    let nodes_before = prepared.nodes().to_vec();
    let diagnostics_before = prepared.build_diagnostics();
    let csr_bytes_before = prepared.build_diagnostics().retained_bytes;

    let _ = prepared
        .search_with_diagnostics(scenario.request)
        .0
        .expect("first query should succeed");
    let exotic = AnyAngleSearchRequest::new(Point2::new(0.0, 0.0), Point2::new(4.0, 4.0));
    let _ = prepared
        .search(exotic)
        .expect("exotic query should be valid");

    assert_eq!(prepared.nodes(), nodes_before.as_slice());
    assert_eq!(prepared.build_diagnostics(), diagnostics_before);
    assert_eq!(
        prepared.build_diagnostics().retained_bytes,
        csr_bytes_before
    );

    assert_prepared_matches_oracle_with(
        &prepared,
        &scenario.grid,
        scenario.request,
        "post-overlay contamination check",
    );
}

#[test]
#[ignore = "dense all-vertex graph growth evidence; run `just test-any-angle-prepared-growth`"]
fn graph_size_smoke_reports_dense_growth() {
    let open = Grid::new(32, 32).expect("grid");
    let open_prepared = preprocess_grid(&open);
    let open_diag = open_prepared.build_diagnostics();
    assert_eq!(open_diag.prepared_nodes, 33 * 33);
    assert!(open_diag.directed_edges > open_diag.prepared_nodes * 10);
    assert!(open_diag.visibility_checks > 500_000);
    assert!(open_diag.retained_bytes > 100_000);

    let v2 = load_any_angle_baseline_corpus_v2().expect("v2 corpus");
    let checker_scenario = v2
        .scenarios
        .iter()
        .find(|scenario| scenario.scenario_id == "aa-v2-checkerboard-32")
        .expect("checkerboard scenario");
    let checker_prepared = preprocess_grid(&checker_scenario.grid);
    let checker_diag = checker_prepared.build_diagnostics();
    assert_eq!(checker_diag.prepared_nodes, open_diag.prepared_nodes);
    assert!(checker_diag.visibility_checks == open_diag.visibility_checks);
    assert!(checker_diag.directed_edges < open_diag.directed_edges);
    assert!(checker_diag.retained_bytes > 50_000);

    eprintln!(
        "prepared-any-angle graph evidence: open_32x32 nodes={} directed_edges={} retained_bytes={} visibility_checks={}; checkerboard_32x32 directed_edges={} retained_bytes={}",
        open_diag.prepared_nodes,
        open_diag.directed_edges,
        open_diag.retained_bytes,
        open_diag.visibility_checks,
        checker_diag.directed_edges,
        checker_diag.retained_bytes,
    );
}

#[test]
#[ignore = "expensive exhaustive differential; run with CONDOR_ORACLE_EXHAUSTIVE=1 and --ignored"]
fn exhaustive_3x3_prepared_matches_oracle() {
    require_oracle_exhaustive_opt_in();
    for mask in 0u16..(1 << 9) {
        let grid = grid_from_mask(3, 3, u64::from(mask), 9);
        let prepared = preprocess_grid(&grid);
        for sy in 0..=3 {
            for sx in 0..=3 {
                for gy in 0..=3 {
                    for gx in 0..=3 {
                        let request = AnyAngleSearchRequest::new(
                            Point2::new(sx as f64, sy as f64),
                            Point2::new(gx as f64, gy as f64),
                        );
                        let oracle = AnyAngleVisibilityGraphOracle
                            .search(&grid, request)
                            .expect("oracle request should be valid");
                        let prepared_result = prepared
                            .search(request)
                            .expect("prepared request should be valid");
                        assert_eq!(
                            prepared_result.is_found(),
                            oracle.is_found(),
                            "mask={mask:09b} ({sx},{sy})->({gx},{gy})"
                        );
                        if oracle.is_found() {
                            assert!(approximately_equal(
                                prepared_result.path().expect("path").cost(),
                                oracle.path().expect("oracle path").cost(),
                            ));
                            for pair in prepared_result.path().expect("path").points().windows(2) {
                                assert!(segment_is_legal(&grid, pair[0], pair[1]));
                                assert!(sampling_segment_is_legal(&grid, pair[0], pair[1]));
                            }
                        }
                    }
                }
            }
        }
    }
}
