//! Write single-query timings for the static pass-through grid, HPA* and
//! subgoal graph on the first four scenarios of the uniform benchmark pack.

use std::{
    error::Error,
    fs,
    path::{Path, PathBuf},
    time::{Instant, SystemTime, UNIX_EPOCH},
};

use condor_grid::{
    AStar, HPAStarBuilder, Pathfinder, PreparedGridSearch, PreprocessedGridBuilder,
    PreprocessedGridMetadata, SearchStats, StaticPreparedGrid, SubgoalGraphBuilder,
};
use condor_harness::benchmark_scenario_pack::{BenchmarkScenario, ScenarioPackKind};
use serde::Serialize;

const MANIFEST_PATH: &str = "fixtures/grid/baseline-benchmark.toml";
const HPA_STAR_CLUSTER_SIZE: usize = 8;

#[derive(Debug, Serialize)]
struct PreprocessedGridReport {
    format_version: u32,
    algorithm: String,
    baseline_algorithm: String,
    acceleration_claim: String,
    pack_id: String,
    manifest_path: String,
    captured_at_epoch_seconds: u64,
    evidence_lanes: Vec<PreprocessedGridEvidenceLaneReport>,
    scenarios: Vec<PreprocessedGridScenarioReport>,
}

#[derive(Debug, Serialize)]
struct PreprocessedGridEvidenceLaneReport {
    evidence_lane: String,
    builder_name: String,
    query_algorithm: String,
    role: String,
    acceleration_claim: String,
}

#[derive(Debug, Serialize)]
struct PreprocessedGridScenarioReport {
    evidence_lane: String,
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

/// Record build and query times separately in JSON, with untimed A* search
/// results for comparison.
pub fn capture_report(output_path: &Path) -> Result<(), Box<dyn Error>> {
    let pack = ScenarioPackKind::Uniform.load()?;
    let scenarios = starter_scenarios(&pack.scenarios);
    let hpa_star = HPAStarBuilder::new(HPA_STAR_CLUSTER_SIZE)?;

    let mut scenario_reports = Vec::new();
    for scenario in scenarios {
        scenario_reports.push(capture_prepared_scenario(
            "pass-through-static-baseline",
            "contract-proof",
            "none-pass-through-contract-proof",
            StaticPreparedGrid::builder(),
            scenario,
        )?);
        scenario_reports.push(capture_prepared_scenario(
            "hpa-star-consumer",
            "first-concrete-prepared-grid-consumer",
            "family-specific-hpa-star-consumer",
            hpa_star,
            scenario,
        )?);
        scenario_reports.push(capture_prepared_scenario(
            "subgoal-graph-foundation",
            "prepared-grid-subgoal-foundation",
            "none-correctness-first-foundation",
            SubgoalGraphBuilder::new(),
            scenario,
        )?);
    }

    let report = PreprocessedGridReport {
        format_version: 1,
        algorithm: "preprocessed-grid-foundation".to_string(),
        baseline_algorithm: "astar".to_string(),
        acceleration_claim: "baseline-none-hpa-and-subgoal-foundation-only".to_string(),
        pack_id: pack.pack_id,
        manifest_path: MANIFEST_PATH.to_string(),
        captured_at_epoch_seconds: SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs(),
        evidence_lanes: evidence_lanes(),
        scenarios: scenario_reports,
    };

    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(output_path, serde_json::to_string_pretty(&report)?)?;
    Ok(())
}

fn capture_prepared_scenario(
    evidence_lane: &str,
    benchmark_role: &str,
    acceleration_claim: &str,
    builder: impl PreprocessedGridBuilder,
    scenario: &BenchmarkScenario,
) -> Result<PreprocessedGridScenarioReport, Box<dyn Error>> {
    let build_started = Instant::now();
    let prepared = builder.preprocess(&scenario.grid)?;
    let build_timing_ns = build_started.elapsed().as_nanos();

    let query_started = Instant::now();
    let result = prepared.search(scenario.request)?;
    let query_timing_ns = query_started.elapsed().as_nanos();
    let exact_result = AStar.search(&scenario.grid, scenario.request)?;

    Ok(PreprocessedGridScenarioReport {
        evidence_lane: evidence_lane.to_string(),
        benchmark_id: scenario.benchmark_id(prepared.name()),
        scenario_id: scenario.scenario_id.clone(),
        family: scenario.family.clone(),
        slice: scenario.slice.clone(),
        width: scenario.width,
        height: scenario.height,
        movement_model: scenario.movement_model.clone(),
        cost_model: scenario.cost_model.clone(),
        benchmark_reason: format!(
            "{}; {}; acceleration_claim={}",
            benchmark_role, scenario.benchmark_reason, acceleration_claim
        ),
        build_metadata: metadata_report(prepared.metadata()),
        build_timing_ns,
        query_timing_ns,
        result_found: result.is_found(),
        exact_result_found: exact_result.is_found(),
        query_stats: stats_report(result.stats(), result.cost()),
        exact_query_stats: stats_report(exact_result.stats(), exact_result.cost()),
    })
}

fn starter_scenarios(scenarios: &[BenchmarkScenario]) -> Vec<&BenchmarkScenario> {
    scenarios.iter().take(4).collect()
}

fn evidence_lanes() -> Vec<PreprocessedGridEvidenceLaneReport> {
    vec![
        PreprocessedGridEvidenceLaneReport {
            evidence_lane: "pass-through-static-baseline".to_string(),
            builder_name: "static-prepared-grid".to_string(),
            query_algorithm: "astar".to_string(),
            role: "neutral contract proof with build metadata separated from query stats"
                .to_string(),
            acceleration_claim: "none".to_string(),
        },
        PreprocessedGridEvidenceLaneReport {
            evidence_lane: "hpa-star-consumer".to_string(),
            builder_name: "hpa-star".to_string(),
            query_algorithm: "hpa-star".to_string(),
            role: "first concrete consumer of the neutral prepared-grid contract".to_string(),
            acceleration_claim: "family-specific-consumer-only".to_string(),
        },
        PreprocessedGridEvidenceLaneReport {
            evidence_lane: "subgoal-graph-foundation".to_string(),
            builder_name: "subgoal-graph".to_string(),
            query_algorithm: "subgoal-graph-query".to_string(),
            role: "correctness-first subgoal-graph foundation on PreprocessedGridBuilder"
                .to_string(),
            acceleration_claim: "none-until-large-map-evidence".to_string(),
        },
    ]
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

fn stats_report(stats: &SearchStats, path_cost: Option<usize>) -> SearchStatsReport {
    SearchStatsReport {
        visited_nodes: stats.visited_nodes,
        path_cost,
    }
}

fn default_output_path() -> PathBuf {
    condor_bench::output::report_output_path("static-prepared-grid-foundation-v0")
}
