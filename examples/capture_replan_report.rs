use std::{
    error::Error,
    fs,
    path::{Path, PathBuf},
    time::{Instant, SystemTime, UNIX_EPOCH},
};

use condor::{
    DStarLite, Grid, LifelongPlanningAStar, Point, SearchRequest, load_replan_trace_pack,
    replanning::GridReplanner,
};
use serde::Serialize;

#[derive(Debug, Serialize)]
struct ReplanReport {
    format_version: u32,
    algorithm: String,
    pack_id: String,
    captured_at_epoch_seconds: u64,
    traces: Vec<TraceReport>,
}

#[derive(Debug, Serialize)]
struct TraceReport {
    trace_id: String,
    steps: Vec<StepReport>,
}

#[derive(Debug, Serialize)]
struct StepReport {
    step_index: usize,
    result_found: bool,
    path_cost: Option<usize>,
    visited_nodes: usize,
    duration_ns: u128,
    is_repair: bool,
}

fn main() -> Result<(), Box<dyn Error>> {
    let algorithm = algorithm_from_args();
    let mut replanner = algorithm.into_replanner();

    let pack = load_replan_trace_pack()?;
    let pack_id = pack.pack_id.clone();

    let mut trace_reports = Vec::new();
    for trace in &pack.traces {
        let mut step_reports = Vec::new();
        let mut grid = Grid::new(trace.width, trace.height);
        for blocked in &trace.initial_blocked {
            grid.set_cell(Point::new(blocked[0], blocked[1]), condor::Cell::Blocked);
        }

        let request = SearchRequest::new(
            Point::new(trace.initial_start[0], trace.initial_start[1]),
            Point::new(trace.initial_goal[0], trace.initial_goal[1]),
        );

        // Cold start
        let start_time = Instant::now();
        let result = replanner.initialize(&grid, request);
        let duration = start_time.elapsed();

        step_reports.push(StepReport {
            step_index: 0,
            result_found: result.is_found(),
            path_cost: result.stats.path_cost,
            visited_nodes: result.stats.visited_nodes,
            duration_ns: duration.as_nanos(),
            is_repair: false,
        });

        // Repairs
        for (i, step) in trace.steps.iter().enumerate().skip(1) {
            for cell_update in &step.cell_updates {
                replanner.update_cell(
                    Point::new(cell_update.point[0], cell_update.point[1]),
                    cell_update.cell.into(),
                );
            }
            for cost_update in &step.cost_updates {
                replanner.update_cost(
                    Point::new(cost_update.point[0], cost_update.point[1]),
                    cost_update.cost,
                );
            }

            let start_time = Instant::now();
            let result = replanner.replan();
            let duration = start_time.elapsed();

            step_reports.push(StepReport {
                step_index: i,
                result_found: result.is_found(),
                path_cost: result.stats.path_cost,
                visited_nodes: result.stats.visited_nodes,
                duration_ns: duration.as_nanos(),
                is_repair: true,
            });
        }

        trace_reports.push(TraceReport {
            trace_id: trace.trace_id.clone(),
            steps: step_reports,
        });
    }

    let report = ReplanReport {
        format_version: 1,
        algorithm: replanner.name().to_string(),
        pack_id: pack_id.clone(),
        captured_at_epoch_seconds: SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs(),
        traces: trace_reports,
    };

    let output_path = output_path(replanner.name(), &pack_id);

    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent)?;
    }

    let json = serde_json::to_string_pretty(&report)?;
    fs::write(&output_path, json)?;
    println!("{}", output_path.display());

    Ok(())
}

#[derive(Debug, Clone, Copy)]
enum ReplannerKind {
    LpaStar,
    DStarLite,
}

impl ReplannerKind {
    fn from_args() -> Self {
        let mut args = std::env::args();
        let _ = args.next();
        match args.next().as_deref() {
            None => Self::LpaStar,
            Some("lpa-star") => Self::LpaStar,
            Some("d-star-lite") => Self::DStarLite,
            Some(other) => {
                panic!("unrecognized replanner '{other}'; usage: {}", usage());
            }
        }
    }

    fn into_replanner(self) -> Box<dyn GridReplanner> {
        match self {
            Self::LpaStar => Box::new(LifelongPlanningAStar::new()),
            Self::DStarLite => Box::new(DStarLite::new()),
        }
    }
}

fn algorithm_from_args() -> ReplannerKind {
    ReplannerKind::from_args()
}

fn output_path(algorithm_name: &str, pack_id: &str) -> PathBuf {
    Path::new("artifacts")
        .join("benchmark-reports")
        .join(format!("{}-{pack_id}.json", algorithm_name))
}

fn usage() -> &'static str {
    "cargo run --example capture_replan_report [lpa-star|d-star-lite]"
}
