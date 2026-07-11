use std::{
    collections::BTreeMap,
    env, fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

use condor::benchmark_scenario_pack::load_community_benchmark_derived_scenario_pack;
use condor::{AStar, Pathfinder};

#[path = "../examples/capture_benchmark_report.rs"]
#[allow(dead_code)]
mod capture_benchmark_report;

#[path = "../examples/support/benchmark_report_support.rs"]
#[allow(dead_code)]
mod benchmark_report_support;

static NEXT_TEMP_ID: AtomicU64 = AtomicU64::new(1);

#[test]
fn capture_selection_supports_community_derived_pack_without_regressing_defaults() {
    let default_selection =
        capture_benchmark_report::capture_selection_from_args(&[]).expect("default selection");
    assert_eq!(
        default_selection.pack_kind,
        capture_benchmark_report::PackKind::Uniform
    );
    assert_eq!(
        default_selection.algorithm,
        capture_benchmark_report::AlgorithmKind::Bfs
    );

    let community_selection =
        capture_benchmark_report::capture_selection_from_args(&["community-derived".to_string()])
            .expect("community-derived selection");
    assert_eq!(
        community_selection.pack_kind,
        capture_benchmark_report::PackKind::CommunityDerived
    );
    assert_eq!(
        community_selection.algorithm,
        capture_benchmark_report::AlgorithmKind::AStar
    );

    let explicit_jps = capture_benchmark_report::capture_selection_from_args(&[
        "community-derived".to_string(),
        "jump-point-search".to_string(),
    ])
    .expect("community-derived jps should be valid");
    assert_eq!(
        explicit_jps.pack_kind,
        capture_benchmark_report::PackKind::CommunityDerived
    );
    assert_eq!(
        explicit_jps.algorithm,
        capture_benchmark_report::AlgorithmKind::JumpPointSearch
    );

    let invalid = capture_benchmark_report::capture_selection_from_args(&[
        "community-derived".to_string(),
        "dijkstra".to_string(),
    ]);
    assert!(
        invalid.is_err(),
        "weighted-only algorithm should be rejected for the community-derived pack"
    );
}

#[test]
fn community_derived_capture_report_matches_pack_results_for_astar() {
    let criterion_root = fresh_temp_dir("community-derived-capture-root");
    let output_root = fresh_temp_dir("community-derived-capture-output");
    let output_path =
        output_root.join("astar-community-benchmark-derived-scenario-pack-v0-alpha.json");
    let pack = load_community_benchmark_derived_scenario_pack()
        .expect("community-derived benchmark pack should load");

    let expected_path_costs = pack
        .scenarios
        .iter()
        .map(|scenario| {
            (
                scenario.scenario_id.clone(),
                AStar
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
            let slope = 90_000.0 + (index as f64 * 11_000.0);
            write_estimates(&criterion_root, &scenario.benchmark_id("astar"), slope);
            (scenario.scenario_id.clone(), slope)
        })
        .collect::<BTreeMap<_, _>>();

    capture_benchmark_report::capture_report(
        capture_benchmark_report::PackKind::CommunityDerived,
        capture_benchmark_report::AlgorithmKind::AStar,
        &criterion_root,
        &output_path,
    )
    .expect("community-derived report should capture");

    let report =
        benchmark_report_support::load_report(&output_path).expect("report should parse cleanly");
    assert_eq!(report.algorithm, "astar");
    assert_eq!(
        report.pack_id,
        "community-benchmark-derived-scenario-pack-v0-alpha"
    );
    assert_eq!(
        report.manifest_path,
        "fixtures/community_benchmark_derived_scenario_pack_v0.toml"
    );
    assert_eq!(report.scenarios.len(), pack.scenarios.len());

    for scenario in &report.scenarios {
        assert!(scenario.result_found);
        assert_eq!(
            scenario.path_cost,
            expected_path_costs
                .get(&scenario.scenario_id)
                .copied()
                .flatten()
                .map(|cost| cost as f64)
        );
        assert_eq!(
            scenario.timing_ns.slope_point_estimate,
            expected_timings[&scenario.scenario_id]
        );
        assert_eq!(scenario.cost_model, "uniform");
        assert_eq!(scenario.movement_model, "4-way");
        assert_eq!(scenario.slice, "community");
        assert!(matches!(
            scenario.family.as_str(),
            "mai-rts-frontier" | "ih-raster-choke"
        ));
    }

    cleanup_temp_dir(&criterion_root);
    cleanup_temp_dir(&output_root);
}

fn fresh_temp_dir(label: &str) -> PathBuf {
    let path = env::temp_dir().join(format!(
        "condor-community-derived-benchmark-capture-{label}-{}",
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
