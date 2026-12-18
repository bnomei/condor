use std::collections::BTreeMap;

use condor::{ChannelSearch, NavmeshPathfinder, PreparedNavmeshBuilder, TAStar, TRAStarBuilder};
use condor_bench::{
    benchmark_report_support, capture_benchmark_report,
    navmesh::{NavmeshBenchmarkScenario, load_navmesh_benchmark_pack},
};

const EPSILON: f64 = 1e-9;

#[test]
fn capture_selection_supports_channel_search_for_navmesh() {
    let inferred =
        capture_benchmark_report::capture_selection_from_args(&["channel-search".to_string()])
            .expect("channel-search should infer the navmesh pack");
    assert_eq!(
        inferred.pack_kind,
        capture_benchmark_report::PackKind::Navmesh
    );
    assert_eq!(
        inferred.algorithm,
        capture_benchmark_report::AlgorithmKind::ChannelSearch
    );

    let explicit = capture_benchmark_report::capture_selection_from_args(&[
        "navmesh".to_string(),
        "channel-search".to_string(),
    ])
    .expect("channel-search should be valid for the navmesh pack");
    assert_eq!(
        explicit.pack_kind,
        capture_benchmark_report::PackKind::Navmesh
    );
    assert_eq!(
        explicit.algorithm,
        capture_benchmark_report::AlgorithmKind::ChannelSearch
    );
}

#[test]
fn capture_selection_supports_ta_star_for_navmesh() {
    let inferred = capture_benchmark_report::capture_selection_from_args(&["ta-star".to_string()])
        .expect("ta-star should infer the navmesh pack");
    assert_eq!(
        inferred.pack_kind,
        capture_benchmark_report::PackKind::Navmesh
    );
    assert_eq!(
        inferred.algorithm,
        capture_benchmark_report::AlgorithmKind::TAStar
    );

    let explicit = capture_benchmark_report::capture_selection_from_args(&[
        "navmesh".to_string(),
        "ta-star".to_string(),
    ])
    .expect("ta-star should be valid for the navmesh pack");
    assert_eq!(
        explicit.pack_kind,
        capture_benchmark_report::PackKind::Navmesh
    );
    assert_eq!(
        explicit.algorithm,
        capture_benchmark_report::AlgorithmKind::TAStar
    );
}

#[test]
fn capture_selection_supports_tra_star_for_navmesh() {
    let inferred = capture_benchmark_report::capture_selection_from_args(&["tra-star".to_string()])
        .expect("tra-star should infer the navmesh pack");
    assert_eq!(
        inferred.pack_kind,
        capture_benchmark_report::PackKind::Navmesh
    );
    assert_eq!(
        inferred.algorithm,
        capture_benchmark_report::AlgorithmKind::TRAStar
    );

    let explicit = capture_benchmark_report::capture_selection_from_args(&[
        "navmesh".to_string(),
        "tra-star".to_string(),
    ])
    .expect("tra-star should be valid for the navmesh pack");
    assert_eq!(
        explicit.pack_kind,
        capture_benchmark_report::PackKind::Navmesh
    );
    assert_eq!(
        explicit.algorithm,
        capture_benchmark_report::AlgorithmKind::TRAStar
    );
}

#[test]
fn navmesh_capture_defaults_to_polyanya() {
    let default_for_pack =
        capture_benchmark_report::capture_selection_from_args(&["navmesh".to_string()])
            .expect("navmesh pack should default to the exact routing recommendation");
    assert_eq!(
        default_for_pack.pack_kind,
        capture_benchmark_report::PackKind::Navmesh
    );
    assert_eq!(
        default_for_pack.algorithm,
        capture_benchmark_report::AlgorithmKind::Polyanya
    );
}

#[test]
fn navmesh_capture_report_matches_pack_results_for_channel_search() {
    assert_navmesh_capture(
        "channel-search",
        capture_benchmark_report::AlgorithmKind::ChannelSearch,
        80_000.0,
        expected_channel_search,
    );
}

#[test]
fn navmesh_capture_report_matches_pack_results_for_ta_star() {
    assert_navmesh_capture(
        "ta-star",
        capture_benchmark_report::AlgorithmKind::TAStar,
        90_000.0,
        expected_ta_star,
    );
}

#[test]
fn navmesh_capture_report_matches_pack_results_for_tra_star() {
    assert_navmesh_capture(
        "tra-star",
        capture_benchmark_report::AlgorithmKind::TRAStar,
        100_000.0,
        expected_tra_star,
    );
}

fn assert_navmesh_capture(
    algorithm_name: &str,
    algorithm: capture_benchmark_report::AlgorithmKind,
    initial_slope: f64,
    expected_result: fn(&NavmeshBenchmarkScenario) -> (Option<f64>, usize, bool),
) {
    let criterion_root = super::fresh_temp_dir("navmesh-capture-root");
    let output_root = super::fresh_temp_dir("navmesh-capture-output");
    let output_path = output_root.join(format!(
        "{algorithm_name}-navmesh-benchmark-pack-v0-alpha.json"
    ));
    let pack = load_navmesh_benchmark_pack().expect("navmesh benchmark pack should load");

    let expected = pack
        .scenarios
        .iter()
        .map(|scenario| (scenario.scenario_id.clone(), expected_result(scenario)))
        .collect::<BTreeMap<_, _>>();
    let expected_timings = pack
        .scenarios
        .iter()
        .enumerate()
        .map(|(index, scenario)| {
            let slope = initial_slope + (index as f64 * 10_000.0);
            super::write_estimates(
                &criterion_root,
                &scenario.benchmark_id(algorithm_name),
                slope,
            );
            (scenario.scenario_id.clone(), slope)
        })
        .collect::<BTreeMap<_, _>>();

    capture_benchmark_report::capture_report(
        capture_benchmark_report::PackKind::Navmesh,
        algorithm,
        &criterion_root,
        &output_path,
    )
    .expect("navmesh report should capture");

    let report = benchmark_report_support::load_report(&output_path).expect("report should parse");
    assert_eq!(report.algorithm, algorithm_name);
    assert_eq!(report.pack_id, "navmesh-benchmark-pack-v0-alpha");
    assert_eq!(report.manifest_path, "fixtures/navmesh/benchmark.toml");
    assert_eq!(report.scenarios.len(), pack.scenarios.len());

    for scenario in &report.scenarios {
        let (expected_path_cost, expected_visited_nodes, expected_found) =
            expected[&scenario.scenario_id];
        assert_eq!(scenario.movement_model, "exact-navmesh");
        assert_eq!(scenario.cost_model, "euclidean-exact");
        assert_eq!(scenario.result_found, expected_found);
        assert_eq!(scenario.visited_nodes, expected_visited_nodes);
        match (scenario.path_cost, expected_path_cost) {
            (None, None) => {}
            (Some(actual), Some(expected)) => assert!(
                (actual - expected).abs() <= EPSILON,
                "path cost mismatch for '{}' (actual {actual}, expected {expected})",
                scenario.scenario_id
            ),
            (actual, expected) => panic!(
                "path cost presence mismatch for '{}' ({actual:?} vs {expected:?})",
                scenario.scenario_id
            ),
        }
        assert_eq!(
            scenario.slope_point_estimate_ns(),
            expected_timings[&scenario.scenario_id]
        );
    }

    super::cleanup_temp_dir(&criterion_root);
    super::cleanup_temp_dir(&output_root);
}

fn expected_channel_search(scenario: &NavmeshBenchmarkScenario) -> (Option<f64>, usize, bool) {
    let result = ChannelSearch
        .search(&scenario.navmesh, scenario.query)
        .expect("test request should be valid");
    (
        result.path().map(|path| path.cost()),
        result.stats().visited_nodes,
        result.is_found(),
    )
}

fn expected_ta_star(scenario: &NavmeshBenchmarkScenario) -> (Option<f64>, usize, bool) {
    let result = TAStar
        .search(&scenario.navmesh, scenario.query)
        .expect("test request should be valid");
    (
        result.path().map(|path| path.cost()),
        result.stats().visited_nodes,
        result.is_found(),
    )
}

fn expected_tra_star(scenario: &NavmeshBenchmarkScenario) -> (Option<f64>, usize, bool) {
    let prepared = TRAStarBuilder
        .preprocess(&scenario.navmesh)
        .expect("tra-star should preprocess benchmark navmeshes");
    let result = prepared
        .search(scenario.query)
        .expect("test request should be valid");
    (
        result.path().map(|path| path.cost()),
        result.stats().visited_nodes,
        result.is_found(),
    )
}
