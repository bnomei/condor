//! Replay cell and portal updates from the dynamic navmesh trace pack.
//! For each update, the JSON report pairs expected and observed query results
//! on the raw and rebuilt prepared meshes with the rebuild status.

use std::{
    error::Error,
    fs,
    time::{SystemTime, UNIX_EPOCH},
};

use condor::{
    DynamicNavmeshUpdate, DynamicPreparedNavmeshQuery, PreparedNavmesh,
    StaticPreparedNavmeshBuilder,
};
use condor_bench::output::report_output_path;
use condor_harness::navmesh::{
    DynamicNavmeshQueryExpectation, load_dynamic_navmesh_update_trace_pack,
};
use serde::Serialize;

#[derive(Debug, Serialize)]
struct DynamicNavmeshReport {
    format_version: u32,
    surface: String,
    pack_id: String,
    captured_at_epoch_seconds: u64,
    traces: Vec<TraceReport>,
}

#[derive(Debug, Serialize)]
struct TraceReport {
    trace_id: String,
    family: String,
    steps: Vec<StepReport>,
}

#[derive(Debug, Serialize)]
struct StepReport {
    step_id: String,
    update: UpdateReport,
    prepared_stale_after_update: bool,
    expected_raw_result: QueryResultReport,
    actual_raw_result: QueryResultReport,
    expected_rebuilt_prepared_result: QueryResultReport,
    actual_rebuilt_prepared_result: QueryResultReport,
    rebuild_status: String,
}

#[derive(Debug, Serialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
enum UpdateReport {
    SetCellEnabled {
        cell_id: String,
        enabled: bool,
    },
    SetPortalEnabled {
        left_cell_id: String,
        right_cell_id: String,
        enabled: bool,
    },
}

#[derive(Debug, Serialize)]
struct QueryResultReport {
    kind: String,
    start_cell_id: Option<String>,
    goal_cell_id: Option<String>,
}

fn main() -> Result<(), Box<dyn Error>> {
    let pack = load_dynamic_navmesh_update_trace_pack()?;
    let builder = StaticPreparedNavmeshBuilder;
    let mut traces = Vec::new();

    for trace in &pack.traces {
        let mut state = trace.initial_state()?;
        let mut steps = Vec::new();

        for step in &trace.steps {
            let result = DynamicPreparedNavmeshQuery::run(
                &mut state,
                [step.update.clone()],
                trace.query,
                &builder,
            )?;
            let actual_raw = DynamicNavmeshQueryExpectation::from_result(
                &result.materialized_navmesh,
                result.raw_result,
            );
            let actual_rebuilt_prepared = DynamicNavmeshQueryExpectation::from_result(
                result.prepared_navmesh.navmesh(),
                result.rebuilt_prepared_result,
            );

            steps.push(StepReport {
                step_id: step.step_id.clone(),
                update: update_report(&step.update),
                prepared_stale_after_update: result.metadata.prepared_stale_after_updates,
                expected_raw_result: query_report(&step.expected_raw_result),
                actual_raw_result: query_report(&actual_raw),
                expected_rebuilt_prepared_result: query_report(
                    &step.expected_rebuilt_prepared_result,
                ),
                actual_rebuilt_prepared_result: query_report(&actual_rebuilt_prepared),
                rebuild_status: result.metadata.rebuild_status.as_str().to_string(),
            });
        }

        traces.push(TraceReport {
            trace_id: trace.trace_id.clone(),
            family: trace.family.clone(),
            steps,
        });
    }

    let report = DynamicNavmeshReport {
        format_version: 1,
        surface: "dynamic-navmesh-update-foundation".to_string(),
        pack_id: pack.pack_id.clone(),
        captured_at_epoch_seconds: SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs(),
        traces,
    };

    let output_path = report_output_path(&format!(
        "dynamic-navmesh-update-foundation-{}",
        pack.pack_id
    ));

    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent)?;
    }

    fs::write(&output_path, serde_json::to_string_pretty(&report)?)?;
    println!("{}", output_path.display());

    Ok(())
}

fn update_report(update: &DynamicNavmeshUpdate) -> UpdateReport {
    match update {
        DynamicNavmeshUpdate::SetCellEnabled { cell_id, enabled } => UpdateReport::SetCellEnabled {
            cell_id: cell_id.clone(),
            enabled: *enabled,
        },
        DynamicNavmeshUpdate::SetPortalEnabled {
            left_cell_id,
            right_cell_id,
            enabled,
        } => UpdateReport::SetPortalEnabled {
            left_cell_id: left_cell_id.clone(),
            right_cell_id: right_cell_id.clone(),
            enabled: *enabled,
        },
    }
}

fn query_report(expectation: &DynamicNavmeshQueryExpectation) -> QueryResultReport {
    QueryResultReport {
        kind: format!("{:?}", expectation.kind),
        start_cell_id: expectation.start_cell_id.clone(),
        goal_cell_id: expectation.goal_cell_id.clone(),
    }
}
