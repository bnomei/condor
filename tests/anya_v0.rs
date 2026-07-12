use std::{
    collections::BTreeMap,
    env, fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

use condor::any_angle::load_any_angle_benchmark_pack;
use condor::{
    AnyAnglePathfinder, AnyAngleSearchRequest, Anya, Grid, LazyThetaStar, Point, Point2, ThetaStar,
};
use serde_json::Value;

#[path = "../examples/capture_benchmark_report.rs"]
#[allow(dead_code)]
mod capture_benchmark_report;

const EPSILON: f64 = 1e-9;
static NEXT_TEMP_ID: AtomicU64 = AtomicU64::new(1);

#[test]
fn theta_star_matches_current_any_angle_scenarios() {
    assert_any_angle_scenarios("theta-star", ThetaStar);
}

#[test]
fn lazy_theta_star_matches_current_any_angle_scenarios() {
    assert_any_angle_scenarios("lazy-theta-star", LazyThetaStar);
}

#[test]
fn anya_matches_current_any_angle_scenarios() {
    assert_any_angle_scenarios("anya", Anya);
}

#[test]
fn any_angle_descendants_report_no_path_for_fully_blocked_grid() {
    assert_no_path("theta-star", ThetaStar);
    assert_no_path("lazy-theta-star", LazyThetaStar);
    assert_fully_blocked_matches_oracle("anya", Anya);
}

#[test]
fn capture_selection_supports_anya_for_any_angle_pack() {
    let inferred_pack =
        capture_benchmark_report::capture_selection_from_args(&["anya".to_string()])
            .expect("anya should infer any-angle pack");
    assert_eq!(
        inferred_pack.pack_kind,
        capture_benchmark_report::PackKind::AnyAngle
    );
    assert_eq!(
        inferred_pack.algorithm,
        capture_benchmark_report::AlgorithmKind::Anya
    );

    let explicit_pack = capture_benchmark_report::capture_selection_from_args(&[
        "any-angle".to_string(),
        "anya".to_string(),
    ])
    .expect("any-angle anya should be valid");
    assert_eq!(
        explicit_pack.pack_kind,
        capture_benchmark_report::PackKind::AnyAngle
    );
    assert_eq!(
        explicit_pack.algorithm,
        capture_benchmark_report::AlgorithmKind::Anya
    );
}

#[test]
fn any_angle_capture_report_matches_pack_results_for_anya() {
    let criterion_root = fresh_temp_dir("any-angle-capture-root");
    let output_root = fresh_temp_dir("any-angle-capture-output");
    let output_path = output_root.join("anya-any-angle-benchmark-pack-v0-alpha.json");
    let pack = load_any_angle_benchmark_pack().expect("any-angle benchmark pack should load");

    let expected_path_costs = pack
        .scenarios
        .iter()
        .map(|scenario| {
            (
                scenario.scenario_id.clone(),
                Anya.search(&scenario.grid, scenario.request)
                    .expect("test request should be valid")
                    .path()
                    .map(|path| path.cost()),
            )
        })
        .collect::<BTreeMap<_, _>>();

    let expected_timings = pack
        .scenarios
        .iter()
        .enumerate()
        .map(|(index, scenario)| {
            let slope = 72_000.0 + (index as f64 * 9_500.0);
            write_estimates(&criterion_root, &scenario.benchmark_id("anya"), slope);
            (scenario.scenario_id.clone(), slope)
        })
        .collect::<BTreeMap<_, _>>();

    capture_benchmark_report::capture_report(
        capture_benchmark_report::PackKind::AnyAngle,
        capture_benchmark_report::AlgorithmKind::Anya,
        &criterion_root,
        &output_path,
    )
    .expect("any-angle report should capture for anya");

    let report = load_json(&output_path);
    assert_eq!(report["algorithm"], "anya");
    assert_eq!(report["pack_id"], "any-angle-benchmark-pack-v0-alpha");
    assert_eq!(
        report["manifest_path"],
        "fixtures/any_angle_benchmark_pack_v0.toml"
    );

    let scenarios = report["scenarios"]
        .as_array()
        .expect("report scenarios should be an array");
    assert_eq!(scenarios.len(), pack.scenarios.len());

    for scenario in scenarios {
        let scenario_id = scenario["scenario_id"]
            .as_str()
            .expect("scenario_id should be a string");
        assert_eq!(scenario["movement_model"], "any-angle-grid");
        assert_eq!(scenario["cost_model"], "euclidean-exact");

        let expected_path_cost = expected_path_costs
            .get(scenario_id)
            .copied()
            .flatten()
            .expect("all benchmark scenarios should be solvable");
        let actual_path_cost = scenario["path_cost"]
            .as_f64()
            .expect("path_cost should be present");
        assert!(
            (actual_path_cost - expected_path_cost).abs() <= EPSILON,
            "path cost mismatch for '{scenario_id}' (actual {actual_path_cost}, expected {expected_path_cost})"
        );

        let slope_point_estimate = scenario["timing_ns"]["slope_point_estimate"]
            .as_f64()
            .expect("slope_point_estimate should be present");
        assert_eq!(slope_point_estimate, expected_timings[scenario_id]);
    }

    cleanup_temp_dir(&criterion_root);
    cleanup_temp_dir(&output_root);
}

fn assert_any_angle_scenarios<P: AnyAnglePathfinder + Copy>(algorithm_name: &str, algorithm: P) {
    let pack = load_any_angle_benchmark_pack().expect("any-angle benchmark pack should load");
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

fn assert_fully_blocked_matches_oracle<P: AnyAnglePathfinder + Copy>(
    algorithm_name: &str,
    algorithm: P,
) {
    use condor::any_angle::exact_oracle_v0::AnyAngleVisibilityGraphOracle;

    let mut grid = Grid::new(2, 2).expect("grid dimensions are valid");
    for x in 0..2 {
        for y in 0..2 {
            grid.set_cell(Point::new(x, y), condor::Cell::Blocked)
                .expect("cell should be in bounds");
        }
    }

    let request = AnyAngleSearchRequest::new(Point2::new(0.0, 0.0), Point2::new(2.0, 2.0));
    let oracle = AnyAngleVisibilityGraphOracle
        .search(&grid, request)
        .expect("test request should be valid");
    let result = algorithm
        .search(&grid, request)
        .expect("test request should be valid");
    assert_eq!(
        result.is_found(),
        oracle.is_found(),
        "{algorithm_name} should match oracle reachability on a fully blocked 2x2 grid"
    );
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

fn fresh_temp_dir(label: &str) -> PathBuf {
    let path = env::temp_dir().join(format!(
        "condor-anya-v0-{label}-{}",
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

fn load_json(path: &Path) -> Value {
    let raw = fs::read_to_string(path).expect("report should be readable");
    serde_json::from_str(&raw).expect("report should parse as JSON")
}
