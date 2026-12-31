//! Compare a shared flow field with independent A* searches in each story
//! scenario. All agents have the same goal; the capture does not check for
//! collisions between agents.
//!
//! ```sh
//! cargo run --example capture_flow_field_report
//! ```

use std::{
    error::Error,
    fs,
    path::{Path, PathBuf},
    time::{Instant, SystemTime, UNIX_EPOCH},
};

use condor::{AStar, FlowFieldBuilder, Pathfinder, SearchRequest};
use condor_harness::flow_field::load_flow_field_story_pack;
use serde::Serialize;

#[derive(Debug, Serialize)]
struct FlowFieldReport {
    format_version: u32,
    algorithm: String,
    pack_id: String,
    manifest_path: String,
    captured_at_epoch_seconds: u64,
    evidence_role: String,
    amortization_claim: String,
    scenarios: Vec<ScenarioReport>,
}

#[derive(Debug, Serialize)]
struct ScenarioReport {
    scenario_id: String,
    family: String,
    map_id: String,
    thesis: bool,
    width: usize,
    height: usize,
    agent_count: usize,
    build_timing_ns: u128,
    flow_sample_total_ns: u128,
    online_astar_total_ns: u128,
    flow_build_plus_samples_ns: u128,
    all_flow_paths_found: bool,
    all_astar_paths_found: bool,
    all_path_costs_match: bool,
    flow_path_cost_sum: u64,
    astar_path_cost_sum: u64,
}

fn main() -> Result<(), Box<dyn Error>> {
    let output = default_output_path();
    capture_report(&output)?;
    println!("{}", output.display());
    Ok(())
}

/// Write JSON totals for field construction, path sampling and online A*.
/// The cost agreement flag also requires matching reachability at every start.
pub fn capture_report(output_path: &Path) -> Result<(), Box<dyn Error>> {
    let pack = load_flow_field_story_pack()?;
    let builder = FlowFieldBuilder::new();
    let mut scenarios = Vec::new();

    for scenario in &pack.scenarios {
        let build_started = Instant::now();
        let field = builder.preprocess(&scenario.grid, scenario.goal)?;
        let build_timing_ns = build_started.elapsed().as_nanos();

        let mut flow_total = 0u128;
        let mut astar_total = 0u128;
        let mut all_flow = true;
        let mut all_astar = true;
        let mut all_costs = true;
        let mut flow_cost_sum = 0u64;
        let mut astar_cost_sum = 0u64;

        for &start in &scenario.agent_starts {
            let t = Instant::now();
            let flow = field.sample_path(start)?;
            flow_total += t.elapsed().as_nanos();
            all_flow &= flow.is_found();
            if let Some(c) = flow.cost() {
                flow_cost_sum = flow_cost_sum.saturating_add(c as u64);
            }

            let t = Instant::now();
            let online = AStar.search(&scenario.grid, SearchRequest::new(start, scenario.goal))?;
            astar_total += t.elapsed().as_nanos();
            all_astar &= online.is_found();
            if let Some(c) = online.cost() {
                astar_cost_sum = astar_cost_sum.saturating_add(c as u64);
            }
            if flow.is_found() != online.is_found() || flow.cost() != online.cost() {
                all_costs = false;
            }
        }

        scenarios.push(ScenarioReport {
            scenario_id: scenario.scenario_id.clone(),
            family: scenario.family.clone(),
            map_id: scenario.map_id.clone(),
            thesis: scenario.thesis,
            width: scenario.width,
            height: scenario.height,
            agent_count: scenario.agent_starts.len(),
            build_timing_ns,
            flow_sample_total_ns: flow_total,
            online_astar_total_ns: astar_total,
            flow_build_plus_samples_ns: build_timing_ns.saturating_add(flow_total),
            all_flow_paths_found: all_flow,
            all_astar_paths_found: all_astar,
            all_path_costs_match: all_costs,
            flow_path_cost_sum: flow_cost_sum,
            astar_path_cost_sum: astar_cost_sum,
        });
    }

    let report = FlowFieldReport {
        format_version: 1,
        algorithm: "flow-field".to_string(),
        pack_id: pack.pack_id,
        manifest_path: "fixtures/grid/flow-field-story.toml".to_string(),
        captured_at_epoch_seconds: SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs(),
        evidence_role: "flow-field-same-goal-amortization".to_string(),
        amortization_claim: "build once per goal; N samples vs N×A*; not MAPF; N=1 anti-thesis; N=10 often loses; no automatic acceleration claim".to_string(),
        scenarios,
    };

    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(output_path, serde_json::to_string_pretty(&report)?)?;
    Ok(())
}

fn default_output_path() -> PathBuf {
    condor_bench::output::report_output_path("flow-field-story-v0")
}
