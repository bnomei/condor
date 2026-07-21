//! Any-angle grid pathfinding types, line-of-sight checks, and benchmark fixtures.
//!
//! Any-angle search uses continuous coordinates on a blocked grid with Euclidean
//! edge costs between mutually visible points.
//!
//! Exact-cost correctness for the frozen v0 domain is judged by the independent
//! corner-visibility oracle (`src/algorithms/any_angle_visibility_graph.rs`),
//! not by production [`has_line_of_sight`] alone. See `docs/any-angle-geometry-v0.md`.

#[path = "../../../src/any_angle/baseline_harness.rs"]
mod baseline_harness;

use serde::Deserialize;
use std::{error::Error, fmt};

use crate::{
    ArtifactContractLocation,
    algorithms::any_angle_visibility_graph::AnyAngleVisibilityGraphOracle,
    algorithms::theta_star::ThetaStar,
    any_angle_geometry::{
        approximately_equal, recompute_path_cost, sampling_segment_is_legal, validate_path,
    },
    error::{ArtifactDataError, ArtifactLoadError},
    grid::Grid,
    point::Point,
    polygonal::Point2,
    search::SearchOutcome,
};

/// Embedded any-angle benchmark pack with prebuilt grids and requests.
#[derive(Debug, Clone, PartialEq)]
pub struct AnyAngleBenchmarkPack {
    pub pack_id: String,
    pub format_version: u32,
    pub scenarios: Vec<AnyAngleBenchmarkScenario>,
}

/// One any-angle benchmark scenario with grid, request, and catalog metadata.
#[derive(Debug, Clone, PartialEq)]
pub struct AnyAngleBenchmarkScenario {
    pub benchmark_path: String,
    pub scenario_id: String,
    pub family: String,
    pub slice: String,
    pub benchmark_reason: String,
    pub width: usize,
    pub height: usize,
    pub grid: Grid,
    pub request: AnyAngleSearchRequest,
    /// Generator kind when the grid was produced procedurally (`None` for literal layouts).
    pub generator_kind: Option<String>,
    /// Reproducible generator seed when applicable.
    pub generator_seed: Option<u64>,
    /// Generator schema version when applicable.
    pub generator_version: Option<u32>,
    /// Blocked cells after materialization (literal + generated).
    pub blocked_cell_count: usize,
}

impl AnyAngleBenchmarkScenario {
    /// Criterion-style id joining `algorithm` with this scenario's benchmark path.
    #[must_use]
    pub fn benchmark_id(&self, algorithm: &str) -> String {
        format!("{algorithm}/{}", self.benchmark_path)
    }
}

/// Loads the embedded any-angle benchmark pack.
///
/// # Errors
///
/// Returns [`ArtifactLoadError`] when the embedded manifest is malformed or a
/// scenario cannot be materialized.
pub fn load_any_angle_benchmark_pack() -> Result<AnyAngleBenchmarkPack, ArtifactLoadError> {
    load_any_angle_benchmark_pack_from_str(include_str!(
        "../../../fixtures/any_angle_benchmark_pack_v0.toml"
    ))
    .map_err(ArtifactLoadError::any_angle)
}

/// Loads the v1 any-angle benchmark pack (generator-backed topology families).
///
/// # Errors
///
/// Returns [`ArtifactLoadError`] when the embedded manifest is malformed or a
/// scenario cannot be materialized.
pub fn load_any_angle_benchmark_pack_v1() -> Result<AnyAngleBenchmarkPack, ArtifactLoadError> {
    load_any_angle_benchmark_pack_from_str(include_str!(
        "../../../fixtures/any_angle_benchmark_pack_v1.toml"
    ))
    .map_err(ArtifactLoadError::any_angle)
}

/// Loads the v2 any-angle baseline corpus (canonical same-corpus comparison pack).
///
/// # Errors
///
/// Returns [`ArtifactLoadError`] when the embedded manifest is malformed or a
/// scenario cannot be materialized.
pub fn load_any_angle_baseline_corpus_v2() -> Result<AnyAngleBenchmarkPack, ArtifactLoadError> {
    load_any_angle_benchmark_pack_from_str(include_str!(
        "../../../fixtures/any_angle_baseline_corpus_v2.toml"
    ))
    .map_err(ArtifactLoadError::any_angle)
}

fn load_any_angle_benchmark_pack_from_str(
    manifest: &str,
) -> Result<AnyAngleBenchmarkPack, ArtifactDataError> {
    let pack: AnyAngleBenchmarkPackManifest = toml::from_str(manifest)?;
    if pack.format_version != 1 {
        return Err(ArtifactDataError::unsupported_version(
            "any-angle benchmark pack",
            pack.format_version,
        ));
    }

    let scenarios = pack
        .scenarios
        .into_iter()
        .map(build_benchmark_scenario)
        .collect::<Result<Vec<_>, _>>()?;

    Ok(AnyAngleBenchmarkPack {
        pack_id: pack.pack_id,
        format_version: pack.format_version,
        scenarios,
    })
}

#[derive(Debug, Deserialize)]
struct AnyAngleBenchmarkPackManifest {
    pack_id: String,
    format_version: u32,
    scenarios: Vec<AnyAngleBenchmarkScenarioSpec>,
}

#[derive(Debug, Deserialize)]
struct AnyAngleBenchmarkScenarioSpec {
    scenario_id: String,
    family: String,
    slice: String,
    benchmark_reason: String,
    width: usize,
    height: usize,
    start: [f64; 2],
    goal: [f64; 2],
    #[serde(default)]
    blocked_cells: Vec<[usize; 2]>,
    #[serde(default)]
    generator: Option<AnyAngleBenchmarkGeneratorSpec>,
}

#[derive(Debug, Deserialize)]
struct AnyAngleBenchmarkGeneratorSpec {
    kind: String,
    #[serde(default = "default_generator_version")]
    version: u32,
    #[serde(default)]
    seed: u64,
    #[serde(default)]
    wall_row: Option<usize>,
    #[serde(default)]
    wall_start_x: Option<usize>,
    #[serde(default)]
    wall_end_x: Option<usize>,
    #[serde(default)]
    gate_spacing: Option<usize>,
    #[serde(default)]
    gate_width: Option<usize>,
    #[serde(default)]
    density_percent: Option<u8>,
    #[serde(default)]
    ribbon_start_x: Option<usize>,
    #[serde(default)]
    ribbon_start_y: Option<usize>,
    #[serde(default)]
    ribbon_step_x: Option<usize>,
    #[serde(default)]
    ribbon_step_y: Option<usize>,
    #[serde(default)]
    ribbon_thickness: Option<usize>,
    #[serde(default)]
    ribbon_length: Option<usize>,
    #[serde(default)]
    partition_spacing: Option<usize>,
    #[serde(default)]
    gap_width: Option<usize>,
}

const fn default_generator_version() -> u32 {
    1
}

/// Embedded any-angle correctness pack with oracle metadata.
#[derive(Debug, Clone, PartialEq)]
pub struct AnyAngleCorrectnessPack {
    pub pack_id: String,
    pub format_version: u32,
    pub scenarios: Vec<AnyAngleCorrectnessScenario>,
}

/// One any-angle correctness scenario with oracle expectations.
#[derive(Debug, Clone, PartialEq)]
pub struct AnyAngleCorrectnessScenario {
    pub scenario_id: String,
    pub family: String,
    pub oracle_level: AnyAngleOracleLevel,
    pub width: usize,
    pub height: usize,
    pub grid: Grid,
    pub request: AnyAngleSearchRequest,
    pub expected_found: bool,
    pub production_no_path: bool,
    pub expected_cost: Option<f64>,
    pub witness_path: Option<Vec<Point2>>,
}

/// Oracle assertion level for any-angle correctness fixtures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnyAngleOracleLevel {
    /// Exact path shape and exact cost.
    ExactPathAndCost,
    /// Exact optimal cost; path shape may vary.
    ExactCost,
    /// Reachability / no-path only.
    Reachability,
}

/// Loads the embedded any-angle correctness pack.
///
/// # Errors
///
/// Returns [`ArtifactLoadError`] when the manifest is malformed or a witness
/// fails independent validation.
pub fn load_any_angle_correctness_pack() -> Result<AnyAngleCorrectnessPack, ArtifactLoadError> {
    load_any_angle_correctness_pack_from_str(include_str!(
        "../../../fixtures/any_angle_correctness_pack_v0.toml"
    ))
    .map_err(ArtifactLoadError::any_angle)
}

/// Validates a correctness-pack manifest string (offline capture readback).
///
/// # Errors
///
/// Returns [`ArtifactLoadError`] when the manifest violates the v0 contract or
/// fails independent oracle verification.
pub fn validate_any_angle_correctness_pack_manifest(
    manifest: &str,
) -> Result<AnyAngleCorrectnessPack, ArtifactLoadError> {
    load_any_angle_correctness_pack_from_str(manifest).map_err(ArtifactLoadError::any_angle)
}

/// Validates manifest witnesses and structural fields without re-running the oracle.
///
/// Offline capture uses this before `--write` so corrupt or regressed witness
/// data cannot be silently replaced by fresh oracle output.
///
/// # Errors
///
/// Returns [`ArtifactLoadError`] when the manifest is malformed or a witness
/// fails independent validation.
pub fn validate_any_angle_correctness_pack_witnesses(
    manifest: &str,
) -> Result<(), ArtifactLoadError> {
    validate_any_angle_correctness_pack_witnesses_from_str(manifest)
        .map_err(ArtifactLoadError::any_angle)
}

fn validate_any_angle_correctness_pack_witnesses_from_str(
    manifest: &str,
) -> Result<(), ArtifactDataError> {
    let pack: AnyAngleCorrectnessPackManifest = toml::from_str(manifest)?;
    if pack.format_version != 1 {
        return Err(ArtifactDataError::unsupported_version(
            "any-angle correctness pack",
            pack.format_version,
        ));
    }

    for spec in pack.scenarios {
        let mut grid = Grid::new(spec.width, spec.height)?;
        for blocked in &spec.blocked_cells {
            grid.set_cell(
                Point::new(blocked[0], blocked[1]),
                crate::grid::Cell::Blocked,
            )?;
        }

        let request = AnyAngleSearchRequest::new(
            Point2::new(spec.start[0], spec.start[1]),
            Point2::new(spec.goal[0], spec.goal[1]),
        );
        let oracle_level = parse_oracle_level(&spec.oracle_level, &spec.scenario_id)?;
        let witness_path = if spec.witness_path.is_empty() {
            None
        } else {
            Some(
                spec.witness_path
                    .iter()
                    .map(|pair| Point2::new(pair[0], pair[1]))
                    .collect::<Vec<_>>(),
            )
        };

        validate_scenario_witnesses(
            &grid,
            &request,
            WitnessExpectation {
                oracle_level,
                expected_found: spec.expected_found,
                production_no_path: spec.production_no_path,
                expected_cost: spec.expected_cost,
                witness_path: witness_path.as_deref(),
                scenario_id: &spec.scenario_id,
            },
        )?;
    }

    Ok(())
}

fn load_any_angle_correctness_pack_from_str(
    manifest: &str,
) -> Result<AnyAngleCorrectnessPack, ArtifactDataError> {
    let pack: AnyAngleCorrectnessPackManifest = toml::from_str(manifest)?;
    if pack.format_version != 1 {
        return Err(ArtifactDataError::unsupported_version(
            "any-angle correctness pack",
            pack.format_version,
        ));
    }

    let scenarios = pack
        .scenarios
        .into_iter()
        .map(build_correctness_scenario)
        .collect::<Result<Vec<_>, _>>()?;

    Ok(AnyAngleCorrectnessPack {
        pack_id: pack.pack_id,
        format_version: pack.format_version,
        scenarios,
    })
}

#[derive(Debug, Deserialize)]
struct AnyAngleCorrectnessPackManifest {
    pack_id: String,
    format_version: u32,
    scenarios: Vec<AnyAngleCorrectnessScenarioSpec>,
}

#[derive(Debug, Deserialize)]
struct AnyAngleCorrectnessScenarioSpec {
    scenario_id: String,
    family: String,
    oracle_level: String,
    width: usize,
    height: usize,
    start: [f64; 2],
    goal: [f64; 2],
    expected_found: bool,
    #[serde(default)]
    production_no_path: bool,
    #[serde(default)]
    expected_cost: Option<f64>,
    #[serde(default)]
    witness_path: Vec<[f64; 2]>,
    #[serde(default)]
    blocked_cells: Vec<[usize; 2]>,
}

fn build_correctness_scenario(
    spec: AnyAngleCorrectnessScenarioSpec,
) -> Result<AnyAngleCorrectnessScenario, ArtifactDataError> {
    let mut grid = Grid::new(spec.width, spec.height)?;
    for blocked in spec.blocked_cells {
        grid.set_cell(
            Point::new(blocked[0], blocked[1]),
            crate::grid::Cell::Blocked,
        )?;
    }

    let request = AnyAngleSearchRequest::new(
        Point2::new(spec.start[0], spec.start[1]),
        Point2::new(spec.goal[0], spec.goal[1]),
    );

    let oracle_level = parse_oracle_level(&spec.oracle_level, &spec.scenario_id)?;
    let witness_path = if spec.witness_path.is_empty() {
        None
    } else {
        Some(
            spec.witness_path
                .iter()
                .map(|pair| Point2::new(pair[0], pair[1]))
                .collect::<Vec<_>>(),
        )
    };

    validate_correctness_oracle(
        &grid,
        &request,
        CorrectnessOracleExpectation {
            oracle_level,
            expected_found: spec.expected_found,
            production_no_path: spec.production_no_path,
            expected_cost: spec.expected_cost,
            witness_path: witness_path.as_deref(),
            scenario_id: &spec.scenario_id,
        },
    )?;

    Ok(AnyAngleCorrectnessScenario {
        scenario_id: spec.scenario_id,
        family: spec.family,
        oracle_level,
        width: spec.width,
        height: spec.height,
        grid,
        request,
        expected_found: spec.expected_found,
        production_no_path: spec.production_no_path,
        expected_cost: spec.expected_cost,
        witness_path,
    })
}

fn parse_oracle_level(
    raw: &str,
    scenario_id: &str,
) -> Result<AnyAngleOracleLevel, ArtifactDataError> {
    match raw {
        "exact-path-and-cost" => Ok(AnyAngleOracleLevel::ExactPathAndCost),
        "exact-cost" => Ok(AnyAngleOracleLevel::ExactCost),
        "reachability" => Ok(AnyAngleOracleLevel::Reachability),
        _ => Err(ArtifactDataError::invalid_value(
            scenario_id,
            "oracle_level",
            ArtifactContractLocation::NONE,
            raw,
        )),
    }
}

struct CorrectnessOracleExpectation<'a> {
    oracle_level: AnyAngleOracleLevel,
    expected_found: bool,
    production_no_path: bool,
    expected_cost: Option<f64>,
    witness_path: Option<&'a [Point2]>,
    scenario_id: &'a str,
}

struct WitnessExpectation<'a> {
    oracle_level: AnyAngleOracleLevel,
    expected_found: bool,
    production_no_path: bool,
    expected_cost: Option<f64>,
    witness_path: Option<&'a [Point2]>,
    scenario_id: &'a str,
}

fn validate_scenario_witnesses(
    grid: &Grid,
    request: &AnyAngleSearchRequest,
    expectation: WitnessExpectation<'_>,
) -> Result<(), ArtifactDataError> {
    let WitnessExpectation {
        oracle_level,
        expected_found,
        production_no_path,
        expected_cost,
        witness_path,
        scenario_id,
    } = expectation;

    if expected_found {
        let Some(expected_cost) = expected_cost else {
            return Err(ArtifactDataError::missing_required_field(
                scenario_id,
                "expected_cost",
            ));
        };
        if let Some(witness) = witness_path {
            if witness.len() < 2 {
                return Err(ArtifactDataError::invalid_value(
                    scenario_id,
                    "witness_path",
                    ArtifactContractLocation::NONE,
                    witness.len(),
                ));
            }
            if witness.first() != Some(&request.start) {
                return Err(ArtifactDataError::inconsistent_data(
                    scenario_id,
                    "witness_path/start",
                    ArtifactContractLocation::index(0),
                    format!("{:?}", witness.first()),
                ));
            }
            if witness.last() != Some(&request.goal) {
                return Err(ArtifactDataError::inconsistent_data(
                    scenario_id,
                    "witness_path/goal",
                    ArtifactContractLocation::index(witness.len() - 1),
                    format!("{:?}", witness.last()),
                ));
            }
            if !validate_path(grid, witness) {
                return Err(ArtifactDataError::inconsistent_data(
                    scenario_id,
                    "witness_path/legality",
                    ArtifactContractLocation::NONE,
                    "illegal witness segment",
                ));
            }
            let witness_cost = recompute_path_cost(witness);
            if !approximately_equal(witness_cost, expected_cost) {
                return Err(ArtifactDataError::inconsistent_data(
                    scenario_id,
                    "witness_path/expected_cost",
                    ArtifactContractLocation::NONE,
                    witness_cost,
                ));
            }
        }
        if matches!(oracle_level, AnyAngleOracleLevel::ExactPathAndCost) && witness_path.is_none() {
            return Err(ArtifactDataError::missing_required_field(
                scenario_id,
                "witness_path",
            ));
        }
    } else {
        if expected_cost.is_some() {
            return Err(ArtifactDataError::inconsistent_data(
                scenario_id,
                "expected_cost",
                ArtifactContractLocation::NONE,
                "unreachable scenario should not declare expected_cost",
            ));
        }
        if witness_path.is_some() {
            return Err(ArtifactDataError::inconsistent_data(
                scenario_id,
                "witness_path",
                ArtifactContractLocation::NONE,
                "unreachable scenario should not declare witness_path",
            ));
        }
        if production_no_path {
            return Err(ArtifactDataError::inconsistent_data(
                scenario_id,
                "production_no_path",
                ArtifactContractLocation::NONE,
                "unreachable scenario must not declare production_no_path",
            ));
        }
    }

    Ok(())
}

fn validate_correctness_oracle(
    grid: &Grid,
    request: &AnyAngleSearchRequest,
    expectation: CorrectnessOracleExpectation<'_>,
) -> Result<(), ArtifactDataError> {
    let CorrectnessOracleExpectation {
        oracle_level,
        expected_found,
        production_no_path,
        expected_cost,
        witness_path,
        scenario_id,
    } = expectation;

    validate_scenario_witnesses(
        grid,
        request,
        WitnessExpectation {
            oracle_level,
            expected_found,
            production_no_path,
            expected_cost,
            witness_path,
            scenario_id,
        },
    )?;

    if expected_found {
        let expected_cost = expected_cost.expect("validated reachable scenario has cost");

        let oracle = AnyAngleVisibilityGraphOracle;
        let oracle_result = oracle.search(grid, *request).map_err(|error| {
            ArtifactDataError::inconsistent_data(
                scenario_id,
                "request",
                ArtifactContractLocation::NONE,
                format!("{error:?}"),
            )
        })?;
        if !oracle_result.is_found() {
            return Err(ArtifactDataError::inconsistent_data(
                scenario_id,
                "expected_found",
                ArtifactContractLocation::NONE,
                "oracle reported no path",
            ));
        }
        let oracle_cost = oracle_result.path().expect("found path").cost();
        if !approximately_equal(oracle_cost, expected_cost) {
            return Err(ArtifactDataError::inconsistent_data(
                scenario_id,
                "expected_cost",
                ArtifactContractLocation::NONE,
                oracle_cost,
            ));
        }

        if matches!(oracle_level, AnyAngleOracleLevel::ExactPathAndCost) {
            let Some(witness) = witness_path else {
                return Err(ArtifactDataError::missing_required_field(
                    scenario_id,
                    "witness_path",
                ));
            };
            let oracle_points = oracle_result.path().expect("found path").points().to_vec();
            if oracle_points != witness {
                return Err(ArtifactDataError::inconsistent_data(
                    scenario_id,
                    "witness_path/shape",
                    ArtifactContractLocation::NONE,
                    "oracle path shape mismatch",
                ));
            }
        }

        if production_no_path {
            let production = ThetaStar.search(grid, *request).map_err(|error| {
                ArtifactDataError::inconsistent_data(
                    scenario_id,
                    "request",
                    ArtifactContractLocation::NONE,
                    format!("{error:?}"),
                )
            })?;
            if production.is_found() {
                return Err(ArtifactDataError::inconsistent_data(
                    scenario_id,
                    "production_no_path",
                    ArtifactContractLocation::NONE,
                    "production Theta* reported a path",
                ));
            }
        }
    } else {
        let oracle = AnyAngleVisibilityGraphOracle;
        let oracle_result = oracle.search(grid, *request).map_err(|error| {
            ArtifactDataError::inconsistent_data(
                scenario_id,
                "request",
                ArtifactContractLocation::NONE,
                format!("{error:?}"),
            )
        })?;
        if oracle_result.is_found() {
            return Err(ArtifactDataError::inconsistent_data(
                scenario_id,
                "expected_found",
                ArtifactContractLocation::NONE,
                "oracle reported a path",
            ));
        }
        if production_no_path {
            let production = ThetaStar.search(grid, *request).map_err(|error| {
                ArtifactDataError::inconsistent_data(
                    scenario_id,
                    "request",
                    ArtifactContractLocation::NONE,
                    format!("{error:?}"),
                )
            })?;
            if production.is_found() {
                return Err(ArtifactDataError::inconsistent_data(
                    scenario_id,
                    "expected_found",
                    ArtifactContractLocation::NONE,
                    "production Theta* reported a path",
                ));
            }
        }
    }

    Ok(())
}

fn build_benchmark_scenario(
    spec: AnyAngleBenchmarkScenarioSpec,
) -> Result<AnyAngleBenchmarkScenario, ArtifactDataError> {
    let mut grid = Grid::new(spec.width, spec.height)?;
    for blocked in &spec.blocked_cells {
        grid.set_cell(
            Point::new(blocked[0], blocked[1]),
            crate::grid::Cell::Blocked,
        )?;
    }
    let (generator_kind, generator_seed, generator_version) =
        if let Some(generator) = spec.generator.as_ref() {
            apply_any_angle_benchmark_generator(&mut grid, generator)?;
            (
                Some(generator.kind.clone()),
                Some(generator.seed),
                Some(generator.version),
            )
        } else {
            (None, None, None)
        };

    let blocked_cell_count = count_blocked_cells(&grid);
    let request = AnyAngleSearchRequest::new(
        Point2::new(spec.start[0], spec.start[1]),
        Point2::new(spec.goal[0], spec.goal[1]),
    );

    Ok(AnyAngleBenchmarkScenario {
        benchmark_path: format!("{}/{}/{}", spec.slice, spec.family, spec.scenario_id),
        scenario_id: spec.scenario_id,
        family: spec.family,
        slice: spec.slice,
        benchmark_reason: spec.benchmark_reason,
        width: spec.width,
        height: spec.height,
        grid,
        request,
        generator_kind,
        generator_seed,
        generator_version,
        blocked_cell_count,
    })
}

fn count_blocked_cells(grid: &Grid) -> usize {
    let mut count = 0usize;
    for y in 0..grid.height() {
        for x in 0..grid.width() {
            if grid.cell(Point::new(x, y)) == Some(crate::grid::Cell::Blocked) {
                count += 1;
            }
        }
    }
    count
}

fn apply_any_angle_benchmark_generator(
    grid: &mut Grid,
    generator: &AnyAngleBenchmarkGeneratorSpec,
) -> Result<(), ArtifactDataError> {
    use crate::grid_generators::{
        apply_alternating_gates, apply_checkerboard, apply_horizontal_wall,
        apply_rooms_and_corridors, apply_salt_and_pepper, apply_staircase_ribbon,
    };

    match generator.kind.as_str() {
        "horizontal_wall" => {
            let row = generator.wall_row.ok_or_else(|| {
                ArtifactDataError::missing_required_field("horizontal_wall generator", "wall_row")
            })?;
            let start_x = generator.wall_start_x.unwrap_or(0);
            let end_x = generator
                .wall_end_x
                .unwrap_or(grid.width().saturating_sub(1));
            apply_horizontal_wall(grid, row, start_x, end_x)
        }
        "alternating_gates" => {
            let row = generator.wall_row.ok_or_else(|| {
                ArtifactDataError::missing_required_field("alternating_gates generator", "wall_row")
            })?;
            let spacing = generator.gate_spacing.unwrap_or(8);
            let width = generator.gate_width.unwrap_or(2);
            apply_alternating_gates(grid, &[row], spacing, width)
        }
        "staircase_ribbon" => apply_staircase_ribbon(
            grid,
            generator.ribbon_start_x.unwrap_or(2),
            generator.ribbon_start_y.unwrap_or(2),
            generator.ribbon_step_x.unwrap_or(3),
            generator.ribbon_step_y.unwrap_or(2),
            generator.ribbon_thickness.unwrap_or(1),
            generator.ribbon_length.unwrap_or(20),
        ),
        "salt_and_pepper" => {
            let density = generator.density_percent.unwrap_or(15);
            apply_salt_and_pepper(grid, generator.seed, density)
        }
        "checkerboard" => apply_checkerboard(grid),
        "rooms_and_corridors" => {
            let spacing = generator.partition_spacing.unwrap_or(8);
            let gap = generator.gap_width.unwrap_or(2);
            apply_rooms_and_corridors(grid, spacing, gap)
        }
        other => Err(ArtifactDataError::invalid_value(
            "any-angle benchmark generator",
            "kind",
            ArtifactContractLocation::NONE,
            other,
        )),
    }
}

/// Start and goal endpoints for an any-angle grid search.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AnyAngleSearchRequest {
    pub start: Point2,
    pub goal: Point2,
}

impl AnyAngleSearchRequest {
    /// Pairs continuous start and goal; validity is checked at search time, not here.
    #[must_use]
    pub fn new(start: Point2, goal: Point2) -> Self {
        Self { start, goal }
    }
}

/// Non-empty polyline in grid coordinates with Euclidean traversal cost.
#[derive(Debug, Clone, PartialEq)]
pub struct AnyAnglePath {
    points: Vec<Point2>,
    cost: f64,
}

/// Error returned when any-angle path construction violates invariants.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum AnyAnglePathBuildError {
    /// `from_points*` require at least one vertex.
    #[error("any-angle paths must contain at least one point")]
    Empty,
}

impl AnyAnglePath {
    /// Builds a path and sets cost to the sum of consecutive Euclidean segments.
    ///
    /// # Errors
    ///
    /// Returns [`AnyAnglePathBuildError::Empty`] when `points` is empty.
    pub fn from_points(points: Vec<Point2>) -> Result<Self, AnyAnglePathBuildError> {
        if points.is_empty() {
            return Err(AnyAnglePathBuildError::Empty);
        }
        let cost = points
            .windows(2)
            .map(|pair| pair[0].distance_to(pair[1]))
            .sum();
        Ok(Self { points, cost })
    }

    /// Builds a path with an explicit cost (callers must ensure consistency with geometry).
    ///
    /// # Errors
    ///
    /// Returns [`AnyAnglePathBuildError::Empty`] when `points` is empty.
    pub fn from_points_with_cost(
        points: Vec<Point2>,
        cost: f64,
    ) -> Result<Self, AnyAnglePathBuildError> {
        if points.is_empty() {
            return Err(AnyAnglePathBuildError::Empty);
        }
        Ok(Self { points, cost })
    }

    /// Ordered continuous vertices from start through goal (inclusive).
    #[must_use]
    pub fn points(&self) -> &[Point2] {
        &self.points
    }

    /// Vertex count (always ≥ 1 for constructed paths).
    #[must_use]
    pub fn len(&self) -> usize {
        self.points.len()
    }

    /// Always `false` for successfully constructed paths (`from_points*` reject empty).
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.points.is_empty()
    }

    /// First vertex.
    ///
    /// # Panics
    ///
    /// Panics if the path is empty (cannot occur for values built via `from_points*`).
    #[must_use]
    pub fn start(&self) -> Point2 {
        self.points[0]
    }

    /// Last vertex.
    ///
    /// # Panics
    ///
    /// Panics if the path is empty (cannot occur for values built via `from_points*`).
    #[must_use]
    pub fn goal(&self) -> Point2 {
        self.points[self.points.len() - 1]
    }

    /// Euclidean polyline length, or the explicit value from `from_points_with_cost`.
    #[must_use]
    pub const fn cost(&self) -> f64 {
        self.cost
    }
}

/// Counters produced by an any-angle search.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct AnyAngleSearchStats {
    pub visited_nodes: usize,
}

/// Invalid any-angle search request (endpoints rejected before search).
///
/// Unreachable but valid endpoints produce
/// [`SearchOutcome::NoPath`], not these variants.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AnyAngleSearchError {
    /// Start is not a valid free-space position on the grid.
    InvalidStart { point: Point2 },
    /// Goal is not a valid free-space position on the grid.
    InvalidGoal { point: Point2 },
}

impl fmt::Display for AnyAngleSearchError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidStart { point } => write!(formatter, "invalid any-angle start: {point:?}"),
            Self::InvalidGoal { point } => write!(formatter, "invalid any-angle goal: {point:?}"),
        }
    }
}

impl Error for AnyAngleSearchError {}

/// Validated result of an any-angle search.
pub type AnyAngleSearchResult =
    Result<SearchOutcome<AnyAnglePath, AnyAngleSearchStats>, AnyAngleSearchError>;

pub(crate) const fn found(path: AnyAnglePath, visited_nodes: usize) -> AnyAngleSearchResult {
    Ok(SearchOutcome::found(
        path,
        AnyAngleSearchStats { visited_nodes },
    ))
}

pub(crate) const fn not_found(visited_nodes: usize) -> AnyAngleSearchResult {
    Ok(SearchOutcome::no_path(AnyAngleSearchStats {
        visited_nodes,
    }))
}

impl SearchOutcome<AnyAnglePath, AnyAngleSearchStats> {
    /// Algorithm-defined visit count from either found or no-path stats.
    #[must_use]
    pub const fn visited_nodes(&self) -> usize {
        self.stats().visited_nodes
    }

    /// Path cost when found; `None` for no-path outcomes.
    #[must_use]
    pub fn cost(&self) -> Option<f64> {
        self.path().map(AnyAnglePath::cost)
    }
}

/// Any-angle grid pathfinding algorithm entrypoint.
///
/// Search uses continuous coordinates on a blocked [`Grid`] with Euclidean edge
/// costs between mutually visible points ([`has_line_of_sight`]).
pub trait AnyAnglePathfinder {
    /// Stable algorithm identifier for benchmarks, logs, and solver portfolios.
    fn name(&self) -> &'static str;

    /// Runs one any-angle search on `grid` for `request`.
    ///
    /// Returns `Err` for invalid endpoints, `Ok(NoPath)` when no route exists,
    /// and `Ok(Found)` with a non-empty polyline when a route is found.
    fn search(&self, grid: &Grid, request: AnyAngleSearchRequest) -> AnyAngleSearchResult;
}

/// Returns whether `start` and `end` are mutually visible on `grid`.
///
/// Coordinates are canonicalized to grid vertices. The check uses the v0
/// no-corner-cut geometry contract through an implementation independent from
/// the oracle's clipping predicate.
#[must_use]
pub fn has_line_of_sight(grid: &Grid, start: Point2, end: Point2) -> bool {
    sampling_segment_is_legal(grid, start, end)
}

pub use baseline_harness::{
    BaselineCorpusId, BaselineExactnessSummary, BaselineHarnessReport, BaselineSolverId,
    BaselineSolverRole, OracleComparisonRecord, compare_solver_vs_oracle,
    evaluate_all_baseline_corpora, evaluate_correctness_pack_baseline, evaluate_promotion_corpora,
    evaluate_standalone_promotion_corpora, evaluate_standalone_promotion_smoke,
    production_baseline_solvers,
};

/// Hidden exports for correctness tests and offline oracle capture.
#[doc(hidden)]
pub mod exact_oracle_v0 {
    pub use crate::algorithms::any_angle_visibility_graph::{
        AnyAngleOracleDiagnostics, AnyAngleSamplingReferenceOracle, AnyAngleVisibilityGraphOracle,
    };
    pub use crate::any_angle_geometry::{
        approximately_equal, canonicalize_grid_vertex, extract_boundary_edges, is_endpoint_valid,
        recompute_path_cost, sampling_segment_is_legal, segment_is_legal, validate_path,
        validate_sampling_path,
    };
}
