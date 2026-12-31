//! Compare HPA* and A* path costs on Moving AI atlas maps with at least one
//! dimension of 16 cells or more. The JSON report uses Criterion timings from
//! `CONDOR_CRITERION_ROOT` (default `target/criterion`).

use std::{
    error::Error,
    fs,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

use condor::{
    AStar, HPAStarBuilder, HierarchicalGridBuilder, Pathfinder, PreparedHierarchicalGrid,
};
use condor_bench::capture::resolve_estimate_coverage;
use condor_harness::benchmark_scenario_pack::{
    BenchmarkScenario, BenchmarkScenarioPack, ScenarioPackKind,
};
use serde::{Deserialize, Serialize};

const BENCHMARK_COMMAND: &str = "just bench-grid-core atlas";
const MANIFEST_PATH: &str = "fixtures/grid/moving-ai-atlas.toml";
const CLUSTER_SIZE: usize = 10;

#[derive(Debug, Serialize)]
struct HierarchicalBenchmarkReport {
    format_version: u32,
    benchmark_command: String,
    algorithm: String,
    baseline_algorithm: String,
    pack_id: String,
    manifest_path: String,
    cluster_size: usize,
    captured_at_epoch_seconds: u64,
    scenarios: Vec<HierarchicalScenarioReport>,
}

#[derive(Debug, Serialize)]
struct HierarchicalScenarioReport {
    benchmark_id: String,
    preprocess_benchmark_id: String,
    scenario_id: String,
    family: String,
    slice: String,
    width: usize,
    height: usize,
    movement_model: String,
    cost_model: String,
    benchmark_reason: String,
    result_found: bool,
    exact_result_found: bool,
    path_cost: Option<f64>,
    exact_path_cost: Option<f64>,
    suboptimality_factor: Option<f64>,
    visited_nodes: usize,
    preprocess_timing_ns: TimingNs,
    query_timing_ns: TimingNs,
}

#[derive(Debug, Serialize, Deserialize)]
struct TimingNs {
    slope_point_estimate: f64,
    slope_confidence_lower: f64,
    slope_confidence_upper: f64,
    median_point_estimate: f64,
}

#[derive(Debug, Deserialize)]
struct CriterionEstimates {
    median: CriterionStatistic,
    slope: Option<CriterionStatistic>,
}

#[derive(Debug, Deserialize)]
struct CriterionStatistic {
    confidence_interval: CriterionConfidenceInterval,
    point_estimate: f64,
}

#[derive(Debug, Deserialize)]
struct CriterionConfidenceInterval {
    lower_bound: f64,
    upper_bound: f64,
}

fn main() -> Result<(), Box<dyn Error>> {
    let output_path = default_output_path();
    capture_report(&criterion_root(), &output_path)?;
    println!("{}", output_path.display());
    Ok(())
}

/// Write the report only when both preprocessing and query estimates are
/// available for every selected scenario.
pub fn capture_report(criterion_root: &Path, output_path: &Path) -> Result<(), Box<dyn Error>> {
    let pack = ScenarioPackKind::Atlas.load()?;
    let scenarios = hierarchical_scenarios(&pack);
    let query_ids = scenarios
        .iter()
        .map(|scenario| scenario.benchmark_id("hpa-star"))
        .collect::<Vec<_>>();
    let preprocess_ids = scenarios
        .iter()
        .map(|scenario| preprocess_benchmark_id(scenario))
        .collect::<Vec<_>>();

    let resolved_queries = resolve_estimate_coverage(criterion_root, BENCHMARK_COMMAND, query_ids)?;
    let resolved_preprocess =
        resolve_estimate_coverage(criterion_root, BENCHMARK_COMMAND, preprocess_ids)?;

    let builder = HPAStarBuilder::new(CLUSTER_SIZE).expect("cluster size is positive");
    let scenarios = scenarios
        .iter()
        .zip(resolved_queries.iter())
        .zip(resolved_preprocess.iter())
        .map(|((scenario, query_estimates), preprocess_estimates)| {
            let prepared = builder.preprocess(&scenario.grid)?;
            let hpa_result = prepared.search(scenario.request)?;
            let exact_result = AStar.search(&scenario.grid, scenario.request)?;
            let query_timing = load_timing(
                &query_estimates.estimates_path,
                &query_estimates.benchmark_id,
            )?;
            let preprocess_timing = load_timing(
                &preprocess_estimates.estimates_path,
                &preprocess_estimates.benchmark_id,
            )?;
            let path_cost = hpa_result.cost().map(|cost| cost as f64);
            let exact_path_cost = exact_result.cost().map(|cost| cost as f64);
            let suboptimality_factor = match (path_cost, exact_path_cost) {
                (Some(actual), Some(exact)) if exact > 0.0 => Some(actual / exact),
                _ => None,
            };

            Ok(HierarchicalScenarioReport {
                benchmark_id: query_estimates.benchmark_id.clone(),
                preprocess_benchmark_id: preprocess_estimates.benchmark_id.clone(),
                scenario_id: scenario.scenario_id.clone(),
                family: scenario.family.clone(),
                slice: scenario.slice.clone(),
                width: scenario.width,
                height: scenario.height,
                movement_model: scenario.movement_model.clone(),
                cost_model: scenario.cost_model.clone(),
                benchmark_reason: scenario.benchmark_reason.clone(),
                result_found: hpa_result.is_found(),
                exact_result_found: exact_result.is_found(),
                path_cost,
                exact_path_cost,
                suboptimality_factor,
                visited_nodes: hpa_result.stats().visited_nodes,
                preprocess_timing_ns: preprocess_timing,
                query_timing_ns: query_timing,
            })
        })
        .collect::<Result<Vec<_>, Box<dyn Error>>>()?;

    let report = HierarchicalBenchmarkReport {
        format_version: 1,
        benchmark_command: BENCHMARK_COMMAND.to_string(),
        algorithm: "hpa-star".to_string(),
        baseline_algorithm: "astar".to_string(),
        pack_id: pack.pack_id,
        manifest_path: MANIFEST_PATH.to_string(),
        cluster_size: CLUSTER_SIZE,
        captured_at_epoch_seconds: SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs(),
        scenarios,
    };

    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(output_path, serde_json::to_string_pretty(&report)?)?;
    Ok(())
}

/// Criterion ID for building the hierarchy, distinct from the `hpa-star` query ID.
pub fn preprocess_benchmark_id(scenario: &BenchmarkScenario) -> String {
    format!("hpa-star-preprocess/{}", scenario.benchmark_path)
}

fn hierarchical_scenarios(pack: &BenchmarkScenarioPack) -> Vec<&BenchmarkScenario> {
    pack.scenarios
        .iter()
        .filter(|scenario| scenario.width >= 16 || scenario.height >= 16)
        .collect()
}

fn default_output_path() -> PathBuf {
    condor_bench::output::report_output_path("hpa-star-moving-ai-atlas-v0-alpha")
}

fn criterion_root() -> PathBuf {
    std::env::var_os("CONDOR_CRITERION_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new("target").join("criterion"))
}

fn load_timing(path: &Path, benchmark_id: &str) -> Result<TimingNs, Box<dyn Error>> {
    let raw = fs::read_to_string(path).map_err(|error| {
        format!(
            "failed to read Criterion estimates for '{benchmark_id}' at '{}': {error}",
            path.display()
        )
    })?;
    let estimates: CriterionEstimates = serde_json::from_str(&raw).map_err(|error| {
        format!(
            "failed to parse Criterion estimates for '{benchmark_id}' at '{}': {error}",
            path.display()
        )
    })?;
    let slope = estimates.slope.as_ref().unwrap_or(&estimates.median);

    Ok(TimingNs {
        slope_point_estimate: slope.point_estimate,
        slope_confidence_lower: slope.confidence_interval.lower_bound,
        slope_confidence_upper: slope.confidence_interval.upper_bound,
        median_point_estimate: estimates.median.point_estimate,
    })
}
