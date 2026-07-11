use std::{
    collections::BTreeMap,
    env, fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

use condor::navmesh::{
    NavmeshFixtureOracle, load_navmesh_benchmark_pack, load_navmesh_fixture_pack,
};
use condor::{
    ChannelSearch, NavmeshPathfinder, NavmeshQuery, NavmeshQueryResult, NavmeshSearchError, Point2,
    Polyanya, PreparedNavmesh, PreparedNavmeshBuilder, StaticPreparedNavmeshBuilder,
    TRAStarBuilder,
};
use serde::Deserialize;

#[path = "../examples/capture_benchmark_report.rs"]
#[allow(dead_code)]
mod capture_benchmark_report;

const EPSILON: f64 = 1e-9;
static NEXT_TEMP_ID: AtomicU64 = AtomicU64::new(1);

#[test]
fn tra_star_builder_composes_static_prepared_navmesh() {
    let pack = load_navmesh_fixture_pack().expect("navmesh fixture pack should load");
    let fixture = pack
        .fixtures
        .iter()
        .find(|fixture| matches!(fixture.oracle, NavmeshFixtureOracle::ExactPath { .. }))
        .expect("fixture pack should include a reachable oracle");

    let static_prepared = StaticPreparedNavmeshBuilder
        .preprocess(&fixture.navmesh)
        .expect("static prepared navmesh should build");
    let prepared = TRAStarBuilder
        .preprocess(&fixture.navmesh)
        .expect("tra-star should build on the static prepared substrate");

    assert_eq!(prepared.prepared_navmesh(), &static_prepared);
    assert_eq!(
        prepared.query(fixture.query),
        static_prepared.query(fixture.query)
    );
}

#[test]
fn tra_star_matches_current_navmesh_scenarios() {
    let pack = load_navmesh_benchmark_pack().expect("navmesh benchmark pack should load");

    for scenario in &pack.scenarios {
        let prepared = TRAStarBuilder
            .preprocess(&scenario.navmesh)
            .expect("benchmark navmesh should prepare cleanly");
        let result = prepared
            .search(scenario.query)
            .expect("test request should be valid");
        assert!(
            result.is_found(),
            "tra-star should find scenario '{}'",
            scenario.scenario_id
        );

        let path = result.path().expect("tra-star should return a path");
        assert_eq!(
            path.points().first(),
            Some(&scenario.query.start),
            "tra-star path should start at the query start for '{}'",
            scenario.scenario_id
        );
        assert_eq!(
            path.points().last(),
            Some(&scenario.query.goal),
            "tra-star path should end at the query goal for '{}'",
            scenario.scenario_id
        );
        assert!(
            scenario.navmesh.path_is_walkable(path.points()),
            "tra-star path should stay inside the navmesh for '{}'",
            scenario.scenario_id
        );

        let channel_cost = ChannelSearch
            .search(&scenario.navmesh, scenario.query)
            .expect("test request should be valid")
            .path()
            .map(|path| path.cost())
            .expect("channel-search should report a path cost");
        let tra_cost = result
            .path()
            .map(|path| path.cost())
            .expect("tra-star should report a path cost");
        assert!(
            tra_cost <= channel_cost + EPSILON,
            "tra-star should not be worse than channel-search for '{}'",
            scenario.scenario_id
        );

        let polyanya_cost = Polyanya
            .search(&scenario.navmesh, scenario.query)
            .expect("test request should be valid")
            .path()
            .map(|path| path.cost())
            .expect("polyanya should keep producing the exact reference path");
        assert!(
            tra_cost + EPSILON >= polyanya_cost,
            "tra-star should not beat the exact reference cost for '{}'",
            scenario.scenario_id
        );
    }
}

#[test]
fn tra_star_preserves_invalid_and_disconnected_semantics() {
    let pack = load_navmesh_fixture_pack().expect("navmesh fixture pack should load");
    let blocked_fixture = pack
        .fixtures
        .iter()
        .find(|fixture| matches!(fixture.oracle, NavmeshFixtureOracle::NoPath))
        .expect("fixture pack should include a no-path oracle");
    let blocked = TRAStarBuilder
        .preprocess(&blocked_fixture.navmesh)
        .expect("blocked navmesh should still prepare cleanly");

    assert_eq!(
        blocked.query(blocked_fixture.query),
        NavmeshQueryResult::NoPath {
            start_cell: blocked_fixture
                .navmesh
                .locate_point(blocked_fixture.query.start)
                .expect("blocked start should still resolve to a cell"),
            goal_cell: blocked_fixture
                .navmesh
                .locate_point(blocked_fixture.query.goal)
                .expect("blocked goal should still resolve to a cell"),
        }
    );
    assert!(
        !blocked
            .search(blocked_fixture.query)
            .expect("test request should be valid")
            .is_found(),
        "tra-star should not return a path for disconnected fixtures"
    );

    let reachable_fixture = pack
        .fixtures
        .iter()
        .find(|fixture| matches!(fixture.oracle, NavmeshFixtureOracle::ExactPath { .. }))
        .expect("fixture pack should include an exact oracle");
    let prepared = TRAStarBuilder
        .preprocess(&reachable_fixture.navmesh)
        .expect("reachable navmesh should prepare cleanly");

    let invalid_start = NavmeshQuery::new(Point2::new(-1.0, -1.0), reachable_fixture.query.goal);
    assert_eq!(
        prepared.query(invalid_start),
        NavmeshQueryResult::InvalidStart
    );
    assert_eq!(
        prepared.search(invalid_start),
        Err(NavmeshSearchError::InvalidStart {
            point: Point2::new(-1.0, -1.0),
        })
    );

    let invalid_goal = NavmeshQuery::new(reachable_fixture.query.start, Point2::new(-1.0, -1.0));
    assert_eq!(
        prepared.query(invalid_goal),
        NavmeshQueryResult::InvalidGoal
    );
    assert_eq!(
        prepared.search(invalid_goal),
        Err(NavmeshSearchError::InvalidGoal {
            point: Point2::new(-1.0, -1.0),
        })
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

    let default_for_pack =
        capture_benchmark_report::capture_selection_from_args(&["navmesh".to_string()])
            .expect("navmesh pack should default to the recommended TRA* surface");
    assert_eq!(
        default_for_pack.pack_kind,
        capture_benchmark_report::PackKind::Navmesh
    );
    assert_eq!(
        default_for_pack.algorithm,
        capture_benchmark_report::AlgorithmKind::TRAStar
    );
}

#[test]
fn navmesh_capture_report_matches_pack_results_for_tra_star() {
    let criterion_root = fresh_temp_dir("navmesh-capture-root");
    let output_root = fresh_temp_dir("navmesh-capture-output");
    let output_path = output_root.join("tra-star-navmesh-benchmark-pack-v0-alpha.json");
    let pack = load_navmesh_benchmark_pack().expect("navmesh benchmark pack should load");

    let expected = pack
        .scenarios
        .iter()
        .map(|scenario| {
            let prepared = TRAStarBuilder
                .preprocess(&scenario.navmesh)
                .expect("tra-star should preprocess benchmark navmeshes");
            let result = prepared
                .search(scenario.query)
                .expect("test request should be valid");
            (
                scenario.scenario_id.clone(),
                (
                    result.path().map(|path| path.cost()),
                    result.stats().visited_nodes,
                    result.is_found(),
                ),
            )
        })
        .collect::<BTreeMap<_, _>>();

    let expected_timings = pack
        .scenarios
        .iter()
        .enumerate()
        .map(|(index, scenario)| {
            let slope = 100_000.0 + (index as f64 * 10_000.0);
            write_estimates(&criterion_root, &scenario.benchmark_id("tra-star"), slope);
            (scenario.scenario_id.clone(), slope)
        })
        .collect::<BTreeMap<_, _>>();

    capture_benchmark_report::capture_report(
        capture_benchmark_report::PackKind::Navmesh,
        capture_benchmark_report::AlgorithmKind::TRAStar,
        &criterion_root,
        &output_path,
    )
    .expect("tra-star navmesh report should capture");

    let report = load_report(&output_path);
    assert_eq!(report.algorithm, "tra-star");
    assert_eq!(report.pack_id, "navmesh-benchmark-pack-v0-alpha");
    assert_eq!(
        report.manifest_path,
        "fixtures/navmesh_benchmark_pack_v0.toml"
    );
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
            (Some(actual), Some(expected)) => {
                assert!(
                    (actual - expected).abs() <= EPSILON,
                    "path cost mismatch for '{}' (actual {actual}, expected {expected})",
                    scenario.scenario_id
                );
            }
            (actual, expected) => {
                panic!(
                    "path cost presence mismatch for '{}' ({actual:?} vs {expected:?})",
                    scenario.scenario_id
                );
            }
        }

        assert_eq!(
            scenario.timing_ns.slope_point_estimate,
            expected_timings[&scenario.scenario_id]
        );
    }

    cleanup_temp_dir(&criterion_root);
    cleanup_temp_dir(&output_root);
}

#[derive(Debug, Deserialize)]
struct BenchmarkReport {
    algorithm: String,
    pack_id: String,
    manifest_path: String,
    scenarios: Vec<ScenarioReport>,
}

#[derive(Debug, Deserialize)]
struct ScenarioReport {
    scenario_id: String,
    movement_model: String,
    cost_model: String,
    result_found: bool,
    path_cost: Option<f64>,
    visited_nodes: usize,
    timing_ns: TimingNs,
}

#[derive(Debug, Deserialize)]
struct TimingNs {
    slope_point_estimate: f64,
}

fn load_report(path: &Path) -> BenchmarkReport {
    let raw = fs::read_to_string(path).expect("report should be readable");
    serde_json::from_str(&raw).expect("report should parse cleanly")
}

fn fresh_temp_dir(label: &str) -> PathBuf {
    let path = env::temp_dir().join(format!(
        "condor-tra-star-{label}-{}",
        NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(&path).expect("temp dir should be created");
    path
}

fn cleanup_temp_dir(path: &Path) {
    if path.exists() {
        fs::remove_dir_all(path).expect("temp dir should be removable");
    }
}

fn write_estimates(root: &Path, benchmark_id: &str, slope_point_estimate: f64) {
    let estimate_dir = root.join(benchmark_id.replace('/', "_")).join("new");
    fs::create_dir_all(&estimate_dir).expect("criterion estimate dir should be created");
    let estimates = serde_json::json!({
        "median": {
            "confidence_interval": {
                "lower_bound": slope_point_estimate - 5_000.0,
                "upper_bound": slope_point_estimate + 5_000.0
            },
            "point_estimate": slope_point_estimate
        },
        "slope": {
            "confidence_interval": {
                "lower_bound": slope_point_estimate - 2_500.0,
                "upper_bound": slope_point_estimate + 2_500.0
            },
            "point_estimate": slope_point_estimate
        }
    });
    fs::write(
        estimate_dir.join("estimates.json"),
        serde_json::to_vec_pretty(&estimates).expect("estimates should serialize"),
    )
    .expect("criterion estimates should be writable");
    fs::write(
        estimate_dir.join("benchmark.json"),
        serde_json::to_vec_pretty(&serde_json::json!({ "full_id": benchmark_id }))
            .expect("benchmark identity should serialize"),
    )
    .expect("criterion benchmark identity should be writable");
}
