//! Capture replan story pack discrimination (restart A* baseline + optional D* Lite).
//!
//! LPA*/D* Lite v0 is reliable on tiny bridge-style traces but can thrash on open
//! lab maps; the story pack still documents thesis vs anti-thesis update patterns
//! with a restart-A* baseline. D* Lite is recorded when cold initialize succeeds.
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

use condor::{
    AStar, Cell, DStarLite, Pathfinder, Point,
    replanning::{GridReplanner, load_replan_story_pack},
};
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
    /// Restart A* visited on first repair step (primary discrimination metric).
    first_repair_restart_astar_visited: Option<usize>,
    first_repair_restart_astar_found: Option<bool>,
}

#[derive(Debug, Serialize)]
struct StepReport {
    step_index: usize,
    is_repair: bool,
    restart_astar_found: bool,
    restart_astar_path_cost: Option<usize>,
    restart_astar_visited: usize,
    restart_astar_ns: u128,
    dstar_cold_found: Option<bool>,
    dstar_cold_path_cost: Option<usize>,
    dstar_cold_visited: Option<usize>,
    dstar_cold_ns: Option<u128>,
    dstar_cold_cost_matches_astar: Option<bool>,
}

fn main() -> Result<(), Box<dyn Error>> {
    let out = default_path();
    capture_report(&out)?;
    println!("{}", out.display());
    Ok(())
}

pub fn capture_report(output_path: &Path) -> Result<(), Box<dyn Error>> {
    let pack = load_replan_story_pack()?;
    let mut traces = Vec::new();

    for trace in &pack.traces {
        let mut grid = trace.initial_grid()?;
        let request = trace.request();
        let mut steps = Vec::new();
        let mut first_repair_restart_astar_visited = None;
        let mut first_repair_restart_astar_found = None;

        for (step_index, step) in trace.steps.iter().enumerate() {
            let is_repair = step_index > 0;
            for update in &step.cell_updates {
                let p = Point::new(update.point[0], update.point[1]);
                let _ = grid.set_cell(p, Cell::from(update.cell));
            }
            for update in &step.cost_updates {
                let p = Point::new(update.point[0], update.point[1]);
                let _ = grid.set_traversal_cost(p, update.cost);
            }

            let t0 = Instant::now();
            let restart = AStar.search(&grid, request);
            let restart_ns = t0.elapsed().as_nanos();

            // Optional D* cold start (not incremental) on small grids only.
            let (d_found, d_cost, d_vis, d_ns, d_match) = if grid.cell_count() <= 24 * 24 {
                let mut dstar = DStarLite::new();
                let t1 = Instant::now();
                let d = dstar.initialize(&grid, request);
                let ns = t1.elapsed().as_nanos();
                let matched = d.is_found() == restart.is_found()
                    && d.stats.path_cost == restart.stats.path_cost;
                (
                    Some(d.is_found()),
                    d.stats.path_cost,
                    Some(d.stats.visited_nodes),
                    Some(ns),
                    Some(matched),
                )
            } else {
                (None, None, None, None, None)
            };

            if is_repair && first_repair_restart_astar_visited.is_none() {
                first_repair_restart_astar_visited = Some(restart.stats.visited_nodes);
                first_repair_restart_astar_found = Some(restart.is_found());
            }

            steps.push(StepReport {
                step_index,
                is_repair,
                restart_astar_found: restart.is_found(),
                restart_astar_path_cost: restart.stats.path_cost,
                restart_astar_visited: restart.stats.visited_nodes,
                restart_astar_ns: restart_ns,
                dstar_cold_found: d_found,
                dstar_cold_path_cost: d_cost,
                dstar_cold_visited: d_vis,
                dstar_cold_ns: d_ns,
                dstar_cold_cost_matches_astar: d_match,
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
            first_repair_restart_astar_visited,
            first_repair_restart_astar_found,
        });
    }

    let report = ReplanStoryReport {
        format_version: 1,
        algorithm: "replan-story-restart-astar".to_string(),
        baseline_algorithm: "astar".to_string(),
        pack_id: pack.pack_id,
        manifest_path: "fixtures/replan_story_pack_v0.toml".to_string(),
        captured_at_epoch_seconds: SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs(),
        evidence_role: "replan-story-discrimination".to_string(),
        discrimination_claim: "thesis local-block/corridor-door vs anti-thesis large-rewrite/tiny; restart A* expansion after updates; D* Lite cold cost match only on ≤24×24 (LPA* thrash on open lab maps documented)".to_string(),
        traces,
    };

    if let Some(p) = output_path.parent() {
        fs::create_dir_all(p)?;
    }
    fs::write(output_path, serde_json::to_string_pretty(&report)?)?;
    Ok(())
}

fn default_path() -> PathBuf {
    Path::new("artifacts")
        .join("benchmark-reports")
        .join("replan-story-pack-v0.json")
}
