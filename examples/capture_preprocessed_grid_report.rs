use std::{
    error::Error,
    fs,
    path::{Path, PathBuf},
    time::{Instant, SystemTime, UNIX_EPOCH},
};

use condor::{
    AStar, Pathfinder, PreparedGridSearch, PreprocessedGridBuilder, PreprocessedGridMetadata,
    SearchStats, StaticPreparedGrid,
    benchmark_scenario_pack::{BenchmarkScenario, ScenarioPackKind},
};
use serde::Serialize;

const MANIFEST_PATH: &str = "fixtures/benchmark_scenario_pack_v0.toml";

#[derive(Debug, Serialize)]
struct PreprocessedGridReport {
    format_version: u32,
    algorithm: String,
    baseline_algorithm: String,
    acceleration_claim: String,
    pack_id: String,
    manifest_path: String,
    captured_at_epoch_seconds: u64,
    scenarios: Vec<PreprocessedGridScenarioReport>,
}

#[derive(Debug, Serialize)]
struct PreprocessedGridScenarioReport {
    benchmark_id: String,
    scenario_id: String,
    family: String,
    slice: String,
    width: usize,
    height: usize,
    movement_model: String,
    cost_model: String,
    benchmark_reason: String,
    build_metadata: PreprocessedGridMetadataReport,
    build_timing_ns: u128,
    query_timing_ns: u128,
    result_found: bool,
    exact_result_found: bool,
    query_stats: SearchStatsReport,
    exact_query_stats: SearchStatsReport,
}

#[derive(Debug, Serialize)]
struct PreprocessedGridMetadataReport {
    builder_name: String,
    query_algorithm: String,
    width: usize,
    height: usize,
    cell_count: usize,
    walkable_cell_count: usize,
    blocked_cell_count: usize,
    movement_model: String,
    cost_model: String,
}

#[derive(Debug, Serialize)]
struct SearchStatsReport {
    visited_nodes: usize,
    path_cost: Option<usize>,
}

fn main() -> Result<(), Box<dyn Error>> {
    let output_path = default_output_path();
    capture_report(&output_path)?;
    println!("{}", output_path.display());
    Ok(())
}

pub fn capture_report(output_path: &Path) -> Result<(), Box<dyn Error>> {
    let pack = ScenarioPackKind::Uniform.load()?;
    let scenarios = starter_scenarios(&pack.scenarios);

    let scenarios = scenarios
        .into_iter()
        .map(capture_scenario)
        .collect::<Result<Vec<_>, Box<dyn Error>>>()?;

    let report = PreprocessedGridReport {
        format_version: 1,
        algorithm: "static-prepared-grid".to_string(),
        baseline_algorithm: "astar".to_string(),
        acceleration_claim: "none-pass-through-contract-proof".to_string(),
        pack_id: pack.pack_id,
        manifest_path: MANIFEST_PATH.to_string(),
        captured_at_epoch_seconds: SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs(),
        scenarios,
    };

    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(output_path, serde_json::to_string_pretty(&report)?)?;
    Ok(())
}

fn capture_scenario(
    scenario: &BenchmarkScenario,
) -> Result<PreprocessedGridScenarioReport, Box<dyn Error>> {
    let build_started = Instant::now();
    let prepared = StaticPreparedGrid::builder().preprocess(&scenario.grid)?;
    let build_timing_ns = build_started.elapsed().as_nanos();

    let query_started = Instant::now();
    let result = prepared.search(scenario.request);
    let query_timing_ns = query_started.elapsed().as_nanos();
    let exact_result = AStar.search(&scenario.grid, scenario.request);

    Ok(PreprocessedGridScenarioReport {
        benchmark_id: scenario.benchmark_id(prepared.name()),
        scenario_id: scenario.scenario_id.clone(),
        family: scenario.family.clone(),
        slice: scenario.slice.clone(),
        width: scenario.width,
        height: scenario.height,
        movement_model: scenario.movement_model.clone(),
        cost_model: scenario.cost_model.clone(),
        benchmark_reason: scenario.benchmark_reason.clone(),
        build_metadata: metadata_report(prepared.metadata()),
        build_timing_ns,
        query_timing_ns,
        result_found: result.is_found(),
        exact_result_found: exact_result.is_found(),
        query_stats: stats_report(result.stats),
        exact_query_stats: stats_report(exact_result.stats),
    })
}

fn starter_scenarios(scenarios: &[BenchmarkScenario]) -> Vec<&BenchmarkScenario> {
    scenarios.iter().take(4).collect()
}

fn metadata_report(metadata: &PreprocessedGridMetadata) -> PreprocessedGridMetadataReport {
    PreprocessedGridMetadataReport {
        builder_name: metadata.builder_name.to_string(),
        query_algorithm: metadata.query_algorithm.to_string(),
        width: metadata.width,
        height: metadata.height,
        cell_count: metadata.cell_count,
        walkable_cell_count: metadata.walkable_cell_count,
        blocked_cell_count: metadata.blocked_cell_count,
        movement_model: metadata.movement_model.to_string(),
        cost_model: metadata.cost_model.to_string(),
    }
}

fn stats_report(stats: SearchStats) -> SearchStatsReport {
    SearchStatsReport {
        visited_nodes: stats.visited_nodes,
        path_cost: stats.path_cost,
    }
}

fn default_output_path() -> PathBuf {
    Path::new("artifacts")
        .join("benchmark-reports")
        .join("static-prepared-grid-foundation-v0.json")
}
