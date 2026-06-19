//! Solver-independent multi-agent pathfinding model and validation.

use std::{collections::BTreeMap, error::Error};

use serde::Deserialize;

use crate::{Cell, Grid, Point};

const MAPF_MANIFEST: &str = include_str!("../fixtures/mapf_fixture_pack_v0.toml");

/// One MAPF agent with a static start and goal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapfAgent {
    pub agent_id: String,
    pub start: Point,
    pub goal: Point,
}

impl MapfAgent {
    #[must_use]
    pub fn new(agent_id: impl Into<String>, start: Point, goal: Point) -> Self {
        Self {
            agent_id: agent_id.into(),
            start,
            goal,
        }
    }
}

/// Objective label used by the MAPF validation foundation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MapfObjective {
    Makespan,
    SumOfCosts,
}

impl MapfObjective {
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Makespan => "makespan",
            Self::SumOfCosts => "sum-of-costs",
        }
    }
}

/// Static-grid MAPF problem definition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapfProblem {
    pub problem_id: String,
    pub grid: Grid,
    pub agents: Vec<MapfAgent>,
    pub objective: MapfObjective,
}

impl MapfProblem {
    #[must_use]
    pub fn validate_plan(&self, plan: &MapfPlan) -> MapfValidationReport {
        validate_mapf_plan(self, plan)
    }
}

/// Time-indexed path for one agent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapfAgentPath {
    pub agent_id: String,
    pub positions: Vec<Point>,
}

impl MapfAgentPath {
    #[must_use]
    pub fn new(agent_id: impl Into<String>, positions: Vec<Point>) -> Self {
        Self {
            agent_id: agent_id.into(),
            positions,
        }
    }
}

/// Time-stepped multi-agent plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapfPlan {
    pub agent_paths: Vec<MapfAgentPath>,
}

impl MapfPlan {
    #[must_use]
    pub fn new(agent_paths: Vec<MapfAgentPath>) -> Self {
        Self { agent_paths }
    }
}

/// Validation issue or conflict found in a MAPF plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MapfConflict {
    InvalidStart {
        agent_id: String,
        point: Point,
    },
    InvalidGoal {
        agent_id: String,
        point: Point,
    },
    EmptyAgentPath {
        agent_id: String,
    },
    MissingAgentPath {
        agent_id: String,
    },
    UnknownAgentPath {
        agent_id: String,
    },
    DuplicateAgentPath {
        agent_id: String,
    },
    StartMismatch {
        agent_id: String,
        expected: Point,
        actual: Point,
    },
    OutOfBoundsCell {
        agent_id: String,
        timestep: usize,
        point: Point,
    },
    BlockedCell {
        agent_id: String,
        timestep: usize,
        point: Point,
    },
    IllegalTransition {
        agent_id: String,
        timestep: usize,
        from: Point,
        to: Point,
    },
    Vertex {
        timestep: usize,
        point: Point,
        agent_ids: Vec<String>,
    },
    EdgeSwap {
        timestep: usize,
        from: Point,
        to: Point,
        agent_a: String,
        agent_b: String,
    },
}

impl MapfConflict {
    #[must_use]
    pub const fn kind(&self) -> &'static str {
        match self {
            Self::InvalidStart { .. } => "invalid-start",
            Self::InvalidGoal { .. } => "invalid-goal",
            Self::EmptyAgentPath { .. } => "empty-agent-path",
            Self::MissingAgentPath { .. } => "missing-agent-path",
            Self::UnknownAgentPath { .. } => "unknown-agent-path",
            Self::DuplicateAgentPath { .. } => "duplicate-agent-path",
            Self::StartMismatch { .. } => "start-mismatch",
            Self::OutOfBoundsCell { .. } => "out-of-bounds-cell",
            Self::BlockedCell { .. } => "blocked-cell",
            Self::IllegalTransition { .. } => "illegal-transition",
            Self::Vertex { .. } => "vertex",
            Self::EdgeSwap { .. } => "edge-swap",
        }
    }
}

/// Objective metrics derived from a plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MapfPlanMetrics {
    pub makespan: usize,
    pub sum_of_costs: usize,
}

/// Complete MAPF plan validation result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapfValidationReport {
    pub valid: bool,
    pub conflicts: Vec<MapfConflict>,
    pub metrics: MapfPlanMetrics,
}

/// Provenance metadata for Condor-owned MAPF starter fixtures.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapfFixtureProvenance {
    pub source_name: String,
    pub derivation_mode: String,
    pub note: String,
}

/// One starter MAPF fixture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapfFixture {
    pub fixture_id: String,
    pub family: String,
    pub slice: String,
    pub movement_model: String,
    pub problem: MapfProblem,
    pub plan: MapfPlan,
    pub expected_valid: bool,
    pub provenance: MapfFixtureProvenance,
}

/// Manifest-backed fixture pack for the MAPF foundation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapfFixturePack {
    pub pack_id: String,
    pub format_version: u32,
    pub fixtures: Vec<MapfFixture>,
}

/// Loads the built-in Condor-owned MAPF starter fixture pack.
pub fn load_mapf_fixture_pack() -> Result<MapfFixturePack, Box<dyn Error>> {
    load_mapf_fixture_pack_from_str(MAPF_MANIFEST)
}

fn validate_mapf_plan(problem: &MapfProblem, plan: &MapfPlan) -> MapfValidationReport {
    let mut conflicts = validate_problem(problem);
    let agent_by_id = problem
        .agents
        .iter()
        .map(|agent| (agent.agent_id.as_str(), agent))
        .collect::<BTreeMap<_, _>>();
    let mut paths_by_agent: BTreeMap<&str, &MapfAgentPath> = BTreeMap::new();

    for agent_path in &plan.agent_paths {
        let agent_id = agent_path.agent_id.as_str();
        if !agent_by_id.contains_key(agent_id) {
            conflicts.push(MapfConflict::UnknownAgentPath {
                agent_id: agent_path.agent_id.clone(),
            });
            continue;
        }
        if paths_by_agent.insert(agent_id, agent_path).is_some() {
            conflicts.push(MapfConflict::DuplicateAgentPath {
                agent_id: agent_path.agent_id.clone(),
            });
        }
    }

    for agent in &problem.agents {
        let Some(path) = paths_by_agent.get(agent.agent_id.as_str()) else {
            conflicts.push(MapfConflict::MissingAgentPath {
                agent_id: agent.agent_id.clone(),
            });
            continue;
        };

        validate_agent_path(problem, agent, path, &mut conflicts);
    }

    conflicts.extend(vertex_conflicts(plan));
    conflicts.extend(edge_swap_conflicts(plan));

    let metrics = metrics_for(problem, &paths_by_agent);
    let valid = conflicts.is_empty();
    MapfValidationReport {
        valid,
        conflicts,
        metrics,
    }
}

fn validate_problem(problem: &MapfProblem) -> Vec<MapfConflict> {
    let mut conflicts = Vec::new();
    for agent in &problem.agents {
        if !problem.grid.is_walkable(agent.start) {
            conflicts.push(MapfConflict::InvalidStart {
                agent_id: agent.agent_id.clone(),
                point: agent.start,
            });
        }
        if !problem.grid.is_walkable(agent.goal) {
            conflicts.push(MapfConflict::InvalidGoal {
                agent_id: agent.agent_id.clone(),
                point: agent.goal,
            });
        }
    }
    conflicts
}

fn validate_agent_path(
    problem: &MapfProblem,
    agent: &MapfAgent,
    path: &MapfAgentPath,
    conflicts: &mut Vec<MapfConflict>,
) {
    let Some(first) = path.positions.first().copied() else {
        conflicts.push(MapfConflict::EmptyAgentPath {
            agent_id: agent.agent_id.clone(),
        });
        return;
    };

    if first != agent.start {
        conflicts.push(MapfConflict::StartMismatch {
            agent_id: agent.agent_id.clone(),
            expected: agent.start,
            actual: first,
        });
    }

    for (timestep, &point) in path.positions.iter().enumerate() {
        match problem.grid.cell(point) {
            Some(Cell::Open) => {}
            Some(Cell::Blocked) => conflicts.push(MapfConflict::BlockedCell {
                agent_id: agent.agent_id.clone(),
                timestep,
                point,
            }),
            None => conflicts.push(MapfConflict::OutOfBoundsCell {
                agent_id: agent.agent_id.clone(),
                timestep,
                point,
            }),
        }
    }

    for (transition_index, pair) in path.positions.windows(2).enumerate() {
        if !problem.grid.segment_is_walkable(pair[0], pair[1]) {
            conflicts.push(MapfConflict::IllegalTransition {
                agent_id: agent.agent_id.clone(),
                timestep: transition_index + 1,
                from: pair[0],
                to: pair[1],
            });
        }
    }
}

fn vertex_conflicts(plan: &MapfPlan) -> Vec<MapfConflict> {
    let mut occupancy: BTreeMap<(usize, Point), Vec<String>> = BTreeMap::new();
    for path in &plan.agent_paths {
        for (timestep, &point) in path.positions.iter().enumerate() {
            occupancy
                .entry((timestep, point))
                .or_default()
                .push(path.agent_id.clone());
        }
    }

    occupancy
        .into_iter()
        .filter_map(|((timestep, point), mut agent_ids)| {
            if agent_ids.len() < 2 {
                return None;
            }
            agent_ids.sort();
            Some(MapfConflict::Vertex {
                timestep,
                point,
                agent_ids,
            })
        })
        .collect()
}

fn edge_swap_conflicts(plan: &MapfPlan) -> Vec<MapfConflict> {
    let mut conflicts = Vec::new();
    for (left_index, left) in plan.agent_paths.iter().enumerate() {
        for right in plan.agent_paths.iter().skip(left_index + 1) {
            let transition_count = left.positions.len().min(right.positions.len());
            for timestep in 1..transition_count {
                let left_from = left.positions[timestep - 1];
                let left_to = left.positions[timestep];
                let right_from = right.positions[timestep - 1];
                let right_to = right.positions[timestep];

                if left_from == right_to && left_to == right_from && left_from != left_to {
                    conflicts.push(MapfConflict::EdgeSwap {
                        timestep,
                        from: left_from,
                        to: left_to,
                        agent_a: left.agent_id.clone(),
                        agent_b: right.agent_id.clone(),
                    });
                }
            }
        }
    }
    conflicts
}

fn metrics_for(
    problem: &MapfProblem,
    paths_by_agent: &BTreeMap<&str, &MapfAgentPath>,
) -> MapfPlanMetrics {
    let mut makespan = 0usize;
    let mut sum_of_costs = 0usize;

    for agent in &problem.agents {
        let Some(path) = paths_by_agent.get(agent.agent_id.as_str()) else {
            continue;
        };
        if path.positions.is_empty() {
            continue;
        }

        let first_arrival = path
            .positions
            .iter()
            .position(|&point| point == agent.goal)
            .unwrap_or_else(|| path.positions.len() - 1);
        makespan = makespan.max(first_arrival);
        sum_of_costs += first_arrival;
    }

    MapfPlanMetrics {
        makespan,
        sum_of_costs,
    }
}

fn load_mapf_fixture_pack_from_str(manifest: &str) -> Result<MapfFixturePack, Box<dyn Error>> {
    let pack: FixturePackSpec = toml::from_str(manifest)?;
    if pack.format_version != 1 {
        return Err(format!(
            "unexpected MAPF fixture-pack format version: {}",
            pack.format_version
        )
        .into());
    }
    if pack.pack_id.trim().is_empty() {
        return Err("MAPF fixture-pack id must not be empty".into());
    }

    let fixtures = pack
        .fixtures
        .into_iter()
        .map(build_fixture)
        .collect::<Result<Vec<_>, _>>()?;

    Ok(MapfFixturePack {
        pack_id: pack.pack_id,
        format_version: pack.format_version,
        fixtures,
    })
}

fn build_fixture(spec: FixtureSpec) -> Result<MapfFixture, Box<dyn Error>> {
    if spec.movement_model != "4-way-with-wait" {
        return Err(format!(
            "MAPF fixture '{}' uses unsupported movement model '{}'",
            spec.fixture_id, spec.movement_model
        )
        .into());
    }

    let mut grid = Grid::new(spec.width, spec.height)?;
    for blocked in spec.blocked {
        if !grid.set_cell(point(blocked), Cell::Blocked) {
            return Err(format!(
                "MAPF fixture '{}' has out-of-bounds blocked cell {:?}",
                spec.fixture_id, blocked
            )
            .into());
        }
    }

    let agents = spec
        .agents
        .into_iter()
        .map(|agent| MapfAgent::new(agent.agent_id, point(agent.start), point(agent.goal)))
        .collect();
    let agent_paths = spec
        .plan
        .into_iter()
        .map(|path| {
            MapfAgentPath::new(
                path.agent_id,
                path.positions.into_iter().map(point).collect(),
            )
        })
        .collect();

    Ok(MapfFixture {
        fixture_id: spec.fixture_id.clone(),
        family: spec.family,
        slice: spec.slice,
        movement_model: spec.movement_model,
        problem: MapfProblem {
            problem_id: spec.fixture_id,
            grid,
            agents,
            objective: spec.objective,
        },
        plan: MapfPlan::new(agent_paths),
        expected_valid: spec.expected_valid,
        provenance: MapfFixtureProvenance {
            source_name: spec.provenance.source_name,
            derivation_mode: spec.provenance.derivation_mode,
            note: spec.provenance.note,
        },
    })
}

fn point(coords: [usize; 2]) -> Point {
    Point::new(coords[0], coords[1])
}

#[derive(Debug, Deserialize)]
struct FixturePackSpec {
    pack_id: String,
    format_version: u32,
    fixtures: Vec<FixtureSpec>,
}

#[derive(Debug, Deserialize)]
struct FixtureSpec {
    fixture_id: String,
    family: String,
    slice: String,
    movement_model: String,
    objective: MapfObjective,
    width: usize,
    height: usize,
    #[serde(default)]
    blocked: Vec<[usize; 2]>,
    expected_valid: bool,
    agents: Vec<AgentSpec>,
    plan: Vec<AgentPathSpec>,
    provenance: ProvenanceSpec,
}

#[derive(Debug, Deserialize)]
struct AgentSpec {
    agent_id: String,
    start: [usize; 2],
    goal: [usize; 2],
}

#[derive(Debug, Deserialize)]
struct AgentPathSpec {
    agent_id: String,
    positions: Vec<[usize; 2]>,
}

#[derive(Debug, Deserialize)]
struct ProvenanceSpec {
    source_name: String,
    derivation_mode: String,
    note: String,
}

impl<'de> Deserialize<'de> for MapfObjective {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "makespan" => Ok(Self::Makespan),
            "sum-of-costs" => Ok(Self::SumOfCosts),
            _ => Err(serde::de::Error::custom(format!(
                "unsupported MAPF objective '{value}'"
            ))),
        }
    }
}
