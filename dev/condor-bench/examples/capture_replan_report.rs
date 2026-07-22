//! Capture dynamic-grid replanning (LPA*/D* Lite) evidence vs restart baselines.

use std::{
    error::Error,
    fs,
    path::{Path, PathBuf},
    time::{Instant, SystemTime, UNIX_EPOCH},
};

use condor::{
    DStarLite, FieldDStar, Grid, InterpolatedPath, InterpolatedPathOutcome,
    InterpolatedSearchError, InterpolatedSearchOutcome, InterpolatedSearchStats,
    LifelongPlanningAStar, Point, SearchRequest, best_fallback_interpolated_path,
    best_partial_interpolated_path, query_interpolated_grid,
    replanning::{
        GridReplanner, InterpolatedExpectedKind, InterpolatedGridReplanner,
        InterpolatedMovingGoalReplanner, InterpolatedSearchResult, InterpolatedTraversalCostModel,
        interpolated_path_cost,
    },
};
use condor_harness::replanning::{
    load_interpolated_fallback_replan_trace_pack, load_interpolated_moving_goal_replan_trace_pack,
    load_interpolated_partial_path_replan_trace_pack, load_interpolated_replan_trace_pack,
    load_replan_trace_pack,
};
use serde::Serialize;

fn interpolated_found(path: InterpolatedPath) -> InterpolatedSearchResult {
    Ok(InterpolatedSearchOutcome::found(
        InterpolatedPathOutcome::Found(path),
        InterpolatedSearchStats { visited_nodes: 0 },
    ))
}

fn interpolated_partial(path: InterpolatedPath) -> InterpolatedSearchResult {
    Ok(InterpolatedSearchOutcome::found(
        InterpolatedPathOutcome::PartialPath(path),
        InterpolatedSearchStats { visited_nodes: 0 },
    ))
}

fn interpolated_fallback(path: InterpolatedPath) -> InterpolatedSearchResult {
    Ok(InterpolatedSearchOutcome::found(
        InterpolatedPathOutcome::Fallback(path),
        InterpolatedSearchStats { visited_nodes: 0 },
    ))
}

fn interpolated_no_path() -> InterpolatedSearchResult {
    Ok(InterpolatedSearchOutcome::no_path(
        InterpolatedSearchStats { visited_nodes: 0 },
    ))
}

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
struct InterpolatedReplanReport {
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
    #[serde(skip_serializing_if = "Option::is_none")]
    goal_update: Option<[f64; 2]>,
}

fn main() -> Result<(), Box<dyn Error>> {
    let algorithm = capture_target_from_args();

    match algorithm {
        CaptureTarget::Integer(kind) => capture_integer_report(kind),
        CaptureTarget::Interpolated(kind) => capture_interpolated_report(kind),
    }
}

fn capture_integer_report(algorithm: ReplannerKind) -> Result<(), Box<dyn Error>> {
    let mut replanner = algorithm.into_replanner();
    let pack = load_replan_trace_pack()?;
    let pack_id = pack.pack_id.clone();

    let mut trace_reports = Vec::new();
    for trace in &pack.traces {
        let mut step_reports = Vec::new();
        let mut grid = Grid::new(trace.width, trace.height).expect("grid dimensions are valid");
        for blocked in &trace.initial_blocked {
            grid.set_cell(Point::new(blocked[0], blocked[1]), condor::Cell::Blocked)?;
        }

        let request = SearchRequest::new(
            Point::new(trace.initial_start[0], trace.initial_start[1]),
            Point::new(trace.initial_goal[0], trace.initial_goal[1]),
        );

        let start_time = Instant::now();
        let result = replanner.initialize(&grid, request)?;
        let duration = start_time.elapsed();

        step_reports.push(StepReport {
            step_index: 0,
            result_found: result.is_found(),
            path_cost: result.cost(),
            visited_nodes: result.stats().visited_nodes,
            duration_ns: duration.as_nanos(),
            is_repair: false,
        });

        for (i, step) in trace.steps.iter().enumerate().skip(1) {
            for cell_update in &step.cell_updates {
                replanner.update_cell(
                    Point::new(cell_update.point[0], cell_update.point[1]),
                    cell_update.cell.into(),
                );
            }
            for cost_update in &step.cost_updates {
                let _ = replanner.update_cost(
                    Point::new(cost_update.point[0], cost_update.point[1]),
                    cost_update.cost,
                );
            }

            let start_time = Instant::now();
            let result = replanner.replan()?;
            let duration = start_time.elapsed();

            step_reports.push(StepReport {
                step_index: i,
                result_found: result.is_found(),
                path_cost: result.cost(),
                visited_nodes: result.stats().visited_nodes,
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

fn capture_interpolated_report(kind: InterpolatedCaptureTarget) -> Result<(), Box<dyn Error>> {
    if matches!(
        kind,
        InterpolatedCaptureTarget::MovingGoalFoundation
            | InterpolatedCaptureTarget::FieldDStarMovingGoal
    ) {
        return capture_interpolated_moving_goal_report(kind);
    }

    if matches!(
        kind,
        InterpolatedCaptureTarget::PartialPathFoundation
            | InterpolatedCaptureTarget::FieldDStarPartialPath
    ) {
        return capture_interpolated_partial_path_report(kind);
    }

    if matches!(
        kind,
        InterpolatedCaptureTarget::FallbackFoundation
            | InterpolatedCaptureTarget::FieldDStarFallback
    ) {
        return capture_interpolated_fallback_report(kind);
    }

    let pack = load_interpolated_replan_trace_pack()?;
    let pack_id = pack.pack_id.clone();
    let mut trace_reports = Vec::new();

    for trace in &pack.traces {
        let mut grid = Grid::new(trace.width, trace.height).expect("grid dimensions are valid");
        for blocked in &trace.initial_blocked {
            grid.set_cell(Point::new(blocked[0], blocked[1]), condor::Cell::Blocked)?;
        }

        let request = trace.request();
        let mut step_reports = Vec::new();
        let mut replanner = kind.into_replanner();

        for (step_index, step) in trace.steps.iter().enumerate() {
            let (derived_cost, witness_points) = match kind {
                InterpolatedCaptureTarget::Foundation => {
                    if step_index > 0 {
                        for cell_update in &step.cell_updates {
                            grid.set_cell(
                                Point::new(cell_update.point[0], cell_update.point[1]),
                                cell_update.cell.into(),
                            )?;
                        }
                        for cost_update in &step.cost_updates {
                            let _ = grid.set_traversal_cost(
                                Point::new(cost_update.point[0], cost_update.point[1]),
                                cost_update.cost,
                            );
                        }
                    }

                    let _ = query_interpolated_grid(&grid, request);
                    let witness_path = step.witness_points();
                    let derived_cost = (!witness_path.is_empty())
                        .then(|| interpolated_path_cost(&grid, &witness_path, pack.cost_model))
                        .flatten();
                    (derived_cost, witness_path.len())
                }
                InterpolatedCaptureTarget::FieldDStar => {
                    let result = if step_index == 0 {
                        replanner
                            .as_mut()
                            .expect("field-d-star target needs a replanner")
                            .initialize(&grid, request)
                    } else {
                        for cell_update in &step.cell_updates {
                            let point = Point::new(cell_update.point[0], cell_update.point[1]);
                            let cell: condor::Cell = cell_update.cell.into();
                            grid.set_cell(point, cell)?;
                            replanner
                                .as_mut()
                                .expect("field-d-star target needs a replanner")
                                .update_cell(point, cell);
                        }
                        for cost_update in &step.cost_updates {
                            let point = Point::new(cost_update.point[0], cost_update.point[1]);
                            let _ = grid.set_traversal_cost(point, cost_update.cost);
                            let _ = replanner
                                .as_mut()
                                .expect("field-d-star target needs a replanner")
                                .update_cost(point, cost_update.cost);
                        }
                        replanner
                            .as_mut()
                            .expect("field-d-star target needs a replanner")
                            .replan()
                    };

                    result
                        .as_ref()
                        .ok()
                        .and_then(|outcome| outcome.path_outcome())
                        .map_or((None, 0), |outcome| {
                            (
                                interpolated_path_cost(
                                    &grid,
                                    outcome.path().points(),
                                    pack.cost_model,
                                ),
                                outcome.witness_points(),
                            )
                        })
                }
                InterpolatedCaptureTarget::MovingGoalFoundation => unreachable!(
                    "moving-goal foundation uses the dedicated moving-goal capture path"
                ),
                InterpolatedCaptureTarget::FieldDStarMovingGoal => unreachable!(
                    "moving-goal FieldDStar uses the dedicated moving-goal capture path"
                ),
                InterpolatedCaptureTarget::PartialPathFoundation => unreachable!(
                    "partial-path foundation uses the dedicated partial-path capture path"
                ),
                InterpolatedCaptureTarget::FieldDStarPartialPath => unreachable!(
                    "partial-path FieldDStar uses the dedicated partial-path capture path"
                ),
                InterpolatedCaptureTarget::FallbackFoundation => {
                    unreachable!("fallback foundation uses the dedicated fallback capture path")
                }
                InterpolatedCaptureTarget::FieldDStarFallback => {
                    unreachable!("fallback FieldDStar uses the dedicated fallback capture path")
                }
            };

            step_reports.push(InterpolatedStepReport {
                step_index,
                expected_kind: step.expected_kind,
                expected_cost: step.expected_cost,
                derived_cost,
                witness_points,
                goal_update: None,
            });
        }

        trace_reports.push(InterpolatedTraceReport {
            trace_id: trace.trace_id.clone(),
            steps: step_reports,
        });
    }

    let report = InterpolatedReplanReport {
        format_version: 1,
        surface: kind.output_stem().to_string(),
        cost_model: pack.cost_model,
        pack_id: pack_id.clone(),
        captured_at_epoch_seconds: SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs(),
        traces: trace_reports,
    };

    let output_path = Path::new("target").join("condor")
        .join("benchmark-reports")
        .join(format!("{}-{pack_id}.json", kind.output_stem()));

    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent)?;
    }

    let json = serde_json::to_string_pretty(&report)?;
    fs::write(&output_path, json)?;
    println!("{}", output_path.display());

    Ok(())
}

fn capture_interpolated_moving_goal_report(
    kind: InterpolatedCaptureTarget,
) -> Result<(), Box<dyn Error>> {
    let pack = load_interpolated_moving_goal_replan_trace_pack()?;
    let pack_id = pack.pack_id.clone();
    let mut trace_reports = Vec::new();

    for trace in &pack.traces {
        let mut grid = Grid::new(trace.width, trace.height).expect("grid dimensions are valid");
        for blocked in &trace.initial_blocked {
            grid.set_cell(Point::new(blocked[0], blocked[1]), condor::Cell::Blocked)?;
        }

        let mut request = trace.request();
        let mut step_reports = Vec::new();
        let mut replanner = kind.into_moving_goal_replanner();

        for (step_index, step) in trace.steps.iter().enumerate() {
            let (derived_cost, witness_points) = if let Some(replanner) = replanner.as_mut() {
                let result = if step_index == 0 {
                    replanner.initialize(&grid, request)
                } else {
                    for cell_update in &step.cell_updates {
                        let point = Point::new(cell_update.point[0], cell_update.point[1]);
                        let cell: condor::Cell = cell_update.cell.into();
                        grid.set_cell(point, cell)?;
                        replanner.update_cell(point, cell);
                    }
                    for cost_update in &step.cost_updates {
                        let point = Point::new(cost_update.point[0], cost_update.point[1]);
                        let _ = grid.set_traversal_cost(point, cost_update.cost);
                        let _ = replanner.update_cost(point, cost_update.cost);
                    }
                    if let Some(goal) = step.goal_point() {
                        request.goal = goal;
                        replanner.update_goal(goal);
                    }
                    replanner.replan()
                };

                let outcome = result
                    .as_ref()
                    .ok()
                    .and_then(|outcome| outcome.path_outcome());
                (
                    outcome.and_then(|outcome| outcome.derived_cost(&grid, pack.cost_model)),
                    outcome.map_or(0, |outcome| outcome.witness_points()),
                )
            } else {
                if step_index > 0 {
                    for cell_update in &step.cell_updates {
                        grid.set_cell(
                            Point::new(cell_update.point[0], cell_update.point[1]),
                            cell_update.cell.into(),
                        )?;
                    }
                    for cost_update in &step.cost_updates {
                        let _ = grid.set_traversal_cost(
                            Point::new(cost_update.point[0], cost_update.point[1]),
                            cost_update.cost,
                        );
                    }
                }

                if let Some(goal) = step.goal_point() {
                    request.goal = goal;
                }

                let _ = query_interpolated_grid(&grid, request);
                let witness_path = step.witness_points();
                let derived_cost = (!witness_path.is_empty())
                    .then(|| interpolated_path_cost(&grid, &witness_path, pack.cost_model))
                    .flatten();
                (derived_cost, witness_path.len())
            };

            step_reports.push(InterpolatedStepReport {
                step_index,
                expected_kind: step.expected_kind,
                expected_cost: step.expected_cost,
                derived_cost,
                witness_points,
                goal_update: step.goal_update,
            });
        }

        trace_reports.push(InterpolatedTraceReport {
            trace_id: trace.trace_id.clone(),
            steps: step_reports,
        });
    }

    let report = InterpolatedReplanReport {
        format_version: 1,
        surface: kind.output_stem().to_string(),
        cost_model: pack.cost_model,
        pack_id: pack_id.clone(),
        captured_at_epoch_seconds: SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs(),
        traces: trace_reports,
    };

    let output_path = Path::new("target").join("condor")
        .join("benchmark-reports")
        .join(format!("{}-{pack_id}.json", kind.output_stem()));

    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent)?;
    }

    let json = serde_json::to_string_pretty(&report)?;
    fs::write(&output_path, json)?;
    println!("{}", output_path.display());

    Ok(())
}

fn capture_interpolated_partial_path_report(
    kind: InterpolatedCaptureTarget,
) -> Result<(), Box<dyn Error>> {
    let pack = load_interpolated_partial_path_replan_trace_pack()?;
    let pack_id = pack.pack_id.clone();
    let mut trace_reports = Vec::new();

    for trace in &pack.traces {
        let mut grid = Grid::new(trace.width, trace.height).expect("grid dimensions are valid");
        for blocked in &trace.initial_blocked {
            grid.set_cell(Point::new(blocked[0], blocked[1]), condor::Cell::Blocked)?;
        }

        let mut request = trace.request();
        let mut step_reports = Vec::new();
        let mut replanner = kind.into_moving_goal_replanner();

        for (step_index, step) in trace.steps.iter().enumerate() {
            let result = if let Some(replanner) = replanner.as_mut() {
                if step_index == 0 {
                    replanner.initialize(&grid, request)
                } else {
                    for cell_update in &step.cell_updates {
                        let point = Point::new(cell_update.point[0], cell_update.point[1]);
                        let cell: condor::Cell = cell_update.cell.into();
                        grid.set_cell(point, cell)?;
                        replanner.update_cell(point, cell);
                    }
                    for cost_update in &step.cost_updates {
                        let point = Point::new(cost_update.point[0], cost_update.point[1]);
                        let _ = grid.set_traversal_cost(point, cost_update.cost);
                        let _ = replanner.update_cost(point, cost_update.cost);
                    }
                    if let Some(goal) = step.goal_point() {
                        request.goal = goal;
                        replanner.update_goal(goal);
                    }
                    replanner.replan()
                }
            } else {
                if step_index > 0 {
                    for cell_update in &step.cell_updates {
                        grid.set_cell(
                            Point::new(cell_update.point[0], cell_update.point[1]),
                            cell_update.cell.into(),
                        )?;
                    }
                    for cost_update in &step.cost_updates {
                        let _ = grid.set_traversal_cost(
                            Point::new(cost_update.point[0], cost_update.point[1]),
                            cost_update.cost,
                        );
                    }
                    if let Some(goal) = step.goal_point() {
                        request.goal = goal;
                    }
                }

                match query_interpolated_grid(&grid, request) {
                    condor::InterpolatedQueryResult::InvalidStart => {
                        Err(InterpolatedSearchError::InvalidStart {
                            point: request.start,
                        })
                    }
                    condor::InterpolatedQueryResult::InvalidGoal => {
                        Err(InterpolatedSearchError::InvalidGoal {
                            point: request.goal,
                        })
                    }
                    condor::InterpolatedQueryResult::Connected { .. } => {
                        let path = InterpolatedPath::from_points_on_grid(
                            &grid,
                            vec![request.start, request.goal],
                            pack.cost_model,
                        )
                        .expect(
                            "connected partial-path foundation capture should build a direct path",
                        );
                        interpolated_found(path)
                    }
                    condor::InterpolatedQueryResult::NoPath { .. } => {
                        match best_partial_interpolated_path(&grid, request, pack.cost_model)? {
                            Some(path) => interpolated_partial(path),
                            None => interpolated_no_path(),
                        }
                    }
                }
            };

            let outcome = result
                .as_ref()
                .ok()
                .and_then(|outcome| outcome.path_outcome());
            let derived_cost =
                outcome.and_then(|outcome| outcome.derived_cost(&grid, pack.cost_model));
            let witness_points = outcome.map_or(0, |outcome| outcome.witness_points());

            step_reports.push(InterpolatedStepReport {
                step_index,
                expected_kind: step.expected_kind,
                expected_cost: step.expected_cost,
                derived_cost,
                witness_points,
                goal_update: step.goal_update,
            });
        }

        trace_reports.push(InterpolatedTraceReport {
            trace_id: trace.trace_id.clone(),
            steps: step_reports,
        });
    }

    let report = InterpolatedReplanReport {
        format_version: 1,
        surface: kind.output_stem().to_string(),
        cost_model: pack.cost_model,
        pack_id: pack_id.clone(),
        captured_at_epoch_seconds: SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs(),
        traces: trace_reports,
    };

    let output_path = Path::new("target").join("condor")
        .join("benchmark-reports")
        .join(format!("{}-{pack_id}.json", kind.output_stem()));

    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent)?;
    }

    let json = serde_json::to_string_pretty(&report)?;
    fs::write(&output_path, json)?;
    println!("{}", output_path.display());

    Ok(())
}

fn capture_interpolated_fallback_report(
    kind: InterpolatedCaptureTarget,
) -> Result<(), Box<dyn Error>> {
    let pack = load_interpolated_fallback_replan_trace_pack()?;
    let pack_id = pack.pack_id.clone();
    let mut trace_reports = Vec::new();

    for trace in &pack.traces {
        let mut grid = Grid::new(trace.width, trace.height).expect("grid dimensions are valid");
        for blocked in &trace.initial_blocked {
            grid.set_cell(Point::new(blocked[0], blocked[1]), condor::Cell::Blocked)?;
        }

        let mut request = trace.request();
        let mut step_reports = Vec::new();
        let mut replanner = kind.into_moving_goal_replanner();

        for (step_index, step) in trace.steps.iter().enumerate() {
            let result = if let Some(replanner) = replanner.as_mut() {
                if step_index == 0 {
                    replanner.initialize(&grid, request)
                } else {
                    for cell_update in &step.cell_updates {
                        let point = Point::new(cell_update.point[0], cell_update.point[1]);
                        let cell: condor::Cell = cell_update.cell.into();
                        grid.set_cell(point, cell)?;
                        replanner.update_cell(point, cell);
                    }
                    for cost_update in &step.cost_updates {
                        let point = Point::new(cost_update.point[0], cost_update.point[1]);
                        let _ = grid.set_traversal_cost(point, cost_update.cost);
                        let _ = replanner.update_cost(point, cost_update.cost);
                    }
                    if let Some(goal) = step.goal_point() {
                        request.goal = goal;
                        replanner.update_goal(goal);
                    }
                    replanner.replan()
                }
            } else {
                if step_index > 0 {
                    for cell_update in &step.cell_updates {
                        grid.set_cell(
                            Point::new(cell_update.point[0], cell_update.point[1]),
                            cell_update.cell.into(),
                        )?;
                    }
                    for cost_update in &step.cost_updates {
                        let _ = grid.set_traversal_cost(
                            Point::new(cost_update.point[0], cost_update.point[1]),
                            cost_update.cost,
                        );
                    }
                    if let Some(goal) = step.goal_point() {
                        request.goal = goal;
                    }
                }

                match query_interpolated_grid(&grid, request) {
                    condor::InterpolatedQueryResult::InvalidStart => {
                        Err(InterpolatedSearchError::InvalidStart {
                            point: request.start,
                        })
                    }
                    condor::InterpolatedQueryResult::InvalidGoal => {
                        Err(InterpolatedSearchError::InvalidGoal {
                            point: request.goal,
                        })
                    }
                    condor::InterpolatedQueryResult::Connected { .. } => {
                        let path = InterpolatedPath::from_points_on_grid(
                            &grid,
                            vec![request.start, request.goal],
                            pack.cost_model,
                        )
                        .expect("connected fallback foundation capture should build a direct path");
                        interpolated_found(path)
                    }
                    condor::InterpolatedQueryResult::NoPath { .. } => {
                        if let Some(path) =
                            best_fallback_interpolated_path(&grid, request, pack.cost_model)?
                        {
                            interpolated_fallback(path)
                        } else {
                            match best_partial_interpolated_path(&grid, request, pack.cost_model)? {
                                Some(path) => interpolated_partial(path),
                                None => interpolated_no_path(),
                            }
                        }
                    }
                }
            };

            let outcome = result
                .as_ref()
                .ok()
                .and_then(|outcome| outcome.path_outcome());
            let derived_cost =
                outcome.and_then(|outcome| outcome.derived_cost(&grid, pack.cost_model));
            let witness_points = outcome.map_or(0, |outcome| outcome.witness_points());

            step_reports.push(InterpolatedStepReport {
                step_index,
                expected_kind: step.expected_kind,
                expected_cost: step.expected_cost,
                derived_cost,
                witness_points,
                goal_update: step.goal_update,
            });
        }

        trace_reports.push(InterpolatedTraceReport {
            trace_id: trace.trace_id.clone(),
            steps: step_reports,
        });
    }

    let report = InterpolatedReplanReport {
        format_version: 1,
        surface: kind.output_stem().to_string(),
        cost_model: pack.cost_model,
        pack_id: pack_id.clone(),
        captured_at_epoch_seconds: SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs(),
        traces: trace_reports,
    };

    let output_path = Path::new("target").join("condor")
        .join("benchmark-reports")
        .join(format!("{}-{pack_id}.json", kind.output_stem()));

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
enum InterpolatedCaptureTarget {
    Foundation,
    FieldDStar,
    MovingGoalFoundation,
    FieldDStarMovingGoal,
    PartialPathFoundation,
    FieldDStarPartialPath,
    FallbackFoundation,
    FieldDStarFallback,
}

impl InterpolatedCaptureTarget {
    fn output_stem(self) -> &'static str {
        match self {
            Self::Foundation => "interpolated-replanning-foundation",
            Self::FieldDStar => "field-d-star",
            Self::MovingGoalFoundation => "moving-goal-foundation",
            Self::FieldDStarMovingGoal => "field-d-star-moving-goal",
            Self::PartialPathFoundation => "partial-path-foundation",
            Self::FieldDStarPartialPath => "field-d-star-partial-path",
            Self::FallbackFoundation => "fallback-foundation",
            Self::FieldDStarFallback => "field-d-star-fallback",
        }
    }

    fn into_replanner(self) -> Option<Box<dyn InterpolatedGridReplanner>> {
        match self {
            Self::Foundation => None,
            Self::FieldDStar => Some(Box::new(FieldDStar::new())),
            Self::MovingGoalFoundation => None,
            Self::FieldDStarMovingGoal => None,
            Self::PartialPathFoundation => None,
            Self::FieldDStarPartialPath => None,
            Self::FallbackFoundation => None,
            Self::FieldDStarFallback => None,
        }
    }

    fn into_moving_goal_replanner(self) -> Option<Box<dyn InterpolatedMovingGoalReplanner>> {
        match self {
            Self::FieldDStarMovingGoal | Self::FieldDStarPartialPath | Self::FieldDStarFallback => {
                Some(Box::new(FieldDStar::new()))
            }
            Self::Foundation
            | Self::FieldDStar
            | Self::MovingGoalFoundation
            | Self::PartialPathFoundation
            | Self::FallbackFoundation => None,
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum CaptureTarget {
    Integer(ReplannerKind),
    Interpolated(InterpolatedCaptureTarget),
}

fn capture_target_from_args() -> CaptureTarget {
    let mut args = std::env::args();
    let _ = args.next();
    match args.next().as_deref() {
        None => CaptureTarget::Integer(ReplannerKind::LpaStar),
        Some("lpa-star") => CaptureTarget::Integer(ReplannerKind::LpaStar),
        Some("d-star-lite") => CaptureTarget::Integer(ReplannerKind::DStarLite),
        Some("interpolated-foundation") => {
            CaptureTarget::Interpolated(InterpolatedCaptureTarget::Foundation)
        }
        Some("field-d-star") => CaptureTarget::Interpolated(InterpolatedCaptureTarget::FieldDStar),
        Some("moving-goal-foundation") => {
            CaptureTarget::Interpolated(InterpolatedCaptureTarget::MovingGoalFoundation)
        }
        Some("field-d-star-moving-goal") => {
            CaptureTarget::Interpolated(InterpolatedCaptureTarget::FieldDStarMovingGoal)
        }
        Some("partial-path-foundation") => {
            CaptureTarget::Interpolated(InterpolatedCaptureTarget::PartialPathFoundation)
        }
        Some("field-d-star-partial-path") => {
            CaptureTarget::Interpolated(InterpolatedCaptureTarget::FieldDStarPartialPath)
        }
        Some("fallback-foundation") => {
            CaptureTarget::Interpolated(InterpolatedCaptureTarget::FallbackFoundation)
        }
        Some("field-d-star-fallback") => {
            CaptureTarget::Interpolated(InterpolatedCaptureTarget::FieldDStarFallback)
        }
        Some(other) => {
            panic!("unrecognized replanner '{other}'; usage: {}", usage());
        }
    }
}

fn output_path(algorithm_name: &str, pack_id: &str) -> PathBuf {
    Path::new("target").join("condor")
        .join("benchmark-reports")
        .join(format!("{}-{pack_id}.json", algorithm_name))
}

fn usage() -> &'static str {
    "cargo run --example capture_replan_report [lpa-star|d-star-lite|interpolated-foundation|field-d-star|moving-goal-foundation|field-d-star-moving-goal|partial-path-foundation|field-d-star-partial-path|fallback-foundation|field-d-star-fallback]"
}
