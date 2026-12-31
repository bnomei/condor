//! Navmesh query fixtures, routing witnesses, and dynamic availability traces.
//!
//! The harness embeds conformance packs from `fixtures/navmesh/`. Loaders
//! resolve portal cell IDs, validate the mesh, and check query outcomes.
//! For path witnesses they check endpoints, walkability, and length within
//! `1e-9` of the declared cost. They do not compute a shortest path.
//!
//! # Pack roles
//!
//! | Loader | Role |
//! |--------|------|
//! | [`load_navmesh_fixture_pack`] | Starter routing cases |
//! | [`load_practical_navmesh_fixture_pack`] | Practical meshes |
//! | [`load_navmesh_exact_discriminator_pack`] | Exactness cases and generator seeds |
//! | [`load_dynamic_navmesh_update_trace_pack`] | Cell and portal updates |
//! | [`load_navmesh_benchmark_pack_from_str`] | Connected queries supplied by `condor_bench::navmesh` |

use std::collections::BTreeMap;

use condor_core::Point2;
use condor_navmesh::{
    DynamicNavmeshError, DynamicNavmeshPortalKey, DynamicNavmeshState, DynamicNavmeshUpdate,
    Navmesh, NavmeshCell, NavmeshPortal, NavmeshQuery, NavmeshQueryResult, PreparedNavmesh,
    PreparedNavmeshBuilder, StaticPreparedNavmeshBuilder,
};
use serde::Deserialize;

use crate::{ArtifactContractLocation, CorpusError};

const EPSILON: f64 = 1e-9;
const STARTER_MANIFEST: &str = include_str!("../fixtures/navmesh/starter-conformance.toml");
const DYNAMIC_UPDATE_MANIFEST: &str =
    include_str!("../fixtures/navmesh/dynamic-update-traces.toml");
const PRACTICAL_MANIFEST: &str = include_str!("../fixtures/navmesh/practical-conformance.toml");
const EXACTNESS_MANIFEST: &str = include_str!("../fixtures/navmesh/exactness-discriminator.toml");

/// Connectivity or endpoint status from [`NavmeshQueryResult`], without cell indices.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DynamicNavmeshQueryOutcomeKind {
    Connected,
    NoPath,
    InvalidStart,
    InvalidGoal,
}

/// Fixture expectation for a dynamic navmesh connectivity query.
///
/// Connected and no-path outcomes require both cell IDs. Invalid-endpoint
/// outcomes retain neither ID.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DynamicNavmeshQueryExpectation {
    pub kind: DynamicNavmeshQueryOutcomeKind,
    pub start_cell_id: Option<String>,
    pub goal_cell_id: Option<String>,
}

impl DynamicNavmeshQueryExpectation {
    /// Expectation: start is outside every enabled cell.
    #[must_use]
    pub fn invalid_start() -> Self {
        Self {
            kind: DynamicNavmeshQueryOutcomeKind::InvalidStart,
            start_cell_id: None,
            goal_cell_id: None,
        }
    }

    /// Expectation: goal is outside every enabled cell (start was valid).
    #[must_use]
    pub fn invalid_goal() -> Self {
        Self {
            kind: DynamicNavmeshQueryOutcomeKind::InvalidGoal,
            start_cell_id: None,
            goal_cell_id: None,
        }
    }

    /// Expectation: portal graph connects the given cell ids.
    #[must_use]
    pub fn connected(start_cell_id: impl Into<String>, goal_cell_id: impl Into<String>) -> Self {
        Self {
            kind: DynamicNavmeshQueryOutcomeKind::Connected,
            start_cell_id: Some(start_cell_id.into()),
            goal_cell_id: Some(goal_cell_id.into()),
        }
    }

    /// Expectation: both endpoints locate, but no portal path joins their cells.
    #[must_use]
    pub fn no_path(start_cell_id: impl Into<String>, goal_cell_id: impl Into<String>) -> Self {
        Self {
            kind: DynamicNavmeshQueryOutcomeKind::NoPath,
            start_cell_id: Some(start_cell_id.into()),
            goal_cell_id: Some(goal_cell_id.into()),
        }
    }

    /// Resolves cell indices to stable IDs using the mesh that produced `result`.
    ///
    /// # Panics
    ///
    /// Panics if a result index is outside the supplied mesh's cell array.
    #[must_use]
    pub fn from_result(navmesh: &Navmesh, result: NavmeshQueryResult) -> Self {
        match result {
            NavmeshQueryResult::Connected {
                start_cell,
                goal_cell,
            } => Self::connected(
                navmesh.cells()[start_cell].cell_id(),
                navmesh.cells()[goal_cell].cell_id(),
            ),
            NavmeshQueryResult::NoPath {
                start_cell,
                goal_cell,
            } => Self::no_path(
                navmesh.cells()[start_cell].cell_id(),
                navmesh.cells()[goal_cell].cell_id(),
            ),
            NavmeshQueryResult::InvalidStart => Self::invalid_start(),
            NavmeshQueryResult::InvalidGoal => Self::invalid_goal(),
        }
    }
}

/// One dynamic availability update plus expected raw and rebuilt query outcomes.
///
/// The loader checks each result against its own expectation: first on the
/// materialized mesh, then after rebuilding the prepared index from that mesh.
#[derive(Debug, Clone, PartialEq)]
pub struct DynamicNavmeshUpdateStep {
    pub step_id: String,
    pub update: DynamicNavmeshUpdate,
    pub expected_raw_result: DynamicNavmeshQueryExpectation,
    pub expected_rebuilt_prepared_result: DynamicNavmeshQueryExpectation,
}

/// A fixed query replayed after each cumulative cell or portal availability change.
#[derive(Debug, Clone, PartialEq)]
pub struct DynamicNavmeshUpdateTrace {
    pub trace_id: String,
    pub family: String,
    pub navmesh: Navmesh,
    pub query: NavmeshQuery,
    pub initial_disabled_cells: Vec<String>,
    pub initial_disabled_portals: Vec<DynamicNavmeshPortalKey>,
    pub steps: Vec<DynamicNavmeshUpdateStep>,
}

impl DynamicNavmeshUpdateTrace {
    /// Builds the initial dynamic state with fixture-disabled cells and portals.
    ///
    /// # Errors
    ///
    /// Returns [`DynamicNavmeshError`] when the fixture's base navmesh or initial
    /// disabled availability is invalid.
    pub fn initial_state(&self) -> Result<DynamicNavmeshState, DynamicNavmeshError> {
        DynamicNavmeshState::with_disabled_availability(
            self.navmesh.clone(),
            self.initial_disabled_cells.clone(),
            self.initial_disabled_portals.clone(),
        )
    }
}

/// Pack of dynamic navmesh update traces for harness and correctness tests.
#[derive(Debug, Clone, PartialEq)]
pub struct DynamicNavmeshUpdateTracePack {
    pub pack_id: String,
    pub format_version: u32,
    pub traces: Vec<DynamicNavmeshUpdateTrace>,
}
/// Correctness oracle for a navmesh fixture (exact path witness or no-path).
#[derive(Debug, Clone, PartialEq)]
pub enum NavmeshFixtureOracle {
    /// Walkable witness polyline and the cost expected from the solver.
    ExactPath {
        expected_cost: f64,
        witness_path: Vec<Point2>,
    },
    /// Endpoints are expected to have no portal-connected path.
    NoPath,
}

/// Single exact-navmesh correctness fixture with query and oracle.
#[derive(Debug, Clone, PartialEq)]
pub struct NavmeshFixture {
    pub fixture_id: String,
    pub family: String,
    pub navmesh: Navmesh,
    pub query: NavmeshQuery,
    pub oracle: NavmeshFixtureOracle,
}

/// Embedded pack of exact navmesh correctness fixtures.
#[derive(Debug, Clone, PartialEq)]
pub struct NavmeshFixturePack {
    pub pack_id: String,
    pub format_version: u32,
    pub fixtures: Vec<NavmeshFixture>,
}

/// Oracle assertion level for navmesh exactness discriminator fixtures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavmeshDiscriminatorOracleLevel {
    /// The fixture specifies both the path shape and cost.
    ExactPath,
    /// Only the cost is prescribed; equal-cost alternatives may differ in shape.
    ExactCost,
    /// No path or invalid endpoint, with no witness or cost.
    Reachability,
}

/// Correctness oracle for a navmesh discriminator fixture.
#[derive(Debug, Clone, PartialEq)]
pub enum NavmeshDiscriminatorOracle {
    /// The witness supplies the expected point sequence and cost.
    ExactPath {
        expected_cost: f64,
        witness_path: Vec<Point2>,
    },
    /// The witness demonstrates the declared cost without prescribing a route.
    ExactCost {
        expected_cost: f64,
        witness_path: Vec<Point2>,
    },
    /// Endpoints are expected to have no portal-connected path.
    NoPath,
    /// Start lies outside every cell.
    InvalidStart,
    /// Goal lies outside every cell.
    InvalidGoal,
}

/// Single exact-navmesh discriminator fixture with query and oracle metadata.
#[derive(Debug, Clone, PartialEq)]
pub struct NavmeshDiscriminatorFixture {
    pub fixture_id: String,
    pub family: String,
    pub navmesh: Navmesh,
    pub query: NavmeshQuery,
    pub oracle: NavmeshDiscriminatorOracle,
    pub oracle_level: NavmeshDiscriminatorOracleLevel,
    /// Marks a case where the recorded TRA* cost exceeds the fixture cost by more than `1e-9`.
    pub tra_star_evidence: bool,
    /// Frozen comparison cost from the manifest, not a fresh TRA* measurement.
    pub documented_tra_star_cost: Option<f64>,
}

/// Recorded seeds for opt-in generated discriminator scenarios.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NavmeshDiscriminatorGeneratorSeeds {
    pub ladder: u64,
    pub traffic: u64,
}

/// Embedded pack of exact-navmesh discriminator fixtures.
#[derive(Debug, Clone, PartialEq)]
pub struct NavmeshExactDiscriminatorPack {
    pub pack_id: String,
    pub format_version: u32,
    pub generator_seeds: NavmeshDiscriminatorGeneratorSeeds,
    pub fixtures: Vec<NavmeshDiscriminatorFixture>,
}

/// Named navmesh scenarios for benchmark capture (no oracle required).
#[derive(Debug, Clone, PartialEq)]
pub struct NavmeshBenchmarkPack {
    pub pack_id: String,
    pub format_version: u32,
    pub scenarios: Vec<NavmeshBenchmarkScenario>,
}

/// One benchmark scenario: mesh, query, and reporting identity fields.
#[derive(Debug, Clone, PartialEq)]
pub struct NavmeshBenchmarkScenario {
    pub benchmark_path: String,
    pub scenario_id: String,
    pub family: String,
    pub slice: String,
    pub benchmark_reason: String,
    pub navmesh: Navmesh,
    pub query: NavmeshQuery,
}

impl NavmeshBenchmarkScenario {
    /// Composite report key `{algorithm}/{benchmark_path}`.
    #[must_use]
    pub fn benchmark_id(&self, algorithm: &str) -> String {
        format!("{algorithm}/{}", self.benchmark_path)
    }
}

/// Loads the starter routing cases from `starter-conformance.toml`.
///
/// # Errors
///
/// Returns [`CorpusError`] when decoding or materialization fails.
pub fn load_navmesh_fixture_pack() -> Result<NavmeshFixturePack, CorpusError> {
    load_navmesh_fixture_pack_from_str(STARTER_MANIFEST)
}

/// Loads the practical routing cases from `practical-conformance.toml`.
///
/// # Errors
///
/// Returns [`CorpusError`] when decoding or materialization fails.
pub fn load_practical_navmesh_fixture_pack() -> Result<NavmeshFixturePack, CorpusError> {
    load_navmesh_fixture_pack_from_str(PRACTICAL_MANIFEST)
}

/// Loads `exactness-discriminator.toml`, including TRA* comparisons and generator seeds.
///
/// # Errors
///
/// Returns [`CorpusError`] when decoding or materialization fails.
pub fn load_navmesh_exact_discriminator_pack() -> Result<NavmeshExactDiscriminatorPack, CorpusError>
{
    load_navmesh_exact_discriminator_pack_from_str(EXACTNESS_MANIFEST)
}

/// Loads `dynamic-update-traces.toml` and replays each trace to check its expectations.
///
/// # Errors
///
/// Returns [`CorpusError`] for malformed trace data, failed updates or rebuilds,
/// or unexpected raw or prepared query results.
pub fn load_dynamic_navmesh_update_trace_pack() -> Result<DynamicNavmeshUpdateTracePack, CorpusError>
{
    load_dynamic_navmesh_update_trace_pack_from_str(DYNAMIC_UPDATE_MANIFEST)
}

fn load_navmesh_fixture_pack_from_str(manifest: &str) -> Result<NavmeshFixturePack, CorpusError> {
    let pack: NavmeshFixturePackManifest = toml::from_str(manifest)?;
    if pack.format_version != 1 {
        return Err(CorpusError::unsupported_version(
            "navmesh fixture pack",
            pack.format_version,
        ));
    }
    if pack.pack_id.trim().is_empty() {
        return Err(CorpusError::empty_identifier(
            "navmesh fixture pack",
            "pack_id",
        ));
    }

    let fixtures = pack
        .fixtures
        .into_iter()
        .map(build_fixture)
        .collect::<Result<Vec<_>, _>>()?;

    Ok(NavmeshFixturePack {
        pack_id: pack.pack_id,
        format_version: pack.format_version,
        fixtures,
    })
}

fn load_navmesh_exact_discriminator_pack_from_str(
    manifest: &str,
) -> Result<NavmeshExactDiscriminatorPack, CorpusError> {
    let pack: NavmeshExactDiscriminatorPackManifest = toml::from_str(manifest)?;
    if pack.format_version != 1 {
        return Err(CorpusError::unsupported_version(
            "navmesh exact discriminator pack",
            pack.format_version,
        ));
    }
    if pack.pack_id.trim().is_empty() {
        return Err(CorpusError::empty_identifier(
            "navmesh exact discriminator pack",
            "pack_id",
        ));
    }

    let fixtures = pack
        .fixtures
        .into_iter()
        .map(build_discriminator_fixture)
        .collect::<Result<Vec<_>, _>>()?;

    Ok(NavmeshExactDiscriminatorPack {
        pack_id: pack.pack_id,
        format_version: pack.format_version,
        generator_seeds: NavmeshDiscriminatorGeneratorSeeds {
            ladder: pack.generator_seeds.ladder,
            traffic: pack.generator_seeds.traffic,
        },
        fixtures,
    })
}

/// Builds connected navmesh queries from a benchmark manifest supplied by `condor-bench`.
///
/// # Errors
///
/// Returns [`CorpusError`] for malformed or unsupported manifests, blank pack
/// or scenario IDs, invalid meshes, or queries without connected endpoints.
pub fn load_navmesh_benchmark_pack_from_str(
    manifest: &str,
) -> Result<NavmeshBenchmarkPack, CorpusError> {
    let pack: NavmeshBenchmarkPackManifest = toml::from_str(manifest)?;
    if pack.format_version != 1 {
        return Err(CorpusError::unsupported_version(
            "navmesh benchmark pack",
            pack.format_version,
        ));
    }
    if pack.pack_id.trim().is_empty() {
        return Err(CorpusError::empty_identifier(
            "navmesh benchmark pack",
            "pack_id",
        ));
    }

    let scenarios = pack
        .scenarios
        .into_iter()
        .map(build_benchmark_scenario)
        .collect::<Result<Vec<_>, _>>()?;

    Ok(NavmeshBenchmarkPack {
        pack_id: pack.pack_id,
        format_version: pack.format_version,
        scenarios,
    })
}

#[derive(Debug, Deserialize)]
struct NavmeshFixturePackManifest {
    pack_id: String,
    format_version: u32,
    fixtures: Vec<NavmeshFixtureSpec>,
}

#[derive(Debug, Deserialize)]
struct NavmeshExactDiscriminatorPackManifest {
    pack_id: String,
    format_version: u32,
    generator_seeds: NavmeshDiscriminatorGeneratorSeedsSpec,
    fixtures: Vec<NavmeshDiscriminatorFixtureSpec>,
}

#[derive(Debug, Deserialize)]
struct NavmeshDiscriminatorGeneratorSeedsSpec {
    ladder: u64,
    traffic: u64,
}

#[derive(Debug, Deserialize)]
struct NavmeshDiscriminatorFixtureSpec {
    fixture_id: String,
    family: String,
    start: [f64; 2],
    goal: [f64; 2],
    oracle_kind: String,
    #[serde(default = "default_discriminator_oracle_level")]
    oracle_level: String,
    expected_cost: Option<f64>,
    witness_path: Option<Vec<[f64; 2]>>,
    #[serde(default)]
    tra_star_evidence: bool,
    documented_tra_star_cost: Option<f64>,
    cells: Vec<NavmeshCellSpec>,
    #[serde(default)]
    portals: Vec<NavmeshPortalSpec>,
}

fn default_discriminator_oracle_level() -> String {
    "exact-cost".to_owned()
}

#[derive(Debug, Deserialize)]
struct NavmeshBenchmarkPackManifest {
    pack_id: String,
    format_version: u32,
    scenarios: Vec<NavmeshBenchmarkScenarioSpec>,
}

#[derive(Debug, Deserialize)]
struct DynamicNavmeshUpdateTracePackManifest {
    pack_id: String,
    format_version: u32,
    traces: Vec<DynamicNavmeshUpdateTraceSpec>,
}

#[derive(Debug, Deserialize)]
struct NavmeshFixtureSpec {
    fixture_id: String,
    family: String,
    start: [f64; 2],
    goal: [f64; 2],
    oracle_kind: String,
    expected_cost: Option<f64>,
    witness_path: Option<Vec<[f64; 2]>>,
    cells: Vec<NavmeshCellSpec>,
    #[serde(default)]
    portals: Vec<NavmeshPortalSpec>,
}

#[derive(Debug, Deserialize)]
struct NavmeshBenchmarkScenarioSpec {
    scenario_id: String,
    family: String,
    slice: String,
    benchmark_reason: String,
    start: [f64; 2],
    goal: [f64; 2],
    cells: Vec<NavmeshCellSpec>,
    #[serde(default)]
    portals: Vec<NavmeshPortalSpec>,
}

#[derive(Debug, Deserialize)]
struct DynamicNavmeshUpdateTraceSpec {
    trace_id: String,
    family: String,
    start: [f64; 2],
    goal: [f64; 2],
    #[serde(default)]
    initial_disabled_cells: Vec<String>,
    #[serde(default)]
    initial_disabled_portals: Vec<DynamicNavmeshPortalSpec>,
    cells: Vec<NavmeshCellSpec>,
    #[serde(default)]
    portals: Vec<NavmeshPortalSpec>,
    steps: Vec<DynamicNavmeshUpdateStepSpec>,
}

#[derive(Debug, Deserialize)]
struct NavmeshCellSpec {
    cell_id: String,
    vertices: Vec<[f64; 2]>,
}

#[derive(Debug, Deserialize)]
struct NavmeshPortalSpec {
    left: String,
    right: String,
    segment: [[f64; 2]; 2],
}

#[derive(Debug, Deserialize)]
struct DynamicNavmeshPortalSpec {
    left: String,
    right: String,
}

#[derive(Debug, Deserialize)]
struct DynamicNavmeshUpdateStepSpec {
    step_id: String,
    update: DynamicNavmeshUpdateSpec,
    expected_raw: DynamicNavmeshExpectedResultSpec,
    expected_rebuilt_prepared: DynamicNavmeshExpectedResultSpec,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
enum DynamicNavmeshUpdateSpec {
    SetCellEnabled {
        cell_id: String,
        enabled: bool,
    },
    SetPortalEnabled {
        left: String,
        right: String,
        enabled: bool,
    },
}

#[derive(Debug, Deserialize)]
struct DynamicNavmeshExpectedResultSpec {
    kind: String,
    start_cell: Option<String>,
    goal_cell: Option<String>,
}

fn build_fixture(spec: NavmeshFixtureSpec) -> Result<NavmeshFixture, CorpusError> {
    let (navmesh, query) = build_navmesh_and_query(
        &spec.fixture_id,
        spec.start,
        spec.goal,
        spec.cells,
        spec.portals,
    )?;

    let actual = navmesh.query(query);
    let oracle = build_oracle(
        &navmesh,
        query,
        actual,
        &spec.fixture_id,
        spec.oracle_kind,
        spec.expected_cost,
        spec.witness_path,
    )?;

    Ok(NavmeshFixture {
        fixture_id: spec.fixture_id,
        family: spec.family,
        navmesh,
        query,
        oracle,
    })
}

fn build_discriminator_fixture(
    spec: NavmeshDiscriminatorFixtureSpec,
) -> Result<NavmeshDiscriminatorFixture, CorpusError> {
    let (navmesh, query) = build_navmesh_and_query(
        &spec.fixture_id,
        spec.start,
        spec.goal,
        spec.cells,
        spec.portals,
    )?;

    let actual = navmesh.query(query);
    let oracle_level = parse_discriminator_oracle_level(&spec.oracle_level, &spec.fixture_id)?;
    let oracle = build_discriminator_oracle(DiscriminatorOracleBuildInput {
        navmesh: &navmesh,
        query,
        actual,
        fixture_id: &spec.fixture_id,
        oracle_kind: spec.oracle_kind,
        expected_cost: spec.expected_cost,
        witness_path: spec.witness_path,
        oracle_level,
        tra_star_evidence: spec.tra_star_evidence,
        documented_tra_star_cost: spec.documented_tra_star_cost,
    })?;

    Ok(NavmeshDiscriminatorFixture {
        fixture_id: spec.fixture_id,
        family: spec.family,
        navmesh,
        query,
        oracle,
        oracle_level,
        tra_star_evidence: spec.tra_star_evidence,
        documented_tra_star_cost: spec.documented_tra_star_cost,
    })
}

fn parse_discriminator_oracle_level(
    oracle_level: &str,
    fixture_id: &str,
) -> Result<NavmeshDiscriminatorOracleLevel, CorpusError> {
    match oracle_level {
        "exact-path" => Ok(NavmeshDiscriminatorOracleLevel::ExactPath),
        "exact-cost" => Ok(NavmeshDiscriminatorOracleLevel::ExactCost),
        "reachability" => Ok(NavmeshDiscriminatorOracleLevel::Reachability),
        other => Err(CorpusError::invalid_value(
            fixture_id,
            "oracle_level",
            ArtifactContractLocation::NONE,
            other,
        )),
    }
}

struct DiscriminatorOracleBuildInput<'a> {
    navmesh: &'a Navmesh,
    query: NavmeshQuery,
    actual: NavmeshQueryResult,
    fixture_id: &'a str,
    oracle_kind: String,
    expected_cost: Option<f64>,
    witness_path: Option<Vec<[f64; 2]>>,
    oracle_level: NavmeshDiscriminatorOracleLevel,
    tra_star_evidence: bool,
    documented_tra_star_cost: Option<f64>,
}

fn build_discriminator_oracle(
    input: DiscriminatorOracleBuildInput<'_>,
) -> Result<NavmeshDiscriminatorOracle, CorpusError> {
    let DiscriminatorOracleBuildInput {
        navmesh,
        query,
        actual,
        fixture_id,
        oracle_kind,
        expected_cost,
        witness_path,
        oracle_level,
        tra_star_evidence,
        documented_tra_star_cost,
    } = input;

    if tra_star_evidence {
        let expected_cost = expected_cost
            .ok_or_else(|| CorpusError::missing_required_field(fixture_id, "expected_cost"))?;
        let documented_tra_star_cost = documented_tra_star_cost.ok_or_else(|| {
            CorpusError::missing_required_field(fixture_id, "documented_tra_star_cost")
        })?;
        if documented_tra_star_cost <= expected_cost + EPSILON {
            return Err(CorpusError::inconsistent_data(
                fixture_id,
                "documented_tra_star_cost/expected_cost",
                ArtifactContractLocation::NONE,
                "tra-star evidence must document a strictly larger frozen cost",
            ));
        }
    }

    match oracle_kind.as_str() {
        "exact-path-cost" => {
            let witness_path = witness_path
                .ok_or_else(|| CorpusError::missing_required_field(fixture_id, "witness_path"))?
                .into_iter()
                .map(|point| Point2::new(point[0], point[1]))
                .collect::<Vec<_>>();
            let expected_cost = expected_cost
                .ok_or_else(|| CorpusError::missing_required_field(fixture_id, "expected_cost"))?;

            match actual {
                NavmeshQueryResult::Connected { .. } => {}
                NavmeshQueryResult::NoPath { .. } => {
                    return Err(CorpusError::inconsistent_data(
                        fixture_id,
                        "oracle_kind/query_result",
                        ArtifactContractLocation::NONE,
                        "no-path",
                    ));
                }
                NavmeshQueryResult::InvalidStart => {
                    return Err(CorpusError::out_of_bounds(
                        fixture_id,
                        "start",
                        ArtifactContractLocation::NONE,
                        format!("{:?}", query.start),
                    ));
                }
                NavmeshQueryResult::InvalidGoal => {
                    return Err(CorpusError::out_of_bounds(
                        fixture_id,
                        "goal",
                        ArtifactContractLocation::NONE,
                        format!("{:?}", query.goal),
                    ));
                }
            }

            validate_exact_path_oracle(navmesh, query, expected_cost, &witness_path, fixture_id)?;
            if !matches!(oracle_level, NavmeshDiscriminatorOracleLevel::ExactPath) {
                return Err(CorpusError::inconsistent_data(
                    fixture_id,
                    "oracle_kind/oracle_level",
                    ArtifactContractLocation::NONE,
                    "exact-path-cost requires exact-path oracle level",
                ));
            }
            Ok(NavmeshDiscriminatorOracle::ExactPath {
                expected_cost,
                witness_path,
            })
        }
        "exact-cost" => {
            let witness_path = witness_path
                .ok_or_else(|| CorpusError::missing_required_field(fixture_id, "witness_path"))?
                .into_iter()
                .map(|point| Point2::new(point[0], point[1]))
                .collect::<Vec<_>>();
            let expected_cost = expected_cost
                .ok_or_else(|| CorpusError::missing_required_field(fixture_id, "expected_cost"))?;

            match actual {
                NavmeshQueryResult::Connected { .. } => {}
                NavmeshQueryResult::NoPath { .. } => {
                    return Err(CorpusError::inconsistent_data(
                        fixture_id,
                        "oracle_kind/query_result",
                        ArtifactContractLocation::NONE,
                        "no-path",
                    ));
                }
                NavmeshQueryResult::InvalidStart => {
                    return Err(CorpusError::out_of_bounds(
                        fixture_id,
                        "start",
                        ArtifactContractLocation::NONE,
                        format!("{:?}", query.start),
                    ));
                }
                NavmeshQueryResult::InvalidGoal => {
                    return Err(CorpusError::out_of_bounds(
                        fixture_id,
                        "goal",
                        ArtifactContractLocation::NONE,
                        format!("{:?}", query.goal),
                    ));
                }
            }

            validate_exact_path_oracle(navmesh, query, expected_cost, &witness_path, fixture_id)?;
            if !matches!(
                oracle_level,
                NavmeshDiscriminatorOracleLevel::ExactPath
                    | NavmeshDiscriminatorOracleLevel::ExactCost
            ) {
                return Err(CorpusError::inconsistent_data(
                    fixture_id,
                    "oracle_kind/oracle_level",
                    ArtifactContractLocation::NONE,
                    "exact-cost requires exact-path or exact-cost oracle level",
                ));
            }

            if matches!(oracle_level, NavmeshDiscriminatorOracleLevel::ExactPath) {
                Ok(NavmeshDiscriminatorOracle::ExactPath {
                    expected_cost,
                    witness_path,
                })
            } else {
                Ok(NavmeshDiscriminatorOracle::ExactCost {
                    expected_cost,
                    witness_path,
                })
            }
        }
        "no-path" => {
            if expected_cost.is_some() || witness_path.is_some() {
                return Err(CorpusError::inconsistent_data(
                    fixture_id,
                    "oracle_kind/expected_cost/witness_path",
                    ArtifactContractLocation::NONE,
                    "no-path",
                ));
            }
            if !matches!(oracle_level, NavmeshDiscriminatorOracleLevel::Reachability) {
                return Err(CorpusError::inconsistent_data(
                    fixture_id,
                    "oracle_kind/oracle_level",
                    ArtifactContractLocation::NONE,
                    "no-path requires reachability oracle level",
                ));
            }

            match actual {
                NavmeshQueryResult::NoPath { .. } => Ok(NavmeshDiscriminatorOracle::NoPath),
                NavmeshQueryResult::Connected { .. } => Err(CorpusError::inconsistent_data(
                    fixture_id,
                    "oracle_kind/query_result",
                    ArtifactContractLocation::NONE,
                    "connected",
                )),
                NavmeshQueryResult::InvalidStart => Err(CorpusError::out_of_bounds(
                    fixture_id,
                    "start",
                    ArtifactContractLocation::NONE,
                    format!("{:?}", query.start),
                )),
                NavmeshQueryResult::InvalidGoal => Err(CorpusError::out_of_bounds(
                    fixture_id,
                    "goal",
                    ArtifactContractLocation::NONE,
                    format!("{:?}", query.goal),
                )),
            }
        }
        "invalid-start" => {
            if expected_cost.is_some() || witness_path.is_some() {
                return Err(CorpusError::inconsistent_data(
                    fixture_id,
                    "oracle_kind/expected_cost/witness_path",
                    ArtifactContractLocation::NONE,
                    "invalid-start",
                ));
            }
            if !matches!(oracle_level, NavmeshDiscriminatorOracleLevel::Reachability) {
                return Err(CorpusError::inconsistent_data(
                    fixture_id,
                    "oracle_kind/oracle_level",
                    ArtifactContractLocation::NONE,
                    "invalid-start requires reachability oracle level",
                ));
            }

            match actual {
                NavmeshQueryResult::InvalidStart => Ok(NavmeshDiscriminatorOracle::InvalidStart),
                NavmeshQueryResult::InvalidGoal => Err(CorpusError::inconsistent_data(
                    fixture_id,
                    "oracle_kind/query_result",
                    ArtifactContractLocation::NONE,
                    "invalid-goal",
                )),
                NavmeshQueryResult::Connected { .. } | NavmeshQueryResult::NoPath { .. } => {
                    Err(CorpusError::inconsistent_data(
                        fixture_id,
                        "oracle_kind/query_result",
                        ArtifactContractLocation::NONE,
                        "connected-or-no-path",
                    ))
                }
            }
        }
        "invalid-goal" => {
            if expected_cost.is_some() || witness_path.is_some() {
                return Err(CorpusError::inconsistent_data(
                    fixture_id,
                    "oracle_kind/expected_cost/witness_path",
                    ArtifactContractLocation::NONE,
                    "invalid-goal",
                ));
            }
            if !matches!(oracle_level, NavmeshDiscriminatorOracleLevel::Reachability) {
                return Err(CorpusError::inconsistent_data(
                    fixture_id,
                    "oracle_kind/oracle_level",
                    ArtifactContractLocation::NONE,
                    "invalid-goal requires reachability oracle level",
                ));
            }

            match actual {
                NavmeshQueryResult::InvalidGoal => Ok(NavmeshDiscriminatorOracle::InvalidGoal),
                NavmeshQueryResult::InvalidStart => Err(CorpusError::inconsistent_data(
                    fixture_id,
                    "oracle_kind/query_result",
                    ArtifactContractLocation::NONE,
                    "invalid-start",
                )),
                NavmeshQueryResult::Connected { .. } | NavmeshQueryResult::NoPath { .. } => {
                    Err(CorpusError::inconsistent_data(
                        fixture_id,
                        "oracle_kind/query_result",
                        ArtifactContractLocation::NONE,
                        "connected-or-no-path",
                    ))
                }
            }
        }
        other => Err(CorpusError::invalid_value(
            fixture_id,
            "oracle_kind",
            ArtifactContractLocation::NONE,
            other,
        )),
    }
}

fn build_benchmark_scenario(
    spec: NavmeshBenchmarkScenarioSpec,
) -> Result<NavmeshBenchmarkScenario, CorpusError> {
    let (navmesh, query) = build_navmesh_and_query(
        &spec.scenario_id,
        spec.start,
        spec.goal,
        spec.cells,
        spec.portals,
    )?;

    if !navmesh.query(query).is_connected() {
        return Err(CorpusError::inconsistent_data(
            spec.scenario_id.clone(),
            "start/goal",
            ArtifactContractLocation::NONE,
            "disconnected",
        ));
    }

    Ok(NavmeshBenchmarkScenario {
        benchmark_path: format!("{}/{}/{}", spec.slice, spec.family, spec.scenario_id),
        scenario_id: spec.scenario_id,
        family: spec.family,
        slice: spec.slice,
        benchmark_reason: spec.benchmark_reason,
        navmesh,
        query,
    })
}

fn load_dynamic_navmesh_update_trace_pack_from_str(
    manifest: &str,
) -> Result<DynamicNavmeshUpdateTracePack, CorpusError> {
    let pack: DynamicNavmeshUpdateTracePackManifest = toml::from_str(manifest)?;
    if pack.format_version != 1 {
        return Err(CorpusError::unsupported_version(
            "dynamic navmesh update trace pack",
            pack.format_version,
        ));
    }
    if pack.pack_id.trim().is_empty() {
        return Err(CorpusError::empty_identifier(
            "dynamic navmesh update trace pack",
            "pack_id",
        ));
    }

    let traces = pack
        .traces
        .into_iter()
        .map(build_dynamic_update_trace)
        .collect::<Result<Vec<_>, _>>()?;

    Ok(DynamicNavmeshUpdateTracePack {
        pack_id: pack.pack_id,
        format_version: pack.format_version,
        traces,
    })
}

fn build_dynamic_update_trace(
    spec: DynamicNavmeshUpdateTraceSpec,
) -> Result<DynamicNavmeshUpdateTrace, CorpusError> {
    let (navmesh, query) = build_navmesh_and_query(
        &spec.trace_id,
        spec.start,
        spec.goal,
        spec.cells,
        spec.portals,
    )?;
    let initial_disabled_portals = spec
        .initial_disabled_portals
        .into_iter()
        .map(|portal| DynamicNavmeshPortalKey::new(portal.left, portal.right))
        .collect::<Vec<_>>();
    let steps = spec
        .steps
        .into_iter()
        .map(build_dynamic_update_step)
        .collect::<Result<Vec<_>, _>>()?;

    let trace = DynamicNavmeshUpdateTrace {
        trace_id: spec.trace_id,
        family: spec.family,
        navmesh,
        query,
        initial_disabled_cells: spec.initial_disabled_cells,
        initial_disabled_portals,
        steps,
    };
    validate_dynamic_update_trace(&trace)?;
    Ok(trace)
}

fn build_dynamic_update_step(
    spec: DynamicNavmeshUpdateStepSpec,
) -> Result<DynamicNavmeshUpdateStep, CorpusError> {
    Ok(DynamicNavmeshUpdateStep {
        step_id: spec.step_id,
        update: match spec.update {
            DynamicNavmeshUpdateSpec::SetCellEnabled { cell_id, enabled } => {
                DynamicNavmeshUpdate::set_cell_enabled(cell_id, enabled)
            }
            DynamicNavmeshUpdateSpec::SetPortalEnabled {
                left,
                right,
                enabled,
            } => DynamicNavmeshUpdate::set_portal_enabled(left, right, enabled),
        },
        expected_raw_result: build_dynamic_expected_result(spec.expected_raw)?,
        expected_rebuilt_prepared_result: build_dynamic_expected_result(
            spec.expected_rebuilt_prepared,
        )?,
    })
}

fn build_dynamic_expected_result(
    spec: DynamicNavmeshExpectedResultSpec,
) -> Result<DynamicNavmeshQueryExpectation, CorpusError> {
    match spec.kind.as_str() {
        "connected" => Ok(DynamicNavmeshQueryExpectation::connected(
            spec.start_cell.ok_or_else(|| {
                CorpusError::missing_required_field("dynamic navmesh expectation", "start_cell")
            })?,
            spec.goal_cell.ok_or_else(|| {
                CorpusError::missing_required_field("dynamic navmesh expectation", "goal_cell")
            })?,
        )),
        "no-path" => Ok(DynamicNavmeshQueryExpectation::no_path(
            spec.start_cell.ok_or_else(|| {
                CorpusError::missing_required_field("dynamic navmesh expectation", "start_cell")
            })?,
            spec.goal_cell.ok_or_else(|| {
                CorpusError::missing_required_field("dynamic navmesh expectation", "goal_cell")
            })?,
        )),
        "invalid-start" => Ok(DynamicNavmeshQueryExpectation::invalid_start()),
        "invalid-goal" => Ok(DynamicNavmeshQueryExpectation::invalid_goal()),
        other => Err(CorpusError::invalid_value(
            "dynamic navmesh expectation",
            "kind",
            ArtifactContractLocation::NONE,
            other,
        )),
    }
}

fn validate_dynamic_update_trace(trace: &DynamicNavmeshUpdateTrace) -> Result<(), CorpusError> {
    let mut state = trace.initial_state()?;
    for step in &trace.steps {
        state.apply_update(&step.update)?;
        let navmesh = state.materialize()?;
        let raw = DynamicNavmeshQueryExpectation::from_result(&navmesh, navmesh.query(trace.query));
        if raw != step.expected_raw_result {
            return Err(CorpusError::inconsistent_data(
                trace.trace_id.clone(),
                "expected_raw_result",
                ArtifactContractLocation::NONE,
                format!("{}:{raw:?}", step.step_id),
            ));
        }
        let prepared = StaticPreparedNavmeshBuilder.preprocess(&navmesh)?;
        let rebuilt = DynamicNavmeshQueryExpectation::from_result(
            prepared.navmesh(),
            prepared.query(trace.query),
        );
        if rebuilt != step.expected_rebuilt_prepared_result {
            return Err(CorpusError::inconsistent_data(
                trace.trace_id.clone(),
                "expected_rebuilt_prepared_result",
                ArtifactContractLocation::NONE,
                format!("{}:{rebuilt:?}", step.step_id),
            ));
        }
    }
    Ok(())
}

fn build_navmesh_and_query(
    id: &str,
    start: [f64; 2],
    goal: [f64; 2],
    cells_spec: Vec<NavmeshCellSpec>,
    portals_spec: Vec<NavmeshPortalSpec>,
) -> Result<(Navmesh, NavmeshQuery), CorpusError> {
    if id.trim().is_empty() {
        return Err(CorpusError::empty_identifier("navmesh", "id"));
    }

    let cells = cells_spec
        .into_iter()
        .map(|cell| {
            NavmeshCell::new(
                cell.cell_id,
                cell.vertices
                    .into_iter()
                    .map(|vertex| Point2::new(vertex[0], vertex[1]))
                    .collect(),
            )
        })
        .collect::<Vec<_>>();

    let cell_index_by_id = cells
        .iter()
        .enumerate()
        .map(|(index, cell)| (cell.cell_id().to_owned(), index))
        .collect::<BTreeMap<_, _>>();

    let portals = portals_spec
        .into_iter()
        .map(|portal| {
            let left_cell = *cell_index_by_id.get(portal.left.as_str()).ok_or_else(|| {
                CorpusError::invalid_reference(
                    id,
                    "portals.left",
                    ArtifactContractLocation::NONE,
                    &portal.left,
                )
            })?;
            let right_cell = *cell_index_by_id.get(portal.right.as_str()).ok_or_else(|| {
                CorpusError::invalid_reference(
                    id,
                    "portals.right",
                    ArtifactContractLocation::NONE,
                    &portal.right,
                )
            })?;

            Ok(NavmeshPortal {
                left_cell,
                right_cell,
                start: Point2::new(portal.segment[0][0], portal.segment[0][1]),
                end: Point2::new(portal.segment[1][0], portal.segment[1][1]),
            })
        })
        .collect::<Result<Vec<_>, CorpusError>>()?;

    let navmesh = Navmesh::new(cells, portals);
    navmesh.validate()?;

    let query = NavmeshQuery::new(
        Point2::new(start[0], start[1]),
        Point2::new(goal[0], goal[1]),
    );
    Ok((navmesh, query))
}

fn build_oracle(
    navmesh: &Navmesh,
    query: NavmeshQuery,
    actual: NavmeshQueryResult,
    fixture_id: &str,
    oracle_kind: String,
    expected_cost: Option<f64>,
    witness_path: Option<Vec<[f64; 2]>>,
) -> Result<NavmeshFixtureOracle, CorpusError> {
    match oracle_kind.as_str() {
        "exact-path-cost" => {
            let witness_path = witness_path
                .ok_or_else(|| CorpusError::missing_required_field(fixture_id, "witness_path"))?
                .into_iter()
                .map(|point| Point2::new(point[0], point[1]))
                .collect::<Vec<_>>();
            let expected_cost = expected_cost
                .ok_or_else(|| CorpusError::missing_required_field(fixture_id, "expected_cost"))?;

            match actual {
                NavmeshQueryResult::Connected { .. } => {}
                NavmeshQueryResult::NoPath { .. } => {
                    return Err(CorpusError::inconsistent_data(
                        fixture_id,
                        "oracle_kind/query_result",
                        ArtifactContractLocation::NONE,
                        "no-path",
                    ));
                }
                NavmeshQueryResult::InvalidStart => {
                    return Err(CorpusError::out_of_bounds(
                        fixture_id,
                        "start",
                        ArtifactContractLocation::NONE,
                        format!("{:?}", query.start),
                    ));
                }
                NavmeshQueryResult::InvalidGoal => {
                    return Err(CorpusError::out_of_bounds(
                        fixture_id,
                        "goal",
                        ArtifactContractLocation::NONE,
                        format!("{:?}", query.goal),
                    ));
                }
            }

            validate_exact_path_oracle(navmesh, query, expected_cost, &witness_path, fixture_id)?;
            Ok(NavmeshFixtureOracle::ExactPath {
                expected_cost,
                witness_path,
            })
        }
        "no-path" => {
            if expected_cost.is_some() || witness_path.is_some() {
                return Err(CorpusError::inconsistent_data(
                    fixture_id,
                    "oracle_kind/expected_cost/witness_path",
                    ArtifactContractLocation::NONE,
                    "no-path",
                ));
            }

            match actual {
                NavmeshQueryResult::NoPath { .. } => Ok(NavmeshFixtureOracle::NoPath),
                NavmeshQueryResult::Connected { .. } => Err(CorpusError::inconsistent_data(
                    fixture_id,
                    "oracle_kind/query_result",
                    ArtifactContractLocation::NONE,
                    "connected",
                )),
                NavmeshQueryResult::InvalidStart => Err(CorpusError::out_of_bounds(
                    fixture_id,
                    "start",
                    ArtifactContractLocation::NONE,
                    format!("{:?}", query.start),
                )),
                NavmeshQueryResult::InvalidGoal => Err(CorpusError::out_of_bounds(
                    fixture_id,
                    "goal",
                    ArtifactContractLocation::NONE,
                    format!("{:?}", query.goal),
                )),
            }
        }
        other => Err(CorpusError::invalid_value(
            fixture_id,
            "oracle_kind",
            ArtifactContractLocation::NONE,
            other,
        )),
    }
}

fn validate_exact_path_oracle(
    navmesh: &Navmesh,
    query: NavmeshQuery,
    expected_cost: f64,
    witness_path: &[Point2],
    fixture_id: &str,
) -> Result<(), CorpusError> {
    if witness_path.len() < 2 {
        return Err(CorpusError::invalid_value(
            fixture_id,
            "witness_path",
            ArtifactContractLocation::NONE,
            witness_path.len(),
        ));
    }

    if witness_path.first() != Some(&query.start) {
        return Err(CorpusError::inconsistent_data(
            fixture_id,
            "witness_path/start",
            ArtifactContractLocation::index(0),
            format!("{:?}", witness_path.first()),
        ));
    }

    if witness_path.last() != Some(&query.goal) {
        return Err(CorpusError::inconsistent_data(
            fixture_id,
            "witness_path/goal",
            ArtifactContractLocation::index(witness_path.len() - 1),
            format!("{:?}", witness_path.last()),
        ));
    }

    if !navmesh.path_is_walkable(witness_path) {
        return Err(CorpusError::inconsistent_data(
            fixture_id,
            "witness_path",
            ArtifactContractLocation::NONE,
            "outside-coverage",
        ));
    }

    let actual_cost = polyline_length(witness_path);
    if (actual_cost - expected_cost).abs() > EPSILON {
        return Err(CorpusError::inconsistent_data(
            fixture_id,
            "witness_path/expected_cost",
            ArtifactContractLocation::NONE,
            actual_cost,
        ));
    }

    Ok(())
}

fn polyline_length(path: &[Point2]) -> f64 {
    path.windows(2)
        .map(|pair| pair[0].distance_to(pair[1]))
        .sum()
}
