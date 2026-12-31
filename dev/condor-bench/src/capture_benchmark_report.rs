//! Write a JSON report for one algorithm over an embedded scenario pack.
//!
//! Capture reruns each search for reachability, path cost, and solver counters.
//! It does not time that run. Performance reports join those results by benchmark
//! ID to existing Criterion `new/estimates.json` files, which can also contain
//! synthetic values from the seed examples. The v2 visibility-graph oracle
//! reports correctness results and diagnostics without reading timing files.

use std::{
    env,
    error::Error,
    fs,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

use crate::{
    any_angle_packs::{load_any_angle_generated_benchmark, load_any_angle_hand_authored_benchmark},
    any_angle_report::{
        ANY_ANGLE_V2_REPORT_FORMAT_VERSION, ANY_ANGLE_V2_SCENARIO_METADATA_VERSION,
        AnyAngleV2EvidenceRole, AnyAngleV2OracleSolverDiagnostics, AnyAngleV2QueryMode,
        AnyAngleV2SolverDiagnostics, AnyAngleV2TimingPhase, CaptureEnvironment,
        algorithm_disclaimer_for_algorithm, anya_solver_diagnostics, build_scenario_metadata,
        is_v2_baseline_pack, reachability_expectation_from_oracle, solver_role_for_algorithm,
        visited_nodes_label_for_algorithm,
    },
    capture::{capture_environment, resolve_estimate_coverage},
};
use condor_geometry::{
    continuous::{PolygonPathfinder, PolygonSearchResult},
    polygonal::{PolygonScene, PolygonSearchRequest},
    topological_fracture_search::TopologicalFractureSearch,
    visibility_graph::VisibilityGraph,
};
use condor_grid::{
    AStar, AnyAnglePathfinder, Anya, Bfs, BidirectionalBfs, Dijkstra, JumpPointSearch,
    LazyThetaStar, Pathfinder, RectangularSymmetryReduction, SearchRequest, SearchResult,
    ThetaStar,
};
use condor_harness::{
    any_angle::{
        AnyAngleBenchmarkPack, AnyAngleBenchmarkScenario, load_any_angle_baseline_corpus_v2,
    },
    benchmark_scenario_pack::{
        BenchmarkScenarioPack, load_atlas_scenario_pack,
        load_community_benchmark_derived_scenario_pack, load_scenario_pack,
        load_story_grid_lab_pack, load_story_weighted_lab_pack, load_weighted_scenario_pack,
    },
    polygonal::{PolygonScenePack, load_polygon_scene_pack, load_polygon_scene_stress_pack},
};
use condor_navmesh::{
    ChannelSearch, Navmesh, NavmeshPathfinder, NavmeshQuery, NavmeshSearchResult, Polyanya,
    PreparedNavmeshBuilder, TAStar, TRAStarBuilder, TRAStarPortalTransitionCacheBuilder,
    TRAStarWaypointDatabaseAdaptiveLruBuilder, TRAStarWaypointDatabaseCostAwareEvictionBuilder,
    TRAStarWaypointDatabaseFixedAdmissionThresholdBuilder,
    TRAStarWaypointDatabaseFixedDemotionRuleBuilder,
    TRAStarWaypointDatabaseFixedPromotionRuleBuilder, TRAStarWaypointDatabaseLazyQueryBuilder,
    TRAStarWaypointDatabasePolicyProfileBuilder, TRAStarWaypointDatabaseStaticBuilder,
    TRAStarWaypointDatabaseTwoTierLruBuilder,
};
use serde::{Deserialize, Serialize};

use crate::{
    navmesh::{NavmeshBenchmarkPack, load_navmesh_benchmark_pack},
    output::report_output_path,
};

const UNIFORM_MANIFEST_PATH: &str = "fixtures/grid/baseline-benchmark.toml";
const WEIGHTED_MANIFEST_PATH: &str = "fixtures/grid/weighted-conformance.toml";
const COMMUNITY_DERIVED_MANIFEST_PATH: &str = "fixtures/grid/community-derived-benchmark.toml";
const STORY_GRID_LAB_MANIFEST_PATH: &str = "fixtures/grid/story/grid-lab.toml";
const STORY_WEIGHTED_LAB_MANIFEST_PATH: &str = "fixtures/grid/story/weighted-lab.toml";
const CONTINUOUS_MANIFEST_PATH: &str = "fixtures/polygon_scene_pack_v0.toml";
const CONTINUOUS_STRESS_MANIFEST_PATH: &str = "fixtures/polygon_scene_stress_pack_v0.toml";
const ATLAS_MANIFEST_PATH: &str = "fixtures/grid/moving-ai-atlas.toml";
const NAVMESH_MANIFEST_PATH: &str = "fixtures/navmesh/benchmark.toml";
const ANY_ANGLE_MANIFEST_PATH: &str = "fixtures/any-angle/hand-authored-benchmark.toml";
const ANY_ANGLE_V1_MANIFEST_PATH: &str = "fixtures/any-angle/generated-benchmark.toml";
const ANY_ANGLE_BASELINE_V2_MANIFEST_PATH: &str = "fixtures/any-angle/promotion-corpus.toml";

/// Selects an embedded scenario pack for capture.
///
/// The CLI accepts short names such as `uniform` and `any-angle-v2`.
/// Some packs also accept their full pack ID.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PackKind {
    /// Uniform-cost grid smoke pack.
    Uniform,
    /// Weighted-cost grid pack.
    Weighted,
    /// Condor-owned community-derived grid fixtures.
    CommunityDerived,
    /// Multi-query grid story pack.
    StoryGridLab,
    /// Multi-query weighted grid story pack.
    StoryWeightedLab,
    /// Continuous polygon starter pack.
    Continuous,
    /// Continuous polygon stress pack.
    ContinuousStress,
    /// Moving AI atlas-backed grid pack.
    Atlas,
    /// Navmesh capture scenarios.
    Navmesh,
    /// Hand-authored any-angle pack.
    AnyAngle,
    /// Generated any-angle pack (v1 corpus).
    AnyAngleV1,
    /// Canonical any-angle v2 baseline / promotion corpus.
    AnyAngleBaselineV2,
}

/// Parsed CLI selection: pack, algorithm, and optional report path override.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaptureSelection {
    pub pack_kind: PackKind,
    pub algorithm: AlgorithmKind,
    pub output_path: Option<PathBuf>,
}

impl CaptureSelection {
    /// Explicit path if set; otherwise [`AlgorithmKind::default_output_path`] for `pack_id`.
    #[must_use]
    pub fn resolved_output_path(&self, pack_id: &str) -> PathBuf {
        self.output_path
            .clone()
            .unwrap_or_else(|| self.algorithm.default_output_path(pack_id))
    }
}

#[derive(Debug, Serialize)]
struct BenchmarkReport {
    format_version: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    scenario_metadata_version: Option<u32>,
    benchmark_command: String,
    algorithm: String,
    pack_id: String,
    manifest_path: String,
    captured_at_epoch_seconds: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    evidence_role: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    capture_environment: Option<CaptureEnvironment>,
    #[serde(skip_serializing_if = "Option::is_none")]
    algorithm_disclaimer: Option<String>,
    scenarios: Vec<ScenarioReport>,
}

#[derive(Debug, Serialize)]
struct ScenarioReport {
    benchmark_id: String,
    scenario_id: String,
    family: String,
    slice: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    map_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    difficulty_bucket: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    width: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    height: Option<usize>,
    movement_model: String,
    cost_model: String,
    benchmark_reason: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    scenario_metadata: Option<crate::any_angle_report::AnyAngleV2ScenarioMetadata>,
    result_found: bool,
    path_cost: Option<f64>,
    visited_nodes: usize,
    visited_nodes_label: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    path_point_count: Option<usize>,
    solver_role: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    solver_diagnostics: Option<AnyAngleV2SolverDiagnostics>,
    timing_measured: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    timing_phase: Option<AnyAngleV2TimingPhase>,
    #[serde(skip_serializing_if = "Option::is_none")]
    timing_ns: Option<TimingNs>,
}

/// Per-iteration estimates in nanoseconds. When Criterion omits the slope,
/// both the point estimate and confidence bounds in `slope_*` come from the median.
#[derive(Debug, Serialize)]
struct TimingNs {
    slope_point_estimate: f64,
    slope_confidence_lower: f64,
    slope_confidence_upper: f64,
    median_point_estimate: f64,
}

#[derive(Debug, Deserialize)]
struct CriterionEstimates {
    median: CriterionStatistic,
    slope: Option<CriterionStatistic>,
}

#[derive(Debug, Deserialize)]
struct CriterionStatistic {
    confidence_interval: CriterionConfidenceInterval,
    point_estimate: f64,
}

#[derive(Debug, Deserialize)]
struct CriterionConfidenceInterval {
    lower_bound: f64,
    upper_bound: f64,
}

/// Runs the capture CLI used by the `capture_benchmark_report` example.
///
/// Looks for estimates under `CONDOR_CRITERION_ROOT` or `target/criterion`.
/// Writes to the explicit path or [`AlgorithmKind::default_output_path`] and
/// prints that path on success.
///
/// # Errors
///
/// Propagates argument, pack loading, and [`capture_report`] errors.
pub fn run_capture_cli() -> Result<(), Box<dyn Error>> {
    let args = env::args().skip(1).collect::<Vec<_>>();
    let selection = capture_selection_from_args(&args)?;
    let pack_id = pack_id_for_kind(selection.pack_kind)?;
    let output_path = selection.resolved_output_path(&pack_id);
    capture_report(
        selection.pack_kind,
        selection.algorithm,
        &criterion_root(),
        &output_path,
    )?;
    println!("{}", output_path.display());

    Ok(())
}

/// Parses positional capture CLI args into a [`CaptureSelection`].
///
/// The pack, algorithm, and output path are optional, in that order. An
/// algorithm alone selects its default pack; a pack alone selects its default
/// algorithm. With neither, capture uses BFS on the uniform grid pack.
/// An unrecognized token is treated as an output path when it stands alone
/// or is the final argument immediately after a pack name.
///
/// # Errors
///
/// Rejects invalid argument sequences and unsupported pack/algorithm pairs.
pub fn capture_selection_from_args(args: &[String]) -> Result<CaptureSelection, Box<dyn Error>> {
    match args {
        [] => finalize_selection(None, None, None),
        [single] => {
            if let Some(pack_kind) = parse_pack_kind(single) {
                return finalize_selection(Some(pack_kind), None, None);
            }

            match single.parse::<AlgorithmKind>() {
                Ok(algorithm) => finalize_selection(None, Some(algorithm), None),
                Err(_) => finalize_selection(None, None, Some(PathBuf::from(single))),
            }
        }
        [first, second] => {
            if let Some(pack_kind) = parse_pack_kind(first) {
                return match second.parse::<AlgorithmKind>() {
                    Ok(algorithm) => finalize_selection(Some(pack_kind), Some(algorithm), None),
                    Err(_) => {
                        finalize_selection(Some(pack_kind), None, Some(PathBuf::from(second)))
                    }
                };
            }

            match first.parse::<AlgorithmKind>() {
                Ok(algorithm) => {
                    finalize_selection(None, Some(algorithm), Some(PathBuf::from(second)))
                }
                Err(_) => Err(usage().into()),
            }
        }
        [first, second, third] => {
            let Some(pack_kind) = parse_pack_kind(first) else {
                return Err(usage().into());
            };
            let algorithm = second
                .parse::<AlgorithmKind>()
                .map_err(|_| usage().to_string())?;
            finalize_selection(Some(pack_kind), Some(algorithm), Some(PathBuf::from(third)))
        }
        _ => Err(usage().into()),
    }
}

fn finalize_selection(
    pack_kind: Option<PackKind>,
    algorithm: Option<AlgorithmKind>,
    output_path: Option<PathBuf>,
) -> Result<CaptureSelection, Box<dyn Error>> {
    let pack_kind = match (pack_kind, algorithm) {
        (Some(pack_kind), _) => pack_kind,
        (None, Some(AlgorithmKind::Dijkstra)) => PackKind::Weighted,
        (None, Some(AlgorithmKind::VisibilityGraph | AlgorithmKind::TopologicalFractureSearch)) => {
            PackKind::Continuous
        }
        (
            None,
            Some(
                AlgorithmKind::Polyanya
                | AlgorithmKind::ChannelSearch
                | AlgorithmKind::TAStar
                | AlgorithmKind::TRAStar
                | AlgorithmKind::TRAStarPortalTransitionCache
                | AlgorithmKind::TRAStarWaypointDatabaseStatic
                | AlgorithmKind::TRAStarWaypointDatabaseLazyQuery
                | AlgorithmKind::TRAStarWaypointDatabaseAdaptiveLru
                | AlgorithmKind::TRAStarWaypointDatabaseTwoTierLru
                | AlgorithmKind::TRAStarWaypointDatabaseCostAwareEviction
                | AlgorithmKind::TRAStarWaypointDatabaseFixedAdmissionThreshold
                | AlgorithmKind::TRAStarWaypointDatabaseFixedDemotionRule
                | AlgorithmKind::TRAStarWaypointDatabaseFixedPromotionRule
                | AlgorithmKind::TRAStarWaypointDatabasePolicyProfileV1,
            ),
        ) => PackKind::Navmesh,
        (None, Some(AlgorithmKind::VisibilityGraphOracle)) => PackKind::AnyAngleBaselineV2,
        (
            None,
            Some(AlgorithmKind::ThetaStar | AlgorithmKind::LazyThetaStar | AlgorithmKind::Anya),
        ) => PackKind::AnyAngle,
        (None, _) => PackKind::Uniform,
    };
    let algorithm = algorithm.unwrap_or_else(|| AlgorithmKind::default_for_pack(pack_kind));

    if !algorithm.supports_pack(pack_kind) {
        return Err(format!(
            "algorithm '{}' is not valid for the '{}' benchmark pack",
            algorithm.name(),
            pack_kind_name(pack_kind)
        )
        .into());
    }

    Ok(CaptureSelection {
        pack_kind,
        algorithm,
        output_path,
    })
}

fn parse_pack_kind(value: &str) -> Option<PackKind> {
    match value {
        "uniform" | "scenario-pack-v0-alpha" => Some(PackKind::Uniform),
        "weighted" | "weighted-benchmark-pack-v0-alpha" => Some(PackKind::Weighted),
        "community-derived" | "community-benchmark-derived-scenario-pack-v0-alpha" => {
            Some(PackKind::CommunityDerived)
        }
        "story-grid-lab" | "story-grid-lab-pack-v0-alpha" => Some(PackKind::StoryGridLab),
        "story-weighted-lab" | "story-weighted-lab-pack-v0-alpha" => {
            Some(PackKind::StoryWeightedLab)
        }
        "continuous" | "polygon-scene-pack-v0-alpha" => Some(PackKind::Continuous),
        "continuous-stress" | "polygon-scene-stress-pack-v0-alpha" => {
            Some(PackKind::ContinuousStress)
        }
        "atlas" | "moving-ai-atlas-v0-alpha" => Some(PackKind::Atlas),
        "navmesh" | "navmesh-benchmark-pack-v0-alpha" => Some(PackKind::Navmesh),
        "any-angle" => Some(PackKind::AnyAngle),
        "any-angle-v1" => Some(PackKind::AnyAngleV1),
        "any-angle-v2" => Some(PackKind::AnyAngleBaselineV2),
        _ => None,
    }
}

fn pack_kind_name(pack_kind: PackKind) -> &'static str {
    match pack_kind {
        PackKind::Uniform => "uniform",
        PackKind::Weighted => "weighted",
        PackKind::CommunityDerived => "community-derived",
        PackKind::StoryGridLab => "story-grid-lab",
        PackKind::StoryWeightedLab => "story-weighted-lab",
        PackKind::Continuous => "continuous",
        PackKind::ContinuousStress => "continuous-stress",
        PackKind::Atlas => "atlas",
        PackKind::Navmesh => "navmesh",
        PackKind::AnyAngle => "any-angle",
        PackKind::AnyAngleV1 => "any-angle-v1",
        PackKind::AnyAngleBaselineV2 => "any-angle-v2",
    }
}

fn manifest_path(pack_kind: PackKind) -> &'static str {
    match pack_kind {
        PackKind::Uniform => UNIFORM_MANIFEST_PATH,
        PackKind::Weighted => WEIGHTED_MANIFEST_PATH,
        PackKind::CommunityDerived => COMMUNITY_DERIVED_MANIFEST_PATH,
        PackKind::StoryGridLab => STORY_GRID_LAB_MANIFEST_PATH,
        PackKind::StoryWeightedLab => STORY_WEIGHTED_LAB_MANIFEST_PATH,
        PackKind::Continuous => CONTINUOUS_MANIFEST_PATH,
        PackKind::ContinuousStress => CONTINUOUS_STRESS_MANIFEST_PATH,
        PackKind::Atlas => ATLAS_MANIFEST_PATH,
        PackKind::Navmesh => NAVMESH_MANIFEST_PATH,
        PackKind::AnyAngle => ANY_ANGLE_MANIFEST_PATH,
        PackKind::AnyAngleV1 => ANY_ANGLE_V1_MANIFEST_PATH,
        PackKind::AnyAngleBaselineV2 => ANY_ANGLE_BASELINE_V2_MANIFEST_PATH,
    }
}

fn usage() -> &'static str {
    "usage: cargo run --example capture_benchmark_report -- [uniform|weighted|community-derived|story-grid-lab|story-weighted-lab|continuous|continuous-stress|atlas|navmesh|any-angle|any-angle-v1|any-angle-v2] [bfs|astar|bidirectional-bfs|dijkstra|jump-point-search|rectangular-symmetry-reduction|visibility-graph|topological-fracture-search|polyanya|channel-search|ta-star|tra-star|tra-star-portal-transition-cache|tra-star-waypoint-database-static|tra-star-waypoint-database-lazy-query|tra-star-waypoint-database-adaptive-lru|tra-star-waypoint-database-two-tier-lru|tra-star-waypoint-database-cost-aware-eviction|tra-star-waypoint-database-fixed-admission-threshold|tra-star-waypoint-database-fixed-demotion-rule|tra-star-waypoint-database-fixed-promotion-rule|theta-star|lazy-theta-star|anya] [output-path]"
}

fn load_estimates(path: &Path, benchmark_id: &str) -> Result<CriterionEstimates, Box<dyn Error>> {
    let raw = fs::read_to_string(path).map_err(|error| {
        format!(
            "failed to read Criterion estimates for '{benchmark_id}' at '{}': {error}",
            path.display()
        )
    })?;

    serde_json::from_str(&raw).map_err(|error| {
        format!(
            "failed to parse Criterion estimates for '{benchmark_id}' at '{}': {error}",
            path.display()
        )
        .into()
    })
}

fn criterion_root() -> PathBuf {
    env::var_os("CONDOR_CRITERION_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new("target").join("criterion"))
}

/// Writes one report to `output_path`, creating parent directories as needed
/// and replacing any existing file.
///
/// Pass a pair accepted by [`AlgorithmKind::supports_pack`]. Every scenario
/// requires a distinct estimates file under `criterion_root`, except when
/// capturing the untimed v2 oracle. Capture records `benchmark_command` and
/// `manifest_path` as labels; it neither runs that command nor opens that path.
///
/// # Errors
///
/// Returns an error if the pack or estimates cannot be loaded, coverage is
/// incomplete or ambiguous, search fails, or the report cannot be written.
///
/// # Panics
///
/// Can panic if the algorithm has no search implementation for the selected
/// domain or if a prepared navmesh solver fails to preprocess a scenario.
pub fn capture_report(
    pack_kind: PackKind,
    algorithm: AlgorithmKind,
    criterion_root: &Path,
    output_path: &Path,
) -> Result<(), Box<dyn Error>> {
    match pack_kind {
        PackKind::Uniform
        | PackKind::Weighted
        | PackKind::CommunityDerived
        | PackKind::StoryGridLab
        | PackKind::StoryWeightedLab
        | PackKind::Atlas => {
            let pack = match pack_kind {
                PackKind::Uniform => load_scenario_pack()?,
                PackKind::Weighted => load_weighted_scenario_pack()?,
                PackKind::CommunityDerived => load_community_benchmark_derived_scenario_pack()?,
                PackKind::StoryGridLab => load_story_grid_lab_pack()?,
                PackKind::StoryWeightedLab => load_story_weighted_lab_pack()?,
                PackKind::Atlas => load_atlas_scenario_pack()?,
                _ => unreachable!("grid handled in grid arm"),
            };
            capture_grid_report_for_pack(pack_kind, algorithm, pack, criterion_root, output_path)
        }
        PackKind::Continuous | PackKind::ContinuousStress => {
            let pack = match pack_kind {
                PackKind::Continuous => load_polygon_scene_pack()?,
                PackKind::ContinuousStress => load_polygon_scene_stress_pack()?,
                _ => unreachable!("continuous arm only"),
            };
            capture_continuous_report_for_pack(
                pack_kind,
                algorithm,
                pack,
                criterion_root,
                output_path,
            )
        }
        PackKind::Navmesh => {
            let pack = load_navmesh_benchmark_pack()?;
            capture_navmesh_report_for_pack(algorithm, pack, criterion_root, output_path)
        }
        PackKind::AnyAngle => {
            let pack = load_any_angle_hand_authored_benchmark()?;
            capture_any_angle_report_for_pack(
                algorithm,
                pack,
                ANY_ANGLE_MANIFEST_PATH,
                criterion_root,
                output_path,
            )
        }
        PackKind::AnyAngleV1 => {
            let pack = load_any_angle_generated_benchmark()?;
            capture_any_angle_report_for_pack(
                algorithm,
                pack,
                ANY_ANGLE_V1_MANIFEST_PATH,
                criterion_root,
                output_path,
            )
        }
        PackKind::AnyAngleBaselineV2 => {
            let pack = load_any_angle_baseline_corpus_v2()?;
            if algorithm == AlgorithmKind::VisibilityGraphOracle {
                capture_any_angle_oracle_v2_report(
                    pack,
                    ANY_ANGLE_BASELINE_V2_MANIFEST_PATH,
                    output_path,
                )
            } else {
                capture_any_angle_report_for_pack(
                    algorithm,
                    pack,
                    ANY_ANGLE_BASELINE_V2_MANIFEST_PATH,
                    criterion_root,
                    output_path,
                )
            }
        }
    }
}

fn capture_grid_report_for_pack(
    pack_kind: PackKind,
    algorithm: AlgorithmKind,
    pack: BenchmarkScenarioPack,
    criterion_root: &Path,
    output_path: &Path,
) -> Result<(), Box<dyn Error>> {
    if pack.format_version != 1 {
        return Err(format!(
            "unexpected benchmark scenario-pack format version: {}",
            pack.format_version
        )
        .into());
    }

    let benchmark_ids = pack
        .scenarios
        .iter()
        .map(|scenario| scenario.benchmark_id(algorithm.name()))
        .collect::<Vec<_>>();
    let command = benchmark_command_for_pack_kind(pack_kind);
    let resolved_estimates = resolve_estimate_coverage(criterion_root, command, benchmark_ids)?;

    let scenarios = pack
        .scenarios
        .iter()
        .zip(resolved_estimates.iter())
        .map(|(scenario, resolved_benchmark)| {
            let benchmark_id = resolved_benchmark.benchmark_id.clone();
            let result = algorithm.search(&scenario.grid, scenario.request)?;
            let estimates = load_estimates(&resolved_benchmark.estimates_path, &benchmark_id)?;
            let slope = estimates.slope.as_ref().unwrap_or(&estimates.median);

            Ok(ScenarioReport {
                benchmark_id,
                scenario_id: scenario.scenario_id.clone(),
                family: scenario.family.clone(),
                slice: scenario.slice.clone(),
                map_id: scenario.map_id.clone(),
                difficulty_bucket: scenario.difficulty_bucket.clone(),
                width: Some(scenario.width),
                height: Some(scenario.height),
                movement_model: scenario.movement_model.clone(),
                cost_model: scenario.cost_model.clone(),
                benchmark_reason: scenario.benchmark_reason.clone(),
                scenario_metadata: None,
                result_found: result.is_found(),
                path_cost: result.cost().map(|cost| cost as f64),
                visited_nodes: result.visited_nodes(),
                visited_nodes_label: grid_visited_nodes_label(algorithm).to_string(),
                path_point_count: result.path().map(|path| path.len()),
                solver_role: "standalone".to_string(),
                solver_diagnostics: None,
                timing_measured: true,
                timing_phase: None,
                timing_ns: Some(timing_ns_from_estimates(slope, &estimates)),
            })
        })
        .collect::<Result<Vec<_>, Box<dyn Error>>>()?;

    let report = BenchmarkReport {
        format_version: 1,
        scenario_metadata_version: None,
        benchmark_command: command.to_string(),
        algorithm: algorithm.name().to_string(),
        pack_id: pack.pack_id,
        manifest_path: manifest_path(pack_kind).to_string(),
        captured_at_epoch_seconds: SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs(),
        evidence_role: None,
        capture_environment: None,
        algorithm_disclaimer: None,
        scenarios,
    };

    write_report(output_path, &report)
}

fn capture_continuous_report_for_pack(
    pack_kind: PackKind,
    algorithm: AlgorithmKind,
    pack: PolygonScenePack,
    criterion_root: &Path,
    output_path: &Path,
) -> Result<(), Box<dyn Error>> {
    if pack.format_version != 1 {
        return Err(format!(
            "unexpected polygon scene-pack format version: {}",
            pack.format_version
        )
        .into());
    }

    let benchmark_ids = pack
        .scenes
        .iter()
        .map(|fixture| fixture.benchmark_id(algorithm.name()))
        .collect::<Vec<_>>();
    let command = benchmark_command_for_pack_kind(pack_kind);
    let resolved_estimates = resolve_estimate_coverage(criterion_root, command, benchmark_ids)?;

    let scenarios = pack
        .scenes
        .iter()
        .zip(resolved_estimates.iter())
        .map(|(fixture, resolved_benchmark)| {
            let benchmark_id = resolved_benchmark.benchmark_id.clone();
            let result = algorithm.search_polygon(&fixture.scene, fixture.request)?;
            let estimates = load_estimates(&resolved_benchmark.estimates_path, &benchmark_id)?;
            let slope = estimates.slope.as_ref().unwrap_or(&estimates.median);

            Ok(ScenarioReport {
                benchmark_id,
                scenario_id: fixture.scene_id.clone(),
                family: fixture.family.clone(),
                slice: fixture.benchmark_slice().to_string(),
                map_id: None,
                difficulty_bucket: None,
                width: None,
                height: None,
                movement_model: "continuous-2d".to_string(),
                cost_model: "euclidean-exact".to_string(),
                benchmark_reason: fixture.benchmark_reason(),
                scenario_metadata: None,
                result_found: result.is_found(),
                path_cost: result.cost(),
                visited_nodes: result.visited_nodes(),
                visited_nodes_label: "polygon expansions".to_string(),
                path_point_count: result.path().map(|path| path.points().len()),
                solver_role: "standalone".to_string(),
                solver_diagnostics: None,
                timing_measured: true,
                timing_phase: None,
                timing_ns: Some(timing_ns_from_estimates(slope, &estimates)),
            })
        })
        .collect::<Result<Vec<_>, Box<dyn Error>>>()?;

    let report = BenchmarkReport {
        format_version: 1,
        scenario_metadata_version: None,
        benchmark_command: command.to_string(),
        algorithm: algorithm.name().to_string(),
        pack_id: pack.pack_id,
        manifest_path: manifest_path(pack_kind).to_string(),
        captured_at_epoch_seconds: SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs(),
        evidence_role: None,
        capture_environment: None,
        algorithm_disclaimer: None,
        scenarios,
    };

    write_report(output_path, &report)
}

// Prepared navmesh benchmarks time queries separately from preprocessing.
// The replay builds a fresh map but imports only the query estimate.
fn capture_navmesh_report_for_pack(
    algorithm: AlgorithmKind,
    pack: NavmeshBenchmarkPack,
    criterion_root: &Path,
    output_path: &Path,
) -> Result<(), Box<dyn Error>> {
    if pack.format_version != 1 {
        return Err(format!(
            "unexpected navmesh benchmark-pack format version: {}",
            pack.format_version
        )
        .into());
    }

    let benchmark_ids = pack
        .scenarios
        .iter()
        .map(|scenario| scenario.benchmark_id(algorithm.name()))
        .collect::<Vec<_>>();
    let command = match algorithm {
        AlgorithmKind::Polyanya | AlgorithmKind::ChannelSearch | AlgorithmKind::TAStar => {
            "just bench-navmesh-direct"
        }
        _ => "just bench-navmesh-prepared",
    };
    let resolved_estimates = resolve_estimate_coverage(criterion_root, command, benchmark_ids)?;

    let scenarios = pack
        .scenarios
        .iter()
        .zip(resolved_estimates.iter())
        .map(|(scenario, resolved_benchmark)| {
            let benchmark_id = resolved_benchmark.benchmark_id.clone();
            let result = algorithm.search_navmesh(&scenario.navmesh, scenario.query)?;
            let estimates = load_estimates(&resolved_benchmark.estimates_path, &benchmark_id)?;
            let slope = estimates.slope.as_ref().unwrap_or(&estimates.median);

            Ok(ScenarioReport {
                benchmark_id,
                scenario_id: scenario.scenario_id.clone(),
                family: scenario.family.clone(),
                slice: scenario.slice.clone(),
                map_id: None,
                difficulty_bucket: None,
                width: None,
                height: None,
                movement_model: "exact-navmesh".to_string(),
                cost_model: "euclidean-exact".to_string(),
                benchmark_reason: scenario.benchmark_reason.clone(),
                scenario_metadata: None,
                result_found: result.is_found(),
                path_cost: result.cost(),
                visited_nodes: result.visited_nodes(),
                visited_nodes_label: "navmesh expansions".to_string(),
                path_point_count: result.path().map(|path| path.points().len()),
                solver_role: "standalone".to_string(),
                solver_diagnostics: None,
                timing_measured: true,
                timing_phase: None,
                timing_ns: Some(timing_ns_from_estimates(slope, &estimates)),
            })
        })
        .collect::<Result<Vec<_>, Box<dyn Error>>>()?;

    let report = BenchmarkReport {
        format_version: 1,
        scenario_metadata_version: None,
        benchmark_command: benchmark_command_for_pack_kind(PackKind::Navmesh).to_string(),
        algorithm: algorithm.name().to_string(),
        pack_id: pack.pack_id,
        manifest_path: NAVMESH_MANIFEST_PATH.to_string(),
        captured_at_epoch_seconds: SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs(),
        evidence_role: None,
        capture_environment: None,
        algorithm_disclaimer: None,
        scenarios,
    };

    write_report(output_path, &report)
}

fn benchmark_command_for_pack_kind(pack_kind: PackKind) -> &'static str {
    match pack_kind {
        PackKind::Uniform => "just bench-grid-core uniform",
        PackKind::Weighted => "just bench-grid-core weighted",
        PackKind::CommunityDerived => "just bench-grid-core community",
        PackKind::Atlas => "just bench-grid-core atlas",
        PackKind::StoryGridLab => "CONDOR_STORY_STRESS=1 just bench-grid-lab story-grid",
        PackKind::StoryWeightedLab => "just bench-grid-lab story-weighted",
        PackKind::Continuous => "just bench-continuous-core",
        PackKind::ContinuousStress => "just bench-continuous-stress",
        // Portfolio comparisons require the same pack command across both binaries.
        PackKind::Navmesh => "just bench-navmesh-direct && just bench-navmesh-prepared",
        PackKind::AnyAngle => "just bench-any-angle any-angle",
        PackKind::AnyAngleV1 => "just bench-any-angle any-angle-v1",
        PackKind::AnyAngleBaselineV2 => "just bench-any-angle-promotion",
    }
}

fn timing_ns_from_estimates(
    slope: &CriterionStatistic,
    estimates: &CriterionEstimates,
) -> TimingNs {
    TimingNs {
        slope_point_estimate: slope.point_estimate,
        slope_confidence_lower: slope.confidence_interval.lower_bound,
        slope_confidence_upper: slope.confidence_interval.upper_bound,
        median_point_estimate: estimates.median.point_estimate,
    }
}

fn grid_visited_nodes_label(algorithm: AlgorithmKind) -> &'static str {
    match algorithm {
        AlgorithmKind::Dijkstra
        | AlgorithmKind::AStar
        | AlgorithmKind::Bfs
        | AlgorithmKind::BidirectionalBfs
        | AlgorithmKind::JumpPointSearch
        | AlgorithmKind::RectangularSymmetryReduction => "vertex expansions",
        _ => "solver-specific expansions",
    }
}

fn any_angle_solver_diagnostics(algorithm: AlgorithmKind) -> Option<AnyAngleV2SolverDiagnostics> {
    if algorithm == AlgorithmKind::Anya {
        Some(anya_solver_diagnostics())
    } else {
        None
    }
}

/// Writes the visibility-graph oracle's v2 correctness-authority report.
///
/// Requires the v2 baseline pack ID. Each row records the oracle's reachability
/// result as the expected outcome, sets `timing_measured` to false, and omits
/// `timing_ns`. `manifest_path` is copied into the report, not read from disk.
///
/// # Errors
///
/// Returns when format/pack id checks fail, oracle search fails, or the report cannot be written.
pub fn capture_any_angle_oracle_v2_report(
    pack: AnyAngleBenchmarkPack,
    manifest_path: &str,
    output_path: &Path,
) -> Result<(), Box<dyn Error>> {
    use condor_grid::any_angle::exact_oracle_v0::AnyAngleVisibilityGraphOracle;

    if pack.format_version != 1 {
        return Err(format!(
            "unexpected any-angle benchmark-pack format version: {}",
            pack.format_version
        )
        .into());
    }
    if !is_v2_baseline_pack(&pack.pack_id) {
        return Err("oracle v2 capture requires the baseline corpus v2 pack".into());
    }

    let oracle = AnyAngleVisibilityGraphOracle;
    let algorithm = AlgorithmKind::VisibilityGraphOracle.name();
    let pack_id = pack.pack_id.clone();
    let scenarios = pack
        .scenarios
        .iter()
        .map(|scenario| {
            let benchmark_id = scenario.benchmark_id(algorithm);
            let (result, diagnostics) =
                oracle.search_with_diagnostics(&scenario.grid, scenario.request);
            let result = result?;
            let reachability = reachability_expectation_from_oracle(result.is_found());

            Ok(ScenarioReport {
                benchmark_id,
                scenario_id: scenario.scenario_id.clone(),
                family: scenario.family.clone(),
                slice: scenario.slice.clone(),
                map_id: None,
                difficulty_bucket: None,
                width: Some(scenario.width),
                height: Some(scenario.height),
                movement_model: "any-angle-grid".to_string(),
                cost_model: "euclidean-exact".to_string(),
                benchmark_reason: scenario.benchmark_reason.clone(),
                scenario_metadata: Some(build_scenario_metadata(
                    scenario,
                    &pack_id,
                    AnyAngleV2QueryMode::OneShot,
                    Some(reachability),
                )),
                result_found: result.is_found(),
                path_cost: result.cost(),
                visited_nodes: result.visited_nodes(),
                visited_nodes_label: visited_nodes_label_for_algorithm(algorithm).to_string(),
                path_point_count: result.path().map(|path| path.points().len()),
                solver_role: solver_role_for_algorithm(algorithm).to_string(),
                solver_diagnostics: Some(AnyAngleV2SolverDiagnostics::Oracle(
                    AnyAngleV2OracleSolverDiagnostics {
                        boundary_edges: diagnostics.boundary_edges,
                        retained_corners: diagnostics.retained_corners,
                        visibility_checks: diagnostics.visibility_checks,
                        accepted_edges: diagnostics.accepted_edges,
                        settled_nodes: diagnostics.settled_nodes,
                        relaxations: diagnostics.relaxations,
                        pushes: diagnostics.pushes,
                        stale_pops: diagnostics.stale_pops,
                        frontier_peak: diagnostics.frontier_peak,
                        path_point_count: diagnostics.path_point_count,
                    },
                )),
                timing_measured: false,
                timing_phase: None,
                timing_ns: None,
            })
        })
        .collect::<Result<Vec<_>, Box<dyn Error>>>()?;

    let environment = capture_environment(&pack_id);
    let report = BenchmarkReport {
        format_version: ANY_ANGLE_V2_REPORT_FORMAT_VERSION,
        scenario_metadata_version: Some(ANY_ANGLE_V2_SCENARIO_METADATA_VERSION),
        benchmark_command: "not measured (correctness-authority capture)".to_string(),
        algorithm: algorithm.to_string(),
        pack_id,
        manifest_path: manifest_path.to_string(),
        captured_at_epoch_seconds: SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs(),
        evidence_role: Some(evidence_role_label(
            AnyAngleV2EvidenceRole::CorrectnessAuthority,
        )),
        capture_environment: Some(environment),
        algorithm_disclaimer: algorithm_disclaimer_for_algorithm(algorithm).map(str::to_string),
        scenarios,
    };

    write_report(output_path, &report)
}

/// Captures an any-angle performance report for one algorithm over an already-loaded pack.
///
/// The v2 baseline pack ID selects the v2 report format with scenario metadata
/// and cold one-shot timing. `manifest_path` is a report label. Anya diagnostics
/// identify oracle delegation regardless of report version.
///
/// # Errors
///
/// Returns an error if the pack version is unsupported, estimates are missing,
/// ambiguous, or invalid, search fails, or the report cannot be written.
///
/// # Panics
///
/// Search dispatch panics for algorithms other than `ThetaStar`, `LazyThetaStar`,
/// or `Anya`. Use [`capture_any_angle_oracle_v2_report`] for the untimed oracle.
pub fn capture_any_angle_report_for_pack(
    algorithm: AlgorithmKind,
    pack: AnyAngleBenchmarkPack,
    manifest_path: &str,
    criterion_root: &Path,
    output_path: &Path,
) -> Result<(), Box<dyn Error>> {
    if pack.format_version != 1 {
        return Err(format!(
            "unexpected any-angle benchmark-pack format version: {}",
            pack.format_version
        )
        .into());
    }

    let v2_report = is_v2_baseline_pack(&pack.pack_id);
    let benchmark_command = benchmark_command_for_pack_kind(if v2_report {
        PackKind::AnyAngleBaselineV2
    } else if pack.pack_id == "any-angle-generated-benchmark" {
        PackKind::AnyAngleV1
    } else {
        PackKind::AnyAngle
    });
    let pack_id = pack.pack_id.clone();
    let benchmark_ids = pack
        .scenarios
        .iter()
        .map(|scenario: &AnyAngleBenchmarkScenario| scenario.benchmark_id(algorithm.name()))
        .collect::<Vec<_>>();
    let resolved_estimates =
        resolve_estimate_coverage(criterion_root, benchmark_command, benchmark_ids)?;

    let scenarios = pack
        .scenarios
        .iter()
        .zip(resolved_estimates.iter())
        .map(|(scenario, resolved_benchmark)| {
            let benchmark_id = resolved_benchmark.benchmark_id.clone();
            let result = algorithm.search_any_angle(&scenario.grid, scenario.request)?;
            let estimates = load_estimates(&resolved_benchmark.estimates_path, &benchmark_id)?;
            let slope = estimates.slope.as_ref().unwrap_or(&estimates.median);
            let path_point_count = result.path().map(|path| path.points().len());
            let scenario_metadata = v2_report.then(|| {
                build_scenario_metadata(scenario, &pack_id, AnyAngleV2QueryMode::OneShot, None)
            });

            Ok(ScenarioReport {
                benchmark_id,
                scenario_id: scenario.scenario_id.clone(),
                family: scenario.family.clone(),
                slice: scenario.slice.clone(),
                map_id: None,
                difficulty_bucket: None,
                width: Some(scenario.width),
                height: Some(scenario.height),
                movement_model: "any-angle-grid".to_string(),
                cost_model: "euclidean-exact".to_string(),
                benchmark_reason: scenario.benchmark_reason.clone(),
                scenario_metadata,
                result_found: result.is_found(),
                path_cost: result.cost(),
                visited_nodes: result.visited_nodes(),
                visited_nodes_label: visited_nodes_label_for_algorithm(algorithm.name())
                    .to_string(),
                path_point_count,
                solver_role: solver_role_for_algorithm(algorithm.name()).to_string(),
                solver_diagnostics: any_angle_solver_diagnostics(algorithm),
                timing_measured: true,
                timing_phase: v2_report.then_some(AnyAngleV2TimingPhase::ColdOneShot),
                timing_ns: Some(timing_ns_from_estimates(slope, &estimates)),
            })
        })
        .collect::<Result<Vec<_>, Box<dyn Error>>>()?;

    let environment = v2_report.then(|| capture_environment(&pack_id));
    let report = BenchmarkReport {
        format_version: if v2_report {
            ANY_ANGLE_V2_REPORT_FORMAT_VERSION
        } else {
            1
        },
        scenario_metadata_version: v2_report.then_some(ANY_ANGLE_V2_SCENARIO_METADATA_VERSION),
        benchmark_command: benchmark_command.to_string(),
        algorithm: algorithm.name().to_string(),
        pack_id,
        manifest_path: manifest_path.to_string(),
        captured_at_epoch_seconds: SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs(),
        evidence_role: v2_report.then_some(evidence_role_label(
            AnyAngleV2EvidenceRole::PerformanceOneShot,
        )),
        capture_environment: environment,
        algorithm_disclaimer: algorithm_disclaimer_for_algorithm(algorithm.name())
            .map(str::to_string),
        scenarios,
    };

    write_report(output_path, &report)
}

fn evidence_role_label(role: AnyAngleV2EvidenceRole) -> String {
    match role {
        AnyAngleV2EvidenceRole::PerformanceOneShot => "performance-one-shot".to_string(),
        AnyAngleV2EvidenceRole::CorrectnessAuthority => "correctness-authority".to_string(),
        AnyAngleV2EvidenceRole::PerformancePrepared => "performance-prepared".to_string(),
    }
}

fn pack_id_for_kind(pack_kind: PackKind) -> Result<String, Box<dyn Error>> {
    match pack_kind {
        PackKind::Uniform => Ok(load_scenario_pack()?.pack_id),
        PackKind::Weighted => Ok(load_weighted_scenario_pack()?.pack_id),
        PackKind::CommunityDerived => Ok(load_community_benchmark_derived_scenario_pack()?.pack_id),
        PackKind::StoryGridLab => Ok(load_story_grid_lab_pack()?.pack_id),
        PackKind::StoryWeightedLab => Ok(load_story_weighted_lab_pack()?.pack_id),
        PackKind::Atlas => Ok(load_atlas_scenario_pack()?.pack_id),
        PackKind::Continuous => Ok(load_polygon_scene_pack()?.pack_id),
        PackKind::ContinuousStress => Ok(load_polygon_scene_stress_pack()?.pack_id),
        PackKind::Navmesh => Ok(load_navmesh_benchmark_pack()?.pack_id),
        PackKind::AnyAngle => Ok(load_any_angle_hand_authored_benchmark()?.pack_id),
        PackKind::AnyAngleV1 => Ok(load_any_angle_generated_benchmark()?.pack_id),
        PackKind::AnyAngleBaselineV2 => Ok(load_any_angle_baseline_corpus_v2()?.pack_id),
    }
}

fn write_report(path: &Path, report: &BenchmarkReport) -> Result<(), Box<dyn Error>> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    let json = serde_json::to_string_pretty(report)?;
    fs::write(path, json)?;
    Ok(())
}

/// Selects the solver to replay for a capture.
///
/// [`Self::name`] is the CLI token and report algorithm ID. For timed captures
/// it also prefixes the Criterion benchmark ID. See [`Self::supports_pack`]
/// for the combinations accepted by the CLI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlgorithmKind {
    Bfs,
    AStar,
    BidirectionalBfs,
    Dijkstra,
    JumpPointSearch,
    RectangularSymmetryReduction,
    VisibilityGraph,
    TopologicalFractureSearch,
    Polyanya,
    ChannelSearch,
    TAStar,
    TRAStar,
    TRAStarPortalTransitionCache,
    TRAStarWaypointDatabaseStatic,
    TRAStarWaypointDatabaseLazyQuery,
    TRAStarWaypointDatabaseAdaptiveLru,
    TRAStarWaypointDatabaseTwoTierLru,
    TRAStarWaypointDatabaseCostAwareEviction,
    TRAStarWaypointDatabaseFixedAdmissionThreshold,
    TRAStarWaypointDatabaseFixedDemotionRule,
    TRAStarWaypointDatabaseFixedPromotionRule,
    TRAStarWaypointDatabasePolicyProfileV1,
    ThetaStar,
    LazyThetaStar,
    Anya,
    /// Exact any-angle oracle used only as correctness-authority capture (no Criterion timing).
    VisibilityGraphOracle,
}

impl AlgorithmKind {
    /// Stable kebab-case algorithm ID used in report JSON and benchmark IDs.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Bfs => "bfs",
            Self::AStar => "astar",
            Self::BidirectionalBfs => "bidirectional-bfs",
            Self::Dijkstra => "dijkstra",
            Self::JumpPointSearch => "jump-point-search",
            Self::RectangularSymmetryReduction => "rectangular-symmetry-reduction",
            Self::VisibilityGraph => "visibility-graph",
            Self::TopologicalFractureSearch => "topological-fracture-search",
            Self::Polyanya => "polyanya",
            Self::ChannelSearch => "channel-search",
            Self::TAStar => "ta-star",
            Self::TRAStar => "tra-star",
            Self::TRAStarPortalTransitionCache => "tra-star-portal-transition-cache",
            Self::TRAStarWaypointDatabaseStatic => "tra-star-waypoint-database-static",
            Self::TRAStarWaypointDatabaseLazyQuery => "tra-star-waypoint-database-lazy-query",
            Self::TRAStarWaypointDatabaseAdaptiveLru => "tra-star-waypoint-database-adaptive-lru",
            Self::TRAStarWaypointDatabaseTwoTierLru => "tra-star-waypoint-database-two-tier-lru",
            Self::TRAStarWaypointDatabaseCostAwareEviction => {
                "tra-star-waypoint-database-cost-aware-eviction"
            }
            Self::TRAStarWaypointDatabaseFixedAdmissionThreshold => {
                "tra-star-waypoint-database-fixed-admission-threshold"
            }
            Self::TRAStarWaypointDatabaseFixedDemotionRule => {
                "tra-star-waypoint-database-fixed-demotion-rule"
            }
            Self::TRAStarWaypointDatabaseFixedPromotionRule => {
                "tra-star-waypoint-database-fixed-promotion-rule"
            }
            Self::TRAStarWaypointDatabasePolicyProfileV1 => {
                "tra-star-waypoint-database-policy-profile-v1"
            }
            Self::ThetaStar => "theta-star",
            Self::LazyThetaStar => "lazy-theta-star",
            Self::Anya => "anya",
            Self::VisibilityGraphOracle => "visibility-graph-oracle",
        }
    }

    /// Default algorithm when the CLI omits an explicit algorithm token for `pack_kind`.
    #[must_use]
    pub fn default_for_pack(pack_kind: PackKind) -> Self {
        match pack_kind {
            PackKind::Uniform | PackKind::Atlas => Self::Bfs,
            PackKind::CommunityDerived | PackKind::StoryGridLab => Self::AStar,
            PackKind::Weighted | PackKind::StoryWeightedLab => Self::Dijkstra,
            PackKind::Continuous | PackKind::ContinuousStress => Self::VisibilityGraph,
            PackKind::Navmesh => Self::Polyanya,
            PackKind::AnyAngle | PackKind::AnyAngleBaselineV2 => Self::ThetaStar,
            PackKind::AnyAngleV1 => Self::Anya,
        }
    }

    /// Default report path: `{name}-{pack_id}.json` under the evidence reports root.
    #[must_use]
    pub fn default_output_path(self, pack_id: &str) -> PathBuf {
        report_output_path(&format!("{}-{pack_id}", self.name()))
    }

    /// Whether this algorithm may be captured against `pack_kind`.
    #[must_use]
    pub fn supports_pack(self, pack_kind: PackKind) -> bool {
        match pack_kind {
            PackKind::Atlas => matches!(self, Self::Bfs | Self::AStar),
            PackKind::Uniform | PackKind::CommunityDerived | PackKind::StoryGridLab => matches!(
                self,
                Self::Bfs
                    | Self::AStar
                    | Self::BidirectionalBfs
                    | Self::JumpPointSearch
                    | Self::RectangularSymmetryReduction
            ),
            PackKind::Weighted | PackKind::StoryWeightedLab => {
                matches!(self, Self::Dijkstra | Self::AStar)
            }
            PackKind::Continuous | PackKind::ContinuousStress => matches!(
                self,
                Self::VisibilityGraph | Self::TopologicalFractureSearch
            ),
            PackKind::Navmesh => {
                matches!(
                    self,
                    Self::Polyanya
                        | Self::ChannelSearch
                        | Self::TAStar
                        | Self::TRAStar
                        | Self::TRAStarPortalTransitionCache
                        | Self::TRAStarWaypointDatabaseStatic
                        | Self::TRAStarWaypointDatabaseLazyQuery
                        | Self::TRAStarWaypointDatabaseAdaptiveLru
                        | Self::TRAStarWaypointDatabaseTwoTierLru
                        | Self::TRAStarWaypointDatabaseCostAwareEviction
                        | Self::TRAStarWaypointDatabaseFixedAdmissionThreshold
                        | Self::TRAStarWaypointDatabaseFixedDemotionRule
                        | Self::TRAStarWaypointDatabaseFixedPromotionRule
                        | Self::TRAStarWaypointDatabasePolicyProfileV1
                )
            }
            PackKind::AnyAngleV1 => self == Self::Anya,
            PackKind::AnyAngle => {
                matches!(self, Self::ThetaStar | Self::LazyThetaStar | Self::Anya)
            }
            PackKind::AnyAngleBaselineV2 => matches!(
                self,
                Self::ThetaStar | Self::LazyThetaStar | Self::Anya | Self::VisibilityGraphOracle
            ),
        }
    }

    fn search(self, grid: &condor_grid::Grid, request: SearchRequest) -> SearchResult {
        match self {
            Self::Bfs => Bfs.search(grid, request),
            Self::AStar => AStar.search(grid, request),
            Self::BidirectionalBfs => BidirectionalBfs.search(grid, request),
            Self::Dijkstra => Dijkstra.search(grid, request),
            Self::JumpPointSearch => JumpPointSearch.search(grid, request),
            Self::RectangularSymmetryReduction => {
                RectangularSymmetryReduction.search(grid, request)
            }
            _ => unreachable!("unsupported algorithm for grid search"),
        }
    }

    fn search_polygon(
        self,
        scene: &PolygonScene,
        request: PolygonSearchRequest,
    ) -> PolygonSearchResult {
        match self {
            Self::VisibilityGraph => VisibilityGraph.search(scene, request),
            Self::TopologicalFractureSearch => TopologicalFractureSearch.search(scene, request),
            _ => unreachable!("unsupported algorithm for polygon search"),
        }
    }

    fn search_navmesh(self, navmesh: &Navmesh, query: NavmeshQuery) -> NavmeshSearchResult {
        match self {
            Self::Polyanya => Polyanya.search(navmesh, query),
            Self::ChannelSearch => ChannelSearch.search(navmesh, query),
            Self::TAStar => TAStar.search(navmesh, query),
            Self::TRAStar => TRAStarBuilder
                .preprocess(navmesh)
                .expect("TRA* preprocess should succeed on navmesh scenarios")
                .search(query),
            Self::TRAStarPortalTransitionCache => TRAStarPortalTransitionCacheBuilder
                .preprocess(navmesh)
                .expect("cached TRA* preprocess should succeed on navmesh scenarios")
                .search(query),
            Self::TRAStarWaypointDatabaseStatic => TRAStarWaypointDatabaseStaticBuilder
                .preprocess(navmesh)
                .expect("waypoint-database TRA* preprocess should succeed on navmesh scenarios")
                .search(query),
            Self::TRAStarWaypointDatabaseLazyQuery => TRAStarWaypointDatabaseLazyQueryBuilder
                .preprocess(navmesh)
                .expect(
                    "lazy waypoint-database TRA* preprocess should succeed on navmesh scenarios",
                )
                .search(query),
            Self::TRAStarWaypointDatabaseAdaptiveLru => {
                TRAStarWaypointDatabaseAdaptiveLruBuilder
                    .preprocess(navmesh)
                    .expect(
                        "adaptive-lru waypoint-database TRA* preprocess should succeed on navmesh scenarios",
                    )
                    .search(query)
            }
            Self::TRAStarWaypointDatabaseTwoTierLru => {
                TRAStarWaypointDatabaseTwoTierLruBuilder
                    .preprocess(navmesh)
                    .expect(
                        "two-tier-lru waypoint-database TRA* preprocess should succeed on navmesh scenarios",
                    )
                    .search(query)
            }
            Self::TRAStarWaypointDatabaseCostAwareEviction => {
                TRAStarWaypointDatabaseCostAwareEvictionBuilder
                    .preprocess(navmesh)
                    .expect(
                        "cost-aware waypoint-database TRA* preprocess should succeed on navmesh scenarios",
                    )
                    .search(query)
            }
            Self::TRAStarWaypointDatabaseFixedAdmissionThreshold => {
                TRAStarWaypointDatabaseFixedAdmissionThresholdBuilder
                    .preprocess(navmesh)
                    .expect(
                        "fixed-threshold waypoint-database TRA* preprocess should succeed on navmesh scenarios",
                    )
                    .search(query)
            }
            Self::TRAStarWaypointDatabaseFixedDemotionRule => {
                TRAStarWaypointDatabaseFixedDemotionRuleBuilder
                    .preprocess(navmesh)
                    .expect(
                        "fixed-demotion waypoint-database TRA* preprocess should succeed on navmesh scenarios",
                    )
                    .search(query)
            }
            Self::TRAStarWaypointDatabaseFixedPromotionRule => {
                TRAStarWaypointDatabaseFixedPromotionRuleBuilder
                    .preprocess(navmesh)
                    .expect(
                        "fixed-promotion waypoint-database TRA* preprocess should succeed on navmesh scenarios",
                    )
                    .search(query)
            }
            Self::TRAStarWaypointDatabasePolicyProfileV1 => {
                TRAStarWaypointDatabasePolicyProfileBuilder::default()
                    .preprocess(navmesh)
                    .expect(
                        "policy-profile waypoint-database TRA* preprocess should succeed on navmesh scenarios",
                    )
                    .search(query)
            }
            _ => unreachable!("unsupported algorithm for navmesh search"),
        }
    }

    fn search_any_angle(
        self,
        grid: &condor_grid::Grid,
        request: condor_grid::AnyAngleSearchRequest,
    ) -> condor_grid::AnyAngleSearchResult {
        match self {
            Self::ThetaStar => ThetaStar.search(grid, request),
            Self::LazyThetaStar => LazyThetaStar.search(grid, request),
            Self::Anya => Anya.search(grid, request),
            _ => unreachable!("unsupported algorithm for any-angle search"),
        }
    }
}

impl std::str::FromStr for AlgorithmKind {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "bfs" => Ok(Self::Bfs),
            "astar" => Ok(Self::AStar),
            "bidirectional-bfs" => Ok(Self::BidirectionalBfs),
            "dijkstra" => Ok(Self::Dijkstra),
            "jump-point-search" => Ok(Self::JumpPointSearch),
            "rectangular-symmetry-reduction" => Ok(Self::RectangularSymmetryReduction),
            "visibility-graph" => Ok(Self::VisibilityGraph),
            "topological-fracture-search" => Ok(Self::TopologicalFractureSearch),
            "polyanya" => Ok(Self::Polyanya),
            "channel-search" => Ok(Self::ChannelSearch),
            "ta-star" => Ok(Self::TAStar),
            "tra-star" => Ok(Self::TRAStar),
            "tra-star-portal-transition-cache" => Ok(Self::TRAStarPortalTransitionCache),
            "tra-star-waypoint-database-static" => Ok(Self::TRAStarWaypointDatabaseStatic),
            "tra-star-waypoint-database-lazy-query" => Ok(Self::TRAStarWaypointDatabaseLazyQuery),
            "tra-star-waypoint-database-adaptive-lru" => {
                Ok(Self::TRAStarWaypointDatabaseAdaptiveLru)
            }
            "tra-star-waypoint-database-two-tier-lru" => {
                Ok(Self::TRAStarWaypointDatabaseTwoTierLru)
            }
            "tra-star-waypoint-database-cost-aware-eviction" => {
                Ok(Self::TRAStarWaypointDatabaseCostAwareEviction)
            }
            "tra-star-waypoint-database-fixed-admission-threshold" => {
                Ok(Self::TRAStarWaypointDatabaseFixedAdmissionThreshold)
            }
            "tra-star-waypoint-database-fixed-demotion-rule" => {
                Ok(Self::TRAStarWaypointDatabaseFixedDemotionRule)
            }
            "tra-star-waypoint-database-fixed-promotion-rule" => {
                Ok(Self::TRAStarWaypointDatabaseFixedPromotionRule)
            }
            "tra-star-waypoint-database-policy-profile-v1" => {
                Ok(Self::TRAStarWaypointDatabasePolicyProfileV1)
            }
            "theta-star" => Ok(Self::ThetaStar),
            "lazy-theta-star" => Ok(Self::LazyThetaStar),
            "anya" => Ok(Self::Anya),
            "visibility-graph-oracle" => Ok(Self::VisibilityGraphOracle),
            _ => Err(format!("unsupported algorithm '{value}'")),
        }
    }
}
