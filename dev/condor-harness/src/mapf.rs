//! MAPF starter fixture pack for multi-agent plan validation.
//!
//! Loads Condor-owned `fixtures/grid/mapf-conformance.toml` into [`MapfFixturePack`]: each
//! fixture carries a static problem, a plan under test, an expected validity bit, and
//! provenance. Movement model is fixed to `4-way-with-wait` at the pack contract.
//!
//! Re-exports `condor_grid::mapf` runtime types. Does not run solvers or own community
//! MAPF benchmark suites — only local starter conformance.

pub use condor_grid::mapf::*;

use serde::Deserialize;

use crate::{CorpusError as ArtifactDataError, CorpusError as ArtifactLoadError};
use condor_grid::{Cell, Grid, Point};

const MAPF_MANIFEST: &str = include_str!("../fixtures/grid/mapf-conformance.toml");

/// Provenance metadata for Condor-owned MAPF starter fixtures.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapfFixtureProvenance {
    /// Cited source suite or Condor-authored label.
    pub source_name: String,
    /// How the fixture was derived from the source.
    pub derivation_mode: String,
    /// Human-readable provenance note.
    pub note: String,
}

/// One starter MAPF fixture: problem, plan, and expected validation result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapfFixture {
    /// Stable fixture identifier.
    pub fixture_id: String,
    /// Story/family grouping label.
    pub family: String,
    /// Slice within the family (e.g. smoke / conflict).
    pub slice: String,
    /// Movement model string (pack requires `4-way-with-wait`).
    pub movement_model: String,
    /// Static problem to validate against.
    pub problem: MapfProblem,
    /// Fixture plan under test.
    pub plan: MapfPlan,
    /// Whether validation is expected to report `valid == true`.
    pub expected_valid: bool,
    /// Condor-owned provenance for the fixture.
    pub provenance: MapfFixtureProvenance,
}

/// Manifest-backed fixture pack for the MAPF foundation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapfFixturePack {
    /// Stable pack identifier.
    pub pack_id: String,
    /// Embedded pack format version (currently `1`).
    pub format_version: u32,
    /// Materialized fixtures in manifest order.
    pub fixtures: Vec<MapfFixture>,
}

/// Loads the built-in Condor-owned MAPF starter fixture pack.
///
/// # Errors
///
/// Returns [`ArtifactLoadError`] when the embedded manifest is malformed or a
/// fixture violates the MAPF data contract.
pub fn load_mapf_fixture_pack() -> Result<MapfFixturePack, ArtifactLoadError> {
    load_mapf_fixture_pack_from_str(MAPF_MANIFEST).map_err(ArtifactLoadError::mapf)
}

fn load_mapf_fixture_pack_from_str(manifest: &str) -> Result<MapfFixturePack, ArtifactDataError> {
    let pack: FixturePackSpec = toml::from_str(manifest)?;
    if pack.format_version != 1 {
        return Err(ArtifactDataError::unsupported_version(
            "MAPF fixture pack",
            pack.format_version,
        ));
    }
    if pack.pack_id.trim().is_empty() {
        return Err(ArtifactDataError::empty_identifier(
            "MAPF fixture pack",
            "pack_id",
        ));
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

fn build_fixture(spec: FixtureSpec) -> Result<MapfFixture, ArtifactDataError> {
    if spec.movement_model != "4-way-with-wait" {
        return Err(ArtifactDataError::invalid_value(
            spec.fixture_id.clone(),
            "movement_model",
            crate::ArtifactContractLocation::NONE,
            &spec.movement_model,
        ));
    }

    let mut grid = Grid::new(spec.width, spec.height)?;
    for blocked in spec.blocked {
        if grid.set_cell(point(blocked), Cell::Blocked).is_err() {
            return Err(ArtifactDataError::out_of_bounds(
                spec.fixture_id.clone(),
                "blocked",
                crate::ArtifactContractLocation::row_column(blocked[1], blocked[0]),
                format!("{},{}", blocked[0], blocked[1]),
            ));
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
