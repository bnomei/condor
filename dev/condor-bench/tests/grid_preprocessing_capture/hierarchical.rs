use std::{
    collections::BTreeMap,
    env, fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

use condor_grid::{
    AStar, HPAStarBuilder, HierarchicalGridBuilder, Pathfinder, PreparedHierarchicalGrid,
};
use condor_harness::benchmark_scenario_pack::ScenarioPackKind;
use serde::Deserialize;

#[path = "../../examples/capture_hierarchical_report.rs"]
#[allow(dead_code)]
mod capture_hierarchical_report;

static NEXT_TEMP_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Deserialize)]
struct HierarchicalBenchmarkReport {
    algorithm: String,
    baseline_algorithm: String,
    pack_id: String,
    manifest_path: String,
    cluster_size: usize,
    scenarios: Vec<HierarchicalScenarioReport>,
}

#[derive(Debug, Deserialize)]
struct HierarchicalScenarioReport {
    scenario_id: String,
    movement_model: String,
    cost_model: String,
    path_cost: Option<f64>,
    exact_path_cost: Option<f64>,
    suboptimality_factor: Option<f64>,
    preprocess_timing_ns: TimingNs,
    query_timing_ns: TimingNs,
}

#[derive(Debug, Deserialize)]
struct TimingNs {
    slope_point_estimate: f64,
}

#[test]
fn hierarchical_capture_report_records_preprocess_query_and_suboptimality() {
    let criterion_root = fresh_temp_dir("hierarchical-capture-root");
    let output_root = fresh_temp_dir("hierarchical-capture-output");
    let output_path = output_root.join("hpa-star-moving-ai-atlas.json");
    let pack = ScenarioPackKind::Atlas
        .load()
        .expect("atlas pack should load");
    let scenarios = pack
        .scenarios
        .iter()
        .filter(|scenario| scenario.width >= 16 || scenario.height >= 16)
        .collect::<Vec<_>>();
    let builder = HPAStarBuilder::new(10).expect("cluster size is positive");

    let expected = scenarios
        .iter()
        .enumerate()
        .map(|(index, scenario)| {
            let preprocess_benchmark_id =
                capture_hierarchical_report::preprocess_benchmark_id(scenario);
            let query_benchmark_id = scenario.benchmark_id("hpa-star");
            let preprocess_slope = 200_000.0 + (index as f64 * 11_000.0);
            let query_slope = 90_000.0 + (index as f64 * 7_500.0);
            write_estimates(&criterion_root, &preprocess_benchmark_id, preprocess_slope);
            write_estimates(&criterion_root, &query_benchmark_id, query_slope);

            let prepared = builder
                .preprocess(&scenario.grid)
                .expect("HPA* preprocess should succeed");
            let hpa_result = prepared
                .search(scenario.request)
                .expect("test request should be valid");
            let exact_result = AStar
                .search(&scenario.grid, scenario.request)
                .expect("test request should be valid");
            let hpa_cost = hpa_result
                .path()
                .map(|path| path.cost())
                .map(|cost| cost as f64);
            let exact_cost = exact_result
                .path()
                .map(|path| path.cost())
                .map(|cost| cost as f64);
            let suboptimality_factor = match (hpa_cost, exact_cost) {
                (Some(actual), Some(exact)) if exact > 0.0 => Some(actual / exact),
                _ => None,
            };

            (
                scenario.scenario_id.clone(),
                (
                    preprocess_slope,
                    query_slope,
                    hpa_cost,
                    exact_cost,
                    suboptimality_factor,
                ),
            )
        })
        .collect::<BTreeMap<_, _>>();

    capture_hierarchical_report::capture_report(&criterion_root, &output_path)
        .expect("hierarchical report should capture");

    let report: HierarchicalBenchmarkReport =
        serde_json::from_str(&fs::read_to_string(&output_path).expect("report should be readable"))
            .expect("report should parse");

    assert_eq!(report.algorithm, "hpa-star");
    assert_eq!(report.baseline_algorithm, "astar");
    assert_eq!(report.pack_id, "moving-ai-atlas-v0-alpha");
    assert_eq!(report.manifest_path, "fixtures/grid/moving-ai-atlas.toml");
    assert_eq!(report.cluster_size, 10);
    assert_eq!(report.scenarios.len(), scenarios.len());

    for scenario in &report.scenarios {
        let (preprocess_slope, query_slope, hpa_cost, exact_cost, suboptimality_factor) =
            expected[&scenario.scenario_id];
        assert_eq!(scenario.movement_model, "4-way");
        assert_eq!(scenario.cost_model, "uniform");
        assert_eq!(
            scenario.preprocess_timing_ns.slope_point_estimate,
            preprocess_slope
        );
        assert_eq!(scenario.query_timing_ns.slope_point_estimate, query_slope);
        assert_eq!(scenario.path_cost, hpa_cost);
        assert_eq!(scenario.exact_path_cost, exact_cost);
        assert_eq!(scenario.suboptimality_factor, suboptimality_factor);
    }

    cleanup_temp_dir(&criterion_root);
    cleanup_temp_dir(&output_root);
}

fn fresh_temp_dir(label: &str) -> PathBuf {
    let path = env::temp_dir().join(format!(
        "condor-hierarchical-benchmark-capture-{label}-{}",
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
