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
    ChannelSearch, Navmesh, NavmeshCell, NavmeshPathfinder, NavmeshPortal, NavmeshQuery,
    NavmeshSearchError, Point2, Polyanya, PreparedNavmeshBuilder, TAStar, TRAStarBuilder,
};
use serde::Deserialize;

#[path = "../examples/capture_benchmark_report.rs"]
#[allow(dead_code)]
mod capture_benchmark_report;

static NEXT_TEMP_ID: AtomicU64 = AtomicU64::new(1);

const EPSILON: f64 = 1e-9;

#[test]
fn channel_search_matches_current_navmesh_scenarios() {
    let pack = load_navmesh_benchmark_pack().expect("navmesh benchmark pack should load");

    for scenario in &pack.scenarios {
        let result = ChannelSearch
            .search(&scenario.navmesh, scenario.query)
            .expect("test request should be valid");
        assert!(
            result.is_found(),
            "channel-search should find scenario '{}'",
            scenario.scenario_id
        );

        let path = result.path().expect("channel-search should return a path");
        assert_eq!(
            path.points().first(),
            Some(&scenario.query.start),
            "channel-search path should start at the query start for '{}'",
            scenario.scenario_id
        );
        assert_eq!(
            path.points().last(),
            Some(&scenario.query.goal),
            "channel-search path should end at the query goal for '{}'",
            scenario.scenario_id
        );
        assert!(
            scenario.navmesh.path_is_walkable(path.points()),
            "channel-search path should stay inside the navmesh for '{}'",
            scenario.scenario_id
        );

        let polyanya_cost = Polyanya
            .search(&scenario.navmesh, scenario.query)
            .expect("test request should be valid")
            .path()
            .map(|path| path.cost())
            .expect("polyanya should keep producing the exact reference path");
        let channel_cost = result
            .path()
            .map(|path| path.cost())
            .expect("channel-search should report a path cost");
        assert!(
            channel_cost + EPSILON >= polyanya_cost,
            "channel-search should not beat the exact reference cost for '{}'",
            scenario.scenario_id
        );
    }
}

#[test]
fn channel_search_reports_no_path_for_invalid_and_disconnected_queries() {
    let pack = load_navmesh_fixture_pack().expect("navmesh fixture pack should load");
    let blocked_fixture = pack
        .fixtures
        .iter()
        .find(|fixture| matches!(fixture.oracle, NavmeshFixtureOracle::NoPath))
        .expect("fixture pack should include a no-path oracle");

    let blocked = ChannelSearch
        .search(&blocked_fixture.navmesh, blocked_fixture.query)
        .expect("test request should be valid");
    assert!(
        !blocked.is_found(),
        "channel-search should not return a path for disconnected fixtures"
    );

    let reachable_fixture = pack
        .fixtures
        .iter()
        .find(|fixture| matches!(fixture.oracle, NavmeshFixtureOracle::ExactPath { .. }))
        .expect("fixture pack should include an exact oracle");
    let invalid = ChannelSearch.search(
        &reachable_fixture.navmesh,
        condor::NavmeshQuery::new(
            condor::Point2::new(-1.0, -1.0),
            reachable_fixture.query.goal,
        ),
    );
    assert_eq!(
        invalid,
        Err(NavmeshSearchError::InvalidStart {
            point: Point2::new(-1.0, -1.0),
        })
    );
}

#[test]
fn channel_and_ta_search_ignore_out_of_bounds_portal_neighbors() {
    let navmesh = Navmesh::new(
        vec![
            NavmeshCell::new(
                "left",
                vec![
                    Point2::new(0.0, 0.0),
                    Point2::new(2.0, 0.0),
                    Point2::new(2.0, 2.0),
                    Point2::new(0.0, 2.0),
                ],
            ),
            NavmeshCell::new(
                "right",
                vec![
                    Point2::new(2.0, 0.0),
                    Point2::new(4.0, 0.0),
                    Point2::new(4.0, 2.0),
                    Point2::new(2.0, 2.0),
                ],
            ),
        ],
        vec![
            NavmeshPortal {
                left_cell: 0,
                right_cell: 1,
                start: Point2::new(2.0, 0.0),
                end: Point2::new(2.0, 2.0),
            },
            NavmeshPortal {
                left_cell: 0,
                right_cell: 99,
                start: Point2::new(2.0, 0.0),
                end: Point2::new(2.0, 2.0),
            },
        ],
    );
    let query = NavmeshQuery::new(Point2::new(1.0, 1.0), Point2::new(3.0, 1.0));

    let channel = std::panic::catch_unwind(|| ChannelSearch.search(&navmesh, query))
        .expect("channel-search must not panic on malformed portal neighbor")
        .expect("test request should be valid");
    assert!(channel.is_found());

    let ta = std::panic::catch_unwind(|| TAStar.search(&navmesh, query))
        .expect("ta-star must not panic on malformed portal neighbor")
        .expect("test request should be valid");
    assert!(ta.is_found());
}

#[test]
fn navmesh_pathfinders_use_connected_overlap_cells_from_query() {
    let navmesh = Navmesh::new(
        vec![
            NavmeshCell::new(
                "overlap-a",
                vec![
                    Point2::new(0.0, 0.0),
                    Point2::new(2.0, 0.0),
                    Point2::new(2.0, 2.0),
                    Point2::new(0.0, 2.0),
                ],
            ),
            NavmeshCell::new(
                "overlap-b",
                vec![
                    Point2::new(0.0, 0.0),
                    Point2::new(2.0, 0.0),
                    Point2::new(2.0, 2.0),
                    Point2::new(0.0, 2.0),
                ],
            ),
            NavmeshCell::new(
                "goal-c",
                vec![
                    Point2::new(2.0, 0.0),
                    Point2::new(4.0, 0.0),
                    Point2::new(4.0, 2.0),
                    Point2::new(2.0, 2.0),
                ],
            ),
        ],
        vec![NavmeshPortal {
            left_cell: 1,
            right_cell: 2,
            start: Point2::new(2.0, 0.0),
            end: Point2::new(2.0, 2.0),
        }],
    );
    navmesh.validate().expect("overlapping cells are permitted");
    let query = NavmeshQuery::new(Point2::new(1.0, 1.0), Point2::new(3.0, 1.0));

    assert!(
        ChannelSearch
            .search(&navmesh, query)
            .expect("test request should be valid")
            .is_found()
    );
    assert!(
        TAStar
            .search(&navmesh, query)
            .expect("test request should be valid")
            .is_found()
    );

    let prepared = TRAStarBuilder
        .preprocess(&navmesh)
        .expect("overlapping navmesh should prepare");
    assert!(
        prepared
            .search(query)
            .expect("test request should be valid")
            .is_found()
    );
}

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
fn navmesh_capture_report_matches_pack_results_for_channel_search() {
    let criterion_root = fresh_temp_dir("navmesh-capture-root");
    let output_root = fresh_temp_dir("navmesh-capture-output");
    let output_path = output_root.join("channel-search-navmesh-benchmark-pack-v0-alpha.json");
    let pack = load_navmesh_benchmark_pack().expect("navmesh benchmark pack should load");

    let expected = pack
        .scenarios
        .iter()
        .map(|scenario| {
            let result = ChannelSearch
                .search(&scenario.navmesh, scenario.query)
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
            let slope = 80_000.0 + (index as f64 * 10_000.0);
            write_estimates(
                &criterion_root,
                &scenario.benchmark_id("channel-search"),
                slope,
            );
            (scenario.scenario_id.clone(), slope)
        })
        .collect::<BTreeMap<_, _>>();

    capture_benchmark_report::capture_report(
        capture_benchmark_report::PackKind::Navmesh,
        capture_benchmark_report::AlgorithmKind::ChannelSearch,
        &criterion_root,
        &output_path,
    )
    .expect("channel-search navmesh report should capture");

    let report = load_report(&output_path);
    assert_eq!(report.algorithm, "channel-search");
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
        "condor-channel-search-{label}-{}",
        NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(&path).expect("temp dir should be created");
    path
}

fn cleanup_temp_dir(path: &Path) {
    if path.exists() {
        fs::remove_dir_all(path).expect("temp dir should be removed");
    }
}

fn write_estimates(root: &Path, benchmark_id: &str, slope_point_estimate: f64) {
    let estimates_path = root
        .join(benchmark_id.replace('/', "_"))
        .join("new")
        .join("estimates.json");
    fs::create_dir_all(
        estimates_path
            .parent()
            .expect("estimates.json parent directory should exist"),
    )
    .expect("criterion estimate directory should be created");

    let median_point_estimate = slope_point_estimate - 2_500.0;
    let estimates = format!(
        r#"{{
  "median": {{
    "confidence_interval": {{
      "lower_bound": {median_lower},
      "upper_bound": {median_upper}
    }},
    "point_estimate": {median}
  }},
  "slope": {{
    "confidence_interval": {{
      "lower_bound": {slope_lower},
      "upper_bound": {slope_upper}
    }},
    "point_estimate": {slope}
  }}
}}"#,
        median_lower = median_point_estimate - 500.0,
        median_upper = median_point_estimate + 500.0,
        median = median_point_estimate,
        slope_lower = slope_point_estimate - 1_000.0,
        slope_upper = slope_point_estimate + 1_000.0,
        slope = slope_point_estimate,
    );
    fs::write(&estimates_path, estimates).expect("estimates should be written");
    fs::write(
        estimates_path.with_file_name("benchmark.json"),
        format!(r#"{{"full_id":"{benchmark_id}"}}"#),
    )
    .expect("benchmark identity should be written");
}
