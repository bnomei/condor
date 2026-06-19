use std::error::Error;

use condor::{MapfConflict, load_mapf_fixture_pack, mapf::MapfStarterPlanner};
use serde::Serialize;

#[derive(Debug, Serialize)]
struct MapfValidationCapture {
    format_version: u32,
    pack_id: String,
    manifest_path: String,
    starter_planner: MapfStarterPlannerRow,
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

    for fixture in &pack.fixtures {
        let report = fixture.problem.validate_plan(&fixture.plan);
        fixtures.push(MapfFixtureRow {
            fixture_id: fixture.fixture_id.clone(),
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
        manifest_path: "fixtures/mapf_fixture_pack_v0.toml".to_string(),
        starter_planner: MapfStarterPlannerRow {
            label: "fixed-order reservation-table starter baseline".to_string(),
            max_timesteps: starter_planner.max_timesteps(),
            caveat: "bounded baseline only; not complete, optimal, or benchmark-comparable"
                .to_string(),
        },
        fixtures,
    };

    println!("{}", serde_json::to_string_pretty(&capture)?);
    Ok(())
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
        | MapfConflict::IllegalTransition { agent_id, .. } => MapfConflictRow {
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
        | MapfConflict::IllegalTransition { timestep, .. } => Some(*timestep),
        _ => None,
    }
}
