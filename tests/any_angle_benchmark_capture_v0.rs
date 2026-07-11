use std::{
    collections::BTreeMap,
    env, fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

use condor::any_angle::load_any_angle_benchmark_pack;
use condor::{AnyAnglePathfinder, LazyThetaStar};

#[path = "../examples/capture_benchmark_report.rs"]
#[allow(dead_code)]
mod capture_benchmark_report;

#[path = "../examples/support/benchmark_report_support.rs"]
#[allow(dead_code)]
mod benchmark_report_support;

static NEXT_TEMP_ID: AtomicU64 = AtomicU64::new(1);

#[test]
fn capture_selection_supports_any_angle_algorithms() {
    let any_angle_selection =
        capture_benchmark_report::capture_selection_from_args(&["any-angle".to_string()])
            .expect("any-angle selection");
    assert_eq!(
        any_angle_selection.pack_kind,
        capture_benchmark_report::PackKind::AnyAngle
    );
    assert_eq!(
        any_angle_selection.algorithm,
        capture_benchmark_report::AlgorithmKind::ThetaStar
    );

    let inferred_lazy =
        capture_benchmark_report::capture_selection_from_args(&["lazy-theta-star".to_string()])
            .expect("lazy theta should infer any-angle pack");
    assert_eq!(
        inferred_lazy.pack_kind,
        capture_benchmark_report::PackKind::AnyAngle
    );
    assert_eq!(
        inferred_lazy.algorithm,
        capture_benchmark_report::AlgorithmKind::LazyThetaStar
    );

    let explicit_lazy = capture_benchmark_report::capture_selection_from_args(&[
        "any-angle".to_string(),
        "lazy-theta-star".to_string(),
    ])
    .expect("any-angle lazy theta should be valid");
    assert_eq!(
        explicit_lazy.pack_kind,
        capture_benchmark_report::PackKind::AnyAngle
    );
    assert_eq!(
        explicit_lazy.algorithm,
        capture_benchmark_report::AlgorithmKind::LazyThetaStar
    );
}

#[test]
fn any_angle_capture_report_matches_pack_results_for_lazy_theta_star() {
    let criterion_root = fresh_temp_dir("any-angle-capture-root");
    let output_root = fresh_temp_dir("any-angle-capture-output");
    let output_path = output_root.join("lazy-theta-star-any-angle-benchmark-pack-v0-alpha.json");
    let pack = load_any_angle_benchmark_pack().expect("any-angle benchmark pack should load");

    let expected_path_costs = pack
        .scenarios
        .iter()
        .map(|scenario| {
            (
                scenario.scenario_id.clone(),
                LazyThetaStar
                    .search(&scenario.grid, scenario.request)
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
            let slope = 70_000.0 + (index as f64 * 10_000.0);
            write_estimates(
                &criterion_root,
                &scenario.benchmark_id("lazy-theta-star"),
                slope,
            );
            (scenario.scenario_id.clone(), slope)
        })
        .collect::<BTreeMap<_, _>>();

    capture_benchmark_report::capture_report(
        capture_benchmark_report::PackKind::AnyAngle,
        capture_benchmark_report::AlgorithmKind::LazyThetaStar,
        &criterion_root,
        &output_path,
    )
    .expect("any-angle report should capture");

    let report =
        benchmark_report_support::load_report(&output_path).expect("report should parse cleanly");
    assert_eq!(report.algorithm, "lazy-theta-star");
    assert_eq!(report.pack_id, "any-angle-benchmark-pack-v0-alpha");
    assert_eq!(
        report.manifest_path,
        "fixtures/any_angle_benchmark_pack_v0.toml"
    );
    assert_eq!(report.scenarios.len(), pack.scenarios.len());

    for scenario in &report.scenarios {
        assert_eq!(scenario.cost_model, "euclidean-exact");
        assert_eq!(scenario.movement_model, "any-angle-grid");
        match (
            scenario.path_cost,
            expected_path_costs
                .get(&scenario.scenario_id)
                .copied()
                .flatten(),
        ) {
            (None, None) => {}
            (Some(actual), Some(expected)) => {
                assert!(
                    (actual - expected).abs() <= 1e-9,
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

#[test]
fn any_angle_portfolio_validation_allows_algorithm_specific_benchmark_ids() {
    let criterion_root = fresh_temp_dir("any-angle-portfolio-root");
    let output_root = fresh_temp_dir("any-angle-portfolio-output");
    // Portfolio path-cost identity requires exact any-angle solvers (not LazyTheta*).
    let theta_output = output_root.join("theta-star-any-angle-benchmark-pack-v0-alpha.json");
    let anya_output = output_root.join("anya-any-angle-benchmark-pack-v0-alpha.json");
    let pack = load_any_angle_benchmark_pack().expect("any-angle benchmark pack should load");

    for (index, scenario) in pack.scenarios.iter().enumerate() {
        write_estimates(
            &criterion_root,
            &scenario.benchmark_id("theta-star"),
            60_000.0 + (index as f64 * 8_000.0),
        );
        write_estimates(
            &criterion_root,
            &scenario.benchmark_id("anya"),
            75_000.0 + (index as f64 * 9_000.0),
        );
    }

    capture_benchmark_report::capture_report(
        capture_benchmark_report::PackKind::AnyAngle,
        capture_benchmark_report::AlgorithmKind::ThetaStar,
        &criterion_root,
        &theta_output,
    )
    .expect("theta-star report should capture");
    capture_benchmark_report::capture_report(
        capture_benchmark_report::PackKind::AnyAngle,
        capture_benchmark_report::AlgorithmKind::Anya,
        &criterion_root,
        &anya_output,
    )
    .expect("anya report should capture");

    let theta = benchmark_report_support::load_report(&theta_output).expect("theta-star report");
    let anya = benchmark_report_support::load_report(&anya_output).expect("anya report");

    benchmark_report_support::validate_portfolio(&[theta, anya]).expect(
        "any-angle portfolio validation should compare scenario identity, not algorithm-specific benchmark ids",
    );

    cleanup_temp_dir(&criterion_root);
    cleanup_temp_dir(&output_root);
}

fn fresh_temp_dir(label: &str) -> PathBuf {
    let path = env::temp_dir().join(format!(
        "condor-any-angle-benchmark-capture-{label}-{}",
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
