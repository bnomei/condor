//! Capture preprocess-once / multi-query prepared-grid evidence on story maps.
//!
//! Groups story-grid-lab scenarios by `map_id`, builds each prepared map once,
//! then runs all queries on that map. Compares multi-query totals to online A*.
//!
//! Honesty: this is amortization *evidence*, not a claim that HPA*/subgoal win
//! on lab-sized maps. See gap notes on the scorecard.
//!
//! ```sh
//! cargo run --example capture_preprocessed_grid_multi_query_report
//! cargo run --example capture_preprocessed_grid_multi_query_report -- stress
//! ```
//!
//! Stress mode merges story open-field-128 stress with the S4 prep scale pack
//! (warehouse-128×96 × 64 queries).

use std::{
    collections::BTreeMap,
    env,
    error::Error,
    fs,
    path::{Path, PathBuf},
    time::{Instant, SystemTime, UNIX_EPOCH},
};

use condor_bench::grid_preprocessing_pack::load_prep_grid_scale_pack;
use condor_grid::{
    AStar, HPAStarBuilder, Pathfinder, PreparedGridSearch, PreprocessedGridBuilder,
    StaticPreparedGrid, SubgoalGraphBuilder,
};
use condor_harness::benchmark_scenario_pack::{BenchmarkScenario, load_story_grid_lab_pack};
use serde::Serialize;

const LAB_MANIFEST_PATH: &str = "fixtures/grid/story/grid-lab.toml";
const STRESS_MANIFEST_PATH: &str =
    "fixtures/grid/story/grid-lab.toml + fixtures/grid/prepared-scale-benchmark.toml";
const HPA_STAR_CLUSTER_SIZE: usize = 8;

#[derive(Debug, Serialize)]
struct PreprocessedGridMultiQueryReport {
    format_version: u32,
    algorithm: String,
    baseline_algorithm: String,
    pack_id: String,
    manifest_path: String,
    captured_at_epoch_seconds: u64,
    evidence_role: String,
    amortization_claim: String,
    maps: Vec<MapGroupReport>,
}

#[derive(Debug, Serialize)]
struct MapGroupReport {
    map_id: String,
    family: String,
    width: usize,
    height: usize,
    query_count: usize,
    scenario_ids: Vec<String>,
    lanes: Vec<LaneMultiQueryReport>,
}

#[derive(Debug, Serialize)]
struct LaneMultiQueryReport {
    evidence_lane: String,
    builder_name: String,
    build_timing_ns: u128,
    online_astar_total_query_ns: u128,
    prepared_total_query_ns: u128,
    prepared_build_plus_queries_ns: u128,
    cost_matches_online_astar: bool,
    queries: Vec<QueryTimingReport>,
}

#[derive(Debug, Serialize)]
struct QueryTimingReport {
    scenario_id: String,
    online_astar_query_ns: u128,
    prepared_query_ns: u128,
    online_path_cost: Option<usize>,
    prepared_path_cost: Option<usize>,
    online_visited_nodes: usize,
    prepared_visited_nodes: usize,
    result_found: bool,
}

fn main() -> Result<(), Box<dyn Error>> {
    let (include_stress, output_path) = parse_args();
    capture_report_with_options(include_stress, &output_path)?;
    println!("{}", output_path.display());
    Ok(())
}

fn parse_args() -> (bool, PathBuf) {
    let mut args = env::args().skip(1);
    match args.next().as_deref() {
        Some("stress") => (
            true,
            args.next()
                .map(PathBuf::from)
                .unwrap_or_else(default_stress_output_path),
        ),
        Some(path) => (false, PathBuf::from(path)),
        None => (false, default_output_path()),
    }
}

/// Lab multi-query capture (default artifact).
pub fn capture_report(output_path: &Path) -> Result<(), Box<dyn Error>> {
    capture_report_with_options(false, output_path)
}

/// Optional stress multi-query amortization capture (open-field-128 + warehouse scale).
pub fn capture_report_with_options(
    include_stress: bool,
    output_path: &Path,
) -> Result<(), Box<dyn Error>> {
    let (pack_id, manifest_path, owned_scenarios) = if include_stress {
        let story = load_story_grid_lab_pack()?;
        let scale = load_prep_grid_scale_pack()?;
        let mut scenarios = story
            .scenarios
            .into_iter()
            .filter(|s| s.family == "story-open-field-stress")
            .collect::<Vec<_>>();
        scenarios.extend(scale.scenarios);
        (
            "prep-grid-stress-multi-query-v0".to_string(),
            STRESS_MANIFEST_PATH.to_string(),
            scenarios,
        )
    } else {
        let pack = load_story_grid_lab_pack()?;
        let scenarios = pack
            .scenarios
            .into_iter()
            .filter(|s| s.family != "story-open-field-stress")
            .collect::<Vec<_>>();
        (pack.pack_id, LAB_MANIFEST_PATH.to_string(), scenarios)
    };

    let selected: Vec<&BenchmarkScenario> = owned_scenarios.iter().collect();

    let mut by_map: BTreeMap<String, Vec<&BenchmarkScenario>> = BTreeMap::new();
    for scenario in selected {
        let map_id = scenario
            .map_id
            .clone()
            .unwrap_or_else(|| scenario.scenario_id.clone());
        by_map.entry(map_id).or_default().push(scenario);
    }

    let hpa = HPAStarBuilder::new(HPA_STAR_CLUSTER_SIZE)?;
    let mut maps = Vec::new();
    for (map_id, scenarios) in by_map {
        // Prefer multi-query maps (amortization signal).
        if scenarios.len() < 2 {
            continue;
        }
        let sample = scenarios[0];
        let lanes = vec![
            capture_lane(
                "pass-through-static-baseline",
                "static-prepared-grid",
                StaticPreparedGrid::builder(),
                &scenarios,
            )?,
            capture_lane("hpa-star-consumer", "hpa-star", hpa, &scenarios)?,
            capture_lane(
                "subgoal-graph-foundation",
                "subgoal-graph",
                SubgoalGraphBuilder::new(),
                &scenarios,
            )?,
        ];

        maps.push(MapGroupReport {
            map_id,
            family: sample.family.clone(),
            width: sample.width,
            height: sample.height,
            query_count: scenarios.len(),
            scenario_ids: scenarios.iter().map(|s| s.scenario_id.clone()).collect(),
            lanes,
        });
    }

    if maps.is_empty() {
        return Err("no multi-query story maps found for prep amortization capture".into());
    }

    let evidence_role = if include_stress {
        "story-stress-multi-query-amortization"
    } else {
        "story-lab-multi-query-amortization"
    };
    let amortization_claim = if include_stress {
        "build once per stress map_id (open-field-128 × 32 + warehouse-128×96 × 64); sum query timings vs online A*; candid S4 scale probe; no automatic acceleration claim"
    } else {
        "build once per map_id; sum query timings vs online A*; no automatic win claim on lab sizes"
    };

    let report = PreprocessedGridMultiQueryReport {
        format_version: 1,
        algorithm: "preprocessed-grid-multi-query".to_string(),
        baseline_algorithm: "astar".to_string(),
        pack_id,
        manifest_path,
        captured_at_epoch_seconds: SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs(),
        evidence_role: evidence_role.to_string(),
        amortization_claim: amortization_claim.to_string(),
        maps,
    };

    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(output_path, serde_json::to_string_pretty(&report)?)?;
    Ok(())
}

fn capture_lane(
    evidence_lane: &str,
    builder_name: &str,
    builder: impl PreprocessedGridBuilder,
    scenarios: &[&BenchmarkScenario],
) -> Result<LaneMultiQueryReport, Box<dyn Error>> {
    let grid = &scenarios[0].grid;
    let build_started = Instant::now();
    let prepared = builder.preprocess(grid)?;
    let build_timing_ns = build_started.elapsed().as_nanos();

    let mut queries = Vec::new();
    let mut online_total = 0u128;
    let mut prepared_total = 0u128;
    let mut costs_match = true;

    for scenario in scenarios {
        let online_started = Instant::now();
        let online = AStar.search(&scenario.grid, scenario.request)?;
        let online_ns = online_started.elapsed().as_nanos();

        let prepared_started = Instant::now();
        let prepared_result = prepared.search(scenario.request)?;
        let prepared_ns = prepared_started.elapsed().as_nanos();

        online_total += online_ns;
        prepared_total += prepared_ns;
        if online.cost() != prepared_result.cost()
            || online.is_found() != prepared_result.is_found()
        {
            costs_match = false;
        }

        queries.push(QueryTimingReport {
            scenario_id: scenario.scenario_id.clone(),
            online_astar_query_ns: online_ns,
            prepared_query_ns: prepared_ns,
            online_path_cost: online.cost(),
            prepared_path_cost: prepared_result.cost(),
            online_visited_nodes: online.visited_nodes(),
            prepared_visited_nodes: prepared_result.visited_nodes(),
            result_found: prepared_result.is_found(),
        });
    }

    Ok(LaneMultiQueryReport {
        evidence_lane: evidence_lane.to_string(),
        builder_name: builder_name.to_string(),
        build_timing_ns,
        online_astar_total_query_ns: online_total,
        prepared_total_query_ns: prepared_total,
        prepared_build_plus_queries_ns: build_timing_ns.saturating_add(prepared_total),
        cost_matches_online_astar: costs_match,
        queries,
    })
}

fn default_output_path() -> PathBuf {
    Path::new("target").join("condor")
        .join("benchmark-reports")
        .join("static-prepared-grid-story-multi-query-v0.json")
}

fn default_stress_output_path() -> PathBuf {
    Path::new("target").join("condor")
        .join("benchmark-reports")
        .join("static-prepared-grid-story-multi-query-stress-v0.json")
}
