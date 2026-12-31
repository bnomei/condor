//! Write multi-agent pathfinding (MAPF) validation results to stdout as JSON.
//! The report covers every fixture plan and includes starter planner results
//! only for the `planner` slice.

use std::error::Error;

use condor::{
    MapfConflict,
    mapf::{MapfStarterPlanner, MapfStarterPlannerFailure, MapfStarterPlannerOutcome},
};
use condor_harness::mapf::load_mapf_fixture_pack;
use serde::Serialize;

#[derive(Debug, Serialize)]
struct MapfValidationCapture {
    format_version: u32,
    pack_id: String,
    manifest_path: String,
    starter_planner: MapfStarterPlannerRow,
    planner_runs: Vec<MapfPlannerRunRow>,
    fixtures: Vec<MapfFixtureRow>,
}

#[derive(Debug, Serialize)]
struct MapfStarterPlannerRow {
    label: String,
    max_timesteps: usize,
    caveat: String,
}

#[derive(Debug, Serialize)]
struct MapfFixtureRow {
    fixture_id: String,
    evidence_role: String,
    agent_count: usize,
    grid_width: usize,
    grid_height: usize,
    valid: bool,
    conflict_count: usize,
    conflicts: Vec<MapfConflictRow>,
    makespan: usize,
    sum_of_costs: usize,
    provenance: MapfProvenanceRow,
}

#[derive(Debug, Serialize)]
struct MapfPlannerRunRow {
    fixture_id: String,
    evidence_role: String,
    solved: bool,
    valid_when_solved: Option<bool>,
    failure: Option<String>,
    makespan: Option<usize>,
    sum_of_costs: Option<usize>,
}

#[derive(Debug, Serialize)]
struct MapfConflictRow {
    kind: String,
    timestep: Option<usize>,
    agents: Vec<String>,
}

#[derive(Debug, Serialize)]
struct MapfProvenanceRow {
    source_name: String,
    derivation_mode: String,
    note: String,
}

fn main() -> Result<(), Box<dyn Error>> {
    let pack = load_mapf_fixture_pack()?;
    let starter_planner = MapfStarterPlanner::default();
    let mut fixtures = Vec::new();
    let mut planner_runs = Vec::new();

    for fixture in &pack.fixtures {
        let report = fixture.problem.validate_plan(&fixture.plan);
        if fixture.slice == "planner" {
            planner_runs.push(planner_run_row(
                &fixture.fixture_id,
                starter_planner.plan(&fixture.problem),
            ));
        }
        fixtures.push(MapfFixtureRow {
            fixture_id: fixture.fixture_id.clone(),
            evidence_role: "validation-only".to_string(),
            agent_count: fixture.problem.agents.len(),
            grid_width: fixture.problem.grid.width(),
            grid_height: fixture.problem.grid.height(),
            valid: report.valid,
            conflict_count: report.conflicts.len(),
            conflicts: report.conflicts.iter().map(conflict_row).collect(),
            makespan: report.metrics.makespan,
            sum_of_costs: report.metrics.sum_of_costs,
            provenance: MapfProvenanceRow {
                source_name: fixture.provenance.source_name.clone(),
                derivation_mode: fixture.provenance.derivation_mode.clone(),
                note: fixture.provenance.note.clone(),
            },
        });
    }

    let capture = MapfValidationCapture {
        format_version: 1,
        pack_id: pack.pack_id,
        manifest_path: "fixtures/grid/mapf-conformance.toml".to_string(),
        starter_planner: MapfStarterPlannerRow {
            label: "fixed-order reservation-table starter baseline".to_string(),
            max_timesteps: starter_planner.max_timesteps(),
            caveat: "bounded baseline only; not complete, optimal, or benchmark-comparable"
                .to_string(),
        },
        planner_runs,
        fixtures,
    };

    println!("{}", serde_json::to_string_pretty(&capture)?);
    Ok(())
}

fn planner_run_row(
    fixture_id: &str,
    result: condor::mapf::MapfStarterPlannerResult,
) -> MapfPlannerRunRow {
    match result.outcome {
        MapfStarterPlannerOutcome::Solved { validation, .. } => MapfPlannerRunRow {
            fixture_id: fixture_id.to_string(),
            evidence_role: "planner-owned".to_string(),
            solved: true,
            valid_when_solved: Some(validation.valid),
            failure: None,
            makespan: Some(validation.metrics.makespan),
            sum_of_costs: Some(validation.metrics.sum_of_costs),
        },
        MapfStarterPlannerOutcome::Failed { reason, .. } => MapfPlannerRunRow {
            fixture_id: fixture_id.to_string(),
            evidence_role: "planner-owned".to_string(),
            solved: false,
            valid_when_solved: None,
            failure: Some(planner_failure_label(&reason).to_string()),
            makespan: None,
            sum_of_costs: None,
        },
    }
}

fn planner_failure_label(reason: &MapfStarterPlannerFailure) -> &'static str {
    match reason {
        MapfStarterPlannerFailure::InvalidStart { .. } => "invalid-start",
        MapfStarterPlannerFailure::InvalidGoal { .. } => "invalid-goal",
        MapfStarterPlannerFailure::StartReserved { .. } => "start-reserved",
        MapfStarterPlannerFailure::NoPathWithinHorizon { .. } => "no-path-within-horizon",
        MapfStarterPlannerFailure::UnvalidatedPlan { .. } => "unvalidated-plan",
    }
}

fn conflict_row(conflict: &MapfConflict) -> MapfConflictRow {
    match conflict {
        MapfConflict::InvalidStart { agent_id, .. }
        | MapfConflict::InvalidGoal { agent_id, .. }
        | MapfConflict::EmptyAgentPath { agent_id }
        | MapfConflict::MissingAgentPath { agent_id }
        | MapfConflict::UnknownAgentPath { agent_id }
        | MapfConflict::DuplicateAgentPath { agent_id }
        | MapfConflict::StartMismatch { agent_id, .. }
        | MapfConflict::OutOfBoundsCell { agent_id, .. }
        | MapfConflict::BlockedCell { agent_id, .. }
        | MapfConflict::IllegalTransition { agent_id, .. }
        | MapfConflict::GoalNotReached { agent_id, .. }
        | MapfConflict::GoalDeparted { agent_id, .. } => MapfConflictRow {
            kind: conflict.kind().to_string(),
            timestep: conflict_timestep(conflict),
            agents: vec![agent_id.clone()],
        },
        MapfConflict::Vertex {
            timestep,
            agent_ids,
            ..
        } => MapfConflictRow {
            kind: conflict.kind().to_string(),
            timestep: Some(*timestep),
            agents: agent_ids.clone(),
        },
        MapfConflict::EdgeSwap {
            timestep,
            agent_a,
            agent_b,
            ..
        } => MapfConflictRow {
            kind: conflict.kind().to_string(),
            timestep: Some(*timestep),
            agents: vec![agent_a.clone(), agent_b.clone()],
        },
    }
}

fn conflict_timestep(conflict: &MapfConflict) -> Option<usize> {
    match conflict {
        MapfConflict::OutOfBoundsCell { timestep, .. }
        | MapfConflict::BlockedCell { timestep, .. }
        | MapfConflict::IllegalTransition { timestep, .. }
        | MapfConflict::GoalDeparted { timestep, .. } => Some(*timestep),
        _ => None,
    }
}
