use std::{
    error::Error,
    fs,
    path::{Path, PathBuf},
    time::{Instant, SystemTime, UNIX_EPOCH},
};

use condor::{
    DStarLite, Grid, LifelongPlanningAStar, Point, SearchRequest,
    load_interpolated_replan_trace_pack, load_replan_trace_pack, query_interpolated_grid,
    replanning::{
        GridReplanner, InterpolatedExpectedKind, InterpolatedTraversalCostModel,
        interpolated_path_cost,
    },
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

#[derive(Debug, Serialize)]
struct InterpolatedFoundationReport {
    format_version: u32,
    surface: String,
    cost_model: InterpolatedTraversalCostModel,
    pack_id: String,
    captured_at_epoch_seconds: u64,
    traces: Vec<InterpolatedTraceReport>,
}

#[derive(Debug, Serialize)]
struct InterpolatedTraceReport {
    trace_id: String,
    steps: Vec<InterpolatedStepReport>,
}

#[derive(Debug, Serialize)]
struct InterpolatedStepReport {
    step_index: usize,
    expected_kind: InterpolatedExpectedKind,
    expected_cost: Option<f64>,
    derived_cost: Option<f64>,
    witness_points: usize,
}

fn main() -> Result<(), Box<dyn Error>> {
    let algorithm = capture_target_from_args();

    match algorithm {
        CaptureTarget::Integer(kind) => capture_integer_report(kind),
        CaptureTarget::InterpolatedFoundation => capture_interpolated_foundation_report(),
    }
}

fn capture_integer_report(algorithm: ReplannerKind) -> Result<(), Box<dyn Error>> {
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

fn capture_interpolated_foundation_report() -> Result<(), Box<dyn Error>> {
    let pack = load_interpolated_replan_trace_pack()?;
    let pack_id = pack.pack_id.clone();
    let mut trace_reports = Vec::new();

    for trace in &pack.traces {
        let mut grid = Grid::new(trace.width, trace.height);
        for blocked in &trace.initial_blocked {
            grid.set_cell(Point::new(blocked[0], blocked[1]), condor::Cell::Blocked);
        }

        let request = trace.request();
        let mut step_reports = Vec::new();

        for (step_index, step) in trace.steps.iter().enumerate() {
            if step_index > 0 {
                for cell_update in &step.cell_updates {
                    grid.set_cell(
                        Point::new(cell_update.point[0], cell_update.point[1]),
                        cell_update.cell.into(),
                    );
                }
                for cost_update in &step.cost_updates {
                    grid.set_traversal_cost(
                        Point::new(cost_update.point[0], cost_update.point[1]),
                        cost_update.cost,
                    );
                }
            }

            let _ = query_interpolated_grid(&grid, request);
            let witness_points = step.witness_points();
            let derived_cost = (!witness_points.is_empty())
                .then(|| interpolated_path_cost(&grid, &witness_points, pack.cost_model))
                .flatten();

            step_reports.push(InterpolatedStepReport {
                step_index,
                expected_kind: step.expected_kind,
                expected_cost: step.expected_cost,
                derived_cost,
                witness_points: witness_points.len(),
            });
        }

        trace_reports.push(InterpolatedTraceReport {
            trace_id: trace.trace_id.clone(),
            steps: step_reports,
        });
    }

    let report = InterpolatedFoundationReport {
        format_version: 1,
        surface: "interpolated-replanning-foundation".to_string(),
        cost_model: pack.cost_model,
        pack_id: pack_id.clone(),
        captured_at_epoch_seconds: SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs(),
        traces: trace_reports,
    };

    let output_path = Path::new("artifacts")
        .join("benchmark-reports")
        .join(format!("interpolated-replanning-foundation-{pack_id}.json"));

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
    fn into_replanner(self) -> Box<dyn GridReplanner> {
        match self {
            Self::LpaStar => Box::new(LifelongPlanningAStar::new()),
            Self::DStarLite => Box::new(DStarLite::new()),
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum CaptureTarget {
    Integer(ReplannerKind),
    InterpolatedFoundation,
}

fn capture_target_from_args() -> CaptureTarget {
    let mut args = std::env::args();
    let _ = args.next();
    match args.next().as_deref() {
        None => CaptureTarget::Integer(ReplannerKind::LpaStar),
        Some("lpa-star") => CaptureTarget::Integer(ReplannerKind::LpaStar),
        Some("d-star-lite") => CaptureTarget::Integer(ReplannerKind::DStarLite),
        Some("interpolated-foundation") => CaptureTarget::InterpolatedFoundation,
        Some(other) => {
            panic!("unrecognized replanner '{other}'; usage: {}", usage());
        }
    }
}

fn output_path(algorithm_name: &str, pack_id: &str) -> PathBuf {
    Path::new("artifacts")
        .join("benchmark-reports")
        .join(format!("{}-{pack_id}.json", algorithm_name))
}

fn usage() -> &'static str {
    "cargo run --example capture_replan_report [lpa-star|d-star-lite|interpolated-foundation]"
}
