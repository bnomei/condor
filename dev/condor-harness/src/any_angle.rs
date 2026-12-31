//! Any-angle benchmark grids, correctness fixtures, and solver comparisons.
//!
//! Both pack formats use `format_version = 1`. Benchmark loaders construct
//! grids and requests without running a search. Correctness loaders check
//! reachability and cost against the corner-visibility graph oracle and, for
//! [`AnyAngleOracleLevel::ExactPathAndCost`], compare the witness points too.

mod baseline_harness;

use crate::{
    ArtifactContractLocation, CorpusError as ArtifactDataError, CorpusError as ArtifactLoadError,
};
use condor_core::Point2;
use condor_grid::any_angle::exact_oracle_v0::{
    AnyAngleVisibilityGraphOracle, approximately_equal, recompute_path_cost, validate_path,
};
use condor_grid::{Cell, Grid, Point};
use serde::Deserialize;

use condor_grid::ThetaStar;

/// Any-angle benchmark grids and requests in manifest order.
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
    /// Recorded seed, defaulting to zero for generators that omit it.
    pub generator_seed: Option<u64>,
    /// Generator version recorded for provenance, not used to select the generator.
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

/// Loads the v2 baseline pack `any-angle-promotion-corpus`.
///
/// In the `v2-no-path` slice, tests expect Theta* and Lazy Theta* to miss
/// paths that the visibility graph oracle finds.
///
/// # Errors
///
/// Returns [`ArtifactLoadError`] when the embedded manifest is malformed or a
/// scenario cannot be materialized.
pub fn load_any_angle_baseline_corpus_v2() -> Result<AnyAngleBenchmarkPack, ArtifactLoadError> {
    load_any_angle_benchmark_pack_from_str(include_str!(
        "../fixtures/any-angle/promotion-corpus.toml"
    ))
    .map_err(ArtifactLoadError::any_angle)
}

/// Loads the hand-authored any-angle benchmark corpus (smoke / curated layouts).
///
/// # Errors
///
/// Returns [`ArtifactLoadError`] when the embedded manifest is malformed or a
/// scenario cannot be materialized.
pub fn load_any_angle_hand_authored_benchmark() -> Result<AnyAngleBenchmarkPack, ArtifactLoadError>
{
    load_any_angle_benchmark_pack_from_str(include_str!(
        "../fixtures/any-angle/hand-authored-benchmark.toml"
    ))
    .map_err(ArtifactLoadError::any_angle)
}

/// Materializes an any-angle benchmark pack from a TOML manifest string.
///
/// Embedded fixtures and generated corpora from `condor-bench` use the same
/// layout rules. Generator obstacles are added to the literal blocked cells.
///
/// # Errors
///
/// Returns [`ArtifactDataError`] for malformed TOML, an unsupported pack
/// version, invalid generator settings, or grid construction failures.
pub fn load_any_angle_benchmark_pack_from_str(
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
    /// Expected reachability according to the visibility graph oracle.
    pub expected_found: bool,
    /// If set, Theta* must report no path despite the oracle finding one.
    pub production_no_path: bool,
    /// Required for every reachable case, including the reachability level.
    pub expected_cost: Option<f64>,
    /// A supplied witness must join the request endpoints legally at the declared cost.
    pub witness_path: Option<Vec<Point2>>,
}

/// Comparison requested by a fixture. At every level the loader checks the
/// cost of reachable cases within the oracle's floating-point tolerance.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnyAngleOracleLevel {
    /// A reachable case must supply the oracle's exact point sequence.
    ExactPathAndCost,
    /// Equal-cost paths may use a different point sequence.
    ExactCost,
    /// Tests may restrict their comparison to whether a path exists.
    Reachability,
}

/// Loads `any-angle-correctness-corpus` and checks its expectations against the oracle.
///
/// # Errors
///
/// Returns [`ArtifactLoadError`] for malformed fixtures, invalid witnesses,
/// failed oracle checks, or a Theta* result that contradicts `production_no_path`.
pub fn load_any_angle_correctness_pack() -> Result<AnyAngleCorrectnessPack, ArtifactLoadError> {
    load_any_angle_correctness_pack_from_str(include_str!(
        "../fixtures/any-angle/correctness-corpus.toml"
    ))
    .map_err(ArtifactLoadError::any_angle)
}

/// Checks a correctness manifest against the same oracle as the embedded pack.
///
/// # Errors
///
/// Returns [`ArtifactLoadError`] under the same conditions as
/// [`load_any_angle_correctness_pack`].
pub fn validate_any_angle_correctness_pack_manifest(
    manifest: &str,
) -> Result<AnyAngleCorrectnessPack, ArtifactLoadError> {
    load_any_angle_correctness_pack_from_str(manifest).map_err(ArtifactLoadError::any_angle)
}

/// Checks witness consistency before offline capture regenerates oracle data.
///
/// This checks endpoints, segment legality, and length for supplied witnesses.
/// It does not search for a path, establish optimality, or verify Theta* misses.
///
/// # Errors
///
/// Returns [`ArtifactLoadError`] for malformed fixtures or invalid witnesses.
/// No-path cases must omit costs and nonempty witnesses and cannot set
/// `production_no_path` to true.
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
            grid.set_cell(Point::new(blocked[0], blocked[1]), Cell::Blocked)?;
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
        grid.set_cell(Point::new(blocked[0], blocked[1]), Cell::Blocked)?;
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
        grid.set_cell(Point::new(blocked[0], blocked[1]), Cell::Blocked)?;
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
            if grid.cell(Point::new(x, y)) == Some(Cell::Blocked) {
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
    use crate::grid::generators::{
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

pub use condor_grid::any_angle::{
    AnyAnglePath, AnyAnglePathBuildError, AnyAnglePathfinder, AnyAngleSearchError,
    AnyAngleSearchRequest, AnyAngleSearchResult, AnyAngleSearchStats, has_line_of_sight,
};

pub use baseline_harness::{
    BaselineCorpusId, BaselineExactnessSummary, BaselineHarnessReport, BaselineSolverId,
    BaselineSolverRole, OracleComparisonRecord, compare_solver_vs_oracle,
    evaluate_all_baseline_corpora, evaluate_correctness_pack_baseline, evaluate_promotion_corpora,
    evaluate_standalone_promotion_corpora, evaluate_standalone_promotion_smoke,
    production_baseline_solvers,
};
