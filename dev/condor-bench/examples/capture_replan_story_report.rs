//! Compare D* Lite repairs with fresh A* searches on the replanning story pack.
//! The JSON report separates search time from the visited-node counts used
//! to score the first repair.
//!
//! ```sh
//! cargo run --example capture_replan_story_report
//! ```

use std::{
    error::Error,
    fs,
    path::{Path, PathBuf},
    time::{Instant, SystemTime, UNIX_EPOCH},
};

use condor::{AStar, Cell, DStarLite, Pathfinder, Point, replanning::GridReplanner};
use condor_harness::replanning::load_replan_story_pack;
use serde::Serialize;

#[derive(Debug, Serialize)]
struct ReplanStoryReport {
    format_version: u32,
    algorithm: String,
    baseline_algorithm: String,
    pack_id: String,
    manifest_path: String,
    captured_at_epoch_seconds: u64,
    evidence_role: String,
    discrimination_claim: String,
    traces: Vec<TraceReport>,
}

#[derive(Debug, Serialize)]
struct TraceReport {
    trace_id: String,
    family: String,
    role: String,
    thesis: bool,
    width: usize,
    height: usize,
    steps: Vec<StepReport>,
    first_repair_replan_visited: Option<usize>,
    first_repair_restart_astar_visited: Option<usize>,
    first_repair_costs_match: Option<bool>,
    first_repair_replan_wins: Option<bool>,
}

#[derive(Debug, Serialize)]
struct StepReport {
    step_index: usize,
    is_repair: bool,
    replan_found: bool,
    replan_path_cost: Option<usize>,
    replan_visited: usize,
    replan_ns: u128,
    restart_astar_found: bool,
    restart_astar_path_cost: Option<usize>,
    restart_astar_visited: usize,
    restart_astar_ns: u128,
    costs_match: bool,
}

fn main() -> Result<(), Box<dyn Error>> {
    let out = default_path();
    capture_report(&out)?;
    println!("{}", out.display());
    Ok(())
}

/// Write per-step results. A first-repair win requires a path of matching cost
/// with at most half as many visited nodes as a fresh A* search.
pub fn capture_report(output_path: &Path) -> Result<(), Box<dyn Error>> {
    let pack = load_replan_story_pack()?;
    let mut traces = Vec::new();

    for trace in &pack.traces {
        let mut grid = trace.initial_grid()?;
        let request = trace.request();
        let mut replanner = DStarLite::new();
        let mut steps = Vec::new();
        let mut first_repair_replan_visited = None;
        let mut first_repair_restart_astar_visited = None;
        let mut first_repair_costs_match = None;
        let mut first_repair_replan_wins = None;

        for (step_index, step) in trace.steps.iter().enumerate() {
            let is_repair = step_index > 0;
            for update in &step.cell_updates {
                let p = Point::new(update.point[0], update.point[1]);
                let cell = Cell::from(update.cell);
                let _ = grid.set_cell(p, cell);
                if is_repair {
                    replanner.update_cell(p, cell);
                }
            }
            for update in &step.cost_updates {
                let p = Point::new(update.point[0], update.point[1]);
                let _ = grid.set_traversal_cost(p, update.cost);
                if is_repair {
                    let _ = replanner.update_cost(p, update.cost);
                }
            }

            let t0 = Instant::now();
            let replan_result = if is_repair {
                replanner.replan()
            } else {
                replanner.initialize(&grid, request)
            }?;
            let replan_ns = t0.elapsed().as_nanos();

            let t0 = Instant::now();
            let restart = AStar.search(&grid, request)?;
            let restart_ns = t0.elapsed().as_nanos();

            let costs_match = replan_result.is_found() == restart.is_found()
                && replan_result.cost() == restart.cost();

            if is_repair && first_repair_replan_visited.is_none() {
                first_repair_replan_visited = Some(replan_result.stats().visited_nodes);
                first_repair_restart_astar_visited = Some(restart.stats().visited_nodes);
                first_repair_costs_match = Some(costs_match);
                first_repair_replan_wins = Some(
                    costs_match
                        && replan_result.is_found()
                        && replan_result.stats().visited_nodes * 2
                            <= restart.stats().visited_nodes.max(1),
                );
            }

            steps.push(StepReport {
                step_index,
                is_repair,
                replan_found: replan_result.is_found(),
                replan_path_cost: replan_result.cost(),
                replan_visited: replan_result.stats().visited_nodes,
                replan_ns,
                restart_astar_found: restart.is_found(),
                restart_astar_path_cost: restart.cost(),
                restart_astar_visited: restart.stats().visited_nodes,
                restart_astar_ns: restart_ns,
                costs_match,
            });
        }

        traces.push(TraceReport {
            trace_id: trace.trace_id.clone(),
            family: trace.family.clone(),
            role: trace.role.clone(),
            thesis: trace.thesis,
            width: trace.width,
            height: trace.height,
            steps,
            first_repair_replan_visited,
            first_repair_restart_astar_visited,
            first_repair_costs_match,
            first_repair_replan_wins,
        });
    }

    let report = ReplanStoryReport {
        format_version: 1,
        algorithm: "d-star-lite".to_string(),
        baseline_algorithm: "astar-restart".to_string(),
        pack_id: pack.pack_id,
        manifest_path: "fixtures/grid/replanning/story-corpus.toml".to_string(),
        captured_at_epoch_seconds: SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs(),
        evidence_role: "replan-story-discrimination".to_string(),
        discrimination_claim: "incremental D* Lite replan vs restart A*; local-block thesis wins on visited when costs match; large-rewrite/tiny anti-thesis have no required win".to_string(),
        traces,
    };

    if let Some(p) = output_path.parent() {
        fs::create_dir_all(p)?;
    }
    fs::write(output_path, serde_json::to_string_pretty(&report)?)?;
    Ok(())
}

fn default_path() -> PathBuf {
    condor_bench::output::report_output_path("replan-story-pack-v0")
}
