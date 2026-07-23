//! Any-angle v2 baseline report metadata shapes and capture helpers.
//!
//! Shared serde contracts for scenario metadata, timing phases, evidence roles, topology
//! counters, and solver diagnostics embedded in any-angle capture reports. Also hosts small
//! builders (`build_scenario_metadata`, reachability tags, solver role/disclaimer tables)
//! used by [`crate::capture_benchmark_report`].
//!
//! # Contract versions
//!
//! - [`ANY_ANGLE_V2_SCENARIO_METADATA_VERSION`] — per-scenario metadata blob.
//! - [`ANY_ANGLE_V2_REPORT_FORMAT_VERSION`] — outer report `format_version` for v2 baseline.
//! - [`ANY_ANGLE_V2_BASELINE_PACK_ID`] — canonical pack id gate for v2-only fields.
//!
//! Does not load fixtures, resolve Criterion estimates, or write files — pure metadata.

use serde::{Deserialize, Serialize};

use condor_core::Point2;
use condor_grid::Grid;
use condor_grid::any_angle::exact_oracle_v0::{
    extract_boundary_edges, retained_visibility_vertices,
};
use condor_harness::any_angle::AnyAngleBenchmarkScenario;

/// Explicit scenario-metadata contract version for any-angle v2 captures.
pub const ANY_ANGLE_V2_SCENARIO_METADATA_VERSION: u32 = 1;

/// Canonical v2 baseline corpus pack id.
pub const ANY_ANGLE_V2_BASELINE_PACK_ID: &str = "any-angle-promotion-corpus";

/// Benchmark report format version for any-angle v2 baseline artifacts.
pub const ANY_ANGLE_V2_REPORT_FORMAT_VERSION: u32 = 2;

/// How a captured scenario was executed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AnyAngleV2QueryMode {
    OneShot,
    Preprocess,
    WarmRepeated,
    #[serde(rename = "warm-batch-32")]
    WarmBatch32,
}

/// Timing phase label for comparable baseline evidence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AnyAngleV2TimingPhase {
    #[serde(rename = "cold-one-shot")]
    ColdOneShot,
    #[serde(rename = "prepared-preprocess")]
    PreparedPreprocess,
    #[serde(rename = "warm-repeated-query")]
    WarmRepeatedQuery,
    #[serde(rename = "warm-batch-32")]
    WarmBatch32,
}

/// Role of a captured benchmark artifact.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AnyAngleV2EvidenceRole {
    PerformanceOneShot,
    CorrectnessAuthority,
    PerformancePrepared,
}

/// Prepared-lane admission classification for a v2 scenario.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AnyAngleV2PreparedAdmission {
    Measure,
    DeferredHeavy,
    Unsupported,
}

/// Endpoint coordinates in a captured scenario.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct AnyAngleV2PointReport {
    pub x: f64,
    pub y: f64,
}

/// Cheap topology counters derivable without extra search work.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnyAngleV2TopologyCounters {
    pub boundary_edge_count: usize,
    pub retained_visibility_vertex_count: usize,
}

/// Reachability expectation when the corpus or oracle makes it known.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnyAngleV2ReachabilityExpectation {
    pub oracle_expected_found: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
}

/// Versioned per-scenario metadata for any-angle v2 captures.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AnyAngleV2ScenarioMetadata {
    pub scenario_metadata_version: u32,
    pub corpus_id: String,
    pub scenario_id: String,
    pub family: String,
    pub slice: String,
    pub grid_width: usize,
    pub grid_height: usize,
    pub blocked_cell_count: usize,
    pub topology_kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generator_seed: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generator_version: Option<u32>,
    pub start: AnyAngleV2PointReport,
    pub goal: AnyAngleV2PointReport,
    pub query_mode: AnyAngleV2QueryMode,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reachability_expectation: Option<AnyAngleV2ReachabilityExpectation>,
    pub topology_counters: AnyAngleV2TopologyCounters,
}

/// Anya capture diagnostics: public search is oracle-supervised.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnyAngleV2AnyaSolverDiagnostics {
    pub implementation: String,
    pub interval_candidate: String,
}

/// Oracle capture diagnostics mirrored from build/query counters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnyAngleV2OracleSolverDiagnostics {
    pub boundary_edges: usize,
    pub retained_corners: usize,
    pub visibility_checks: usize,
    pub accepted_edges: usize,
    pub settled_nodes: usize,
    pub relaxations: usize,
    pub pushes: usize,
    pub stale_pops: usize,
    pub frontier_peak: usize,
    pub path_point_count: usize,
}

/// Prepared build diagnostics in capture reports.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnyAngleV2PreparedBuildDiagnostics {
    pub boundary_edges: usize,
    pub prepared_nodes: usize,
    pub directed_edges: usize,
    pub visibility_checks: usize,
    pub accepted_undirected_edges: usize,
    pub retained_bytes: usize,
}

/// Prepared query diagnostics in capture reports.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct AnyAngleV2PreparedQueryDiagnostics {
    pub endpoint_visibility_tests: usize,
    pub endpoint_accepted_edges: usize,
    pub direct_start_goal_tested: bool,
    pub direct_start_goal_visible: bool,
    pub settled_nodes: usize,
    pub pushes: usize,
    pub stale_pops: usize,
    pub path_point_count: usize,
}

/// Solver-specific diagnostics emitted only when truthful.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AnyAngleV2SolverDiagnostics {
    Anya(AnyAngleV2AnyaSolverDiagnostics),
    Oracle(AnyAngleV2OracleSolverDiagnostics),
    PreparedBuild(AnyAngleV2PreparedBuildDiagnostics),
    PreparedQuery(AnyAngleV2PreparedQueryDiagnostics),
}

/// Capture-time environment metadata with explicit omission when unknown.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CaptureEnvironment {
    pub baseline_git_revision: Option<String>,
    pub candidate_git_revision: Option<String>,
    pub rust_toolchain: Option<String>,
    pub target_triple: Option<String>,
    pub cpu_model: Option<String>,
    pub corpus_version: String,
}

/// Whether `pack_id` is the canonical any-angle v2 baseline corpus pack.
#[must_use]
pub fn is_v2_baseline_pack(pack_id: &str) -> bool {
    pack_id == ANY_ANGLE_V2_BASELINE_PACK_ID
}

/// Derives cheap topology counters from grid geometry without running search.
#[must_use]
pub fn topology_counters_for_grid(grid: &Grid) -> AnyAngleV2TopologyCounters {
    AnyAngleV2TopologyCounters {
        boundary_edge_count: extract_boundary_edges(grid).len(),
        retained_visibility_vertex_count: retained_visibility_vertices(grid).len(),
    }
}

/// Serializes a continuous endpoint into capture-report coordinates.
#[must_use]
pub fn point_report(point: Point2) -> AnyAngleV2PointReport {
    AnyAngleV2PointReport {
        x: point.x,
        y: point.y,
    }
}

/// Corpus-declared reachability expectation for known no-path slices.
///
/// Returns `None` when the slice does not encode a fixed oracle expectation.
#[must_use]
pub fn reachability_expectation_for_slice(
    slice: &str,
) -> Option<AnyAngleV2ReachabilityExpectation> {
    if slice == "v2-no-path" {
        return Some(AnyAngleV2ReachabilityExpectation {
            oracle_expected_found: false,
            source: Some("v2-no-path-slice".to_string()),
        });
    }
    None
}

/// Tags a reachability expectation as derived from a live oracle run.
#[must_use]
pub fn reachability_expectation_from_oracle(
    oracle_found: bool,
) -> AnyAngleV2ReachabilityExpectation {
    AnyAngleV2ReachabilityExpectation {
        oracle_expected_found: oracle_found,
        source: Some("oracle-derived".to_string()),
    }
}

/// Builds versioned scenario metadata for an any-angle v2 capture record.
///
/// Fills topology counters from the scenario grid. When `reachability_expectation`
/// is `None`, falls back to [`reachability_expectation_for_slice`] for known slices.
#[must_use]
pub fn build_scenario_metadata(
    scenario: &AnyAngleBenchmarkScenario,
    corpus_id: &str,
    query_mode: AnyAngleV2QueryMode,
    reachability_expectation: Option<AnyAngleV2ReachabilityExpectation>,
) -> AnyAngleV2ScenarioMetadata {
    let topology_kind = scenario
        .generator_kind
        .clone()
        .unwrap_or_else(|| "literal".to_string());

    AnyAngleV2ScenarioMetadata {
        scenario_metadata_version: ANY_ANGLE_V2_SCENARIO_METADATA_VERSION,
        corpus_id: corpus_id.to_string(),
        scenario_id: scenario.scenario_id.clone(),
        family: scenario.family.clone(),
        slice: scenario.slice.clone(),
        grid_width: scenario.width,
        grid_height: scenario.height,
        blocked_cell_count: scenario.blocked_cell_count,
        topology_kind,
        generator_seed: scenario.generator_seed,
        generator_version: scenario.generator_version,
        start: point_report(scenario.request.start),
        goal: point_report(scenario.request.goal),
        query_mode,
        reachability_expectation: reachability_expectation
            .or_else(|| reachability_expectation_for_slice(&scenario.slice)),
        topology_counters: topology_counters_for_grid(&scenario.grid),
    }
}

/// Fixed Anya diagnostics block stating oracle-supervised public search semantics.
#[must_use]
pub fn anya_solver_diagnostics() -> AnyAngleV2SolverDiagnostics {
    AnyAngleV2SolverDiagnostics::Anya(AnyAngleV2AnyaSolverDiagnostics {
        implementation: "exact-oracle-delegation".to_string(),
        interval_candidate: "inspect-only-deferred".to_string(),
    })
}

/// Human-readable meaning of `visited_nodes` for a named algorithm key.
#[must_use]
pub fn visited_nodes_label_for_algorithm(algorithm: &str) -> &'static str {
    match algorithm {
        "theta-star" | "lazy-theta-star" => "non-stale vertex expansions",
        "anya" => "oracle settled nodes (public search is supervisor-certified)",
        "visibility-graph-oracle" => "visibility-graph settled nodes",
        "prepared-any-angle-grid" => "visibility-graph settled nodes (prepared warm query)",
        _ => "solver-specific expansions",
    }
}

/// Role label for ranking and report presentation (`oracle`, supervised, or standalone).
#[must_use]
pub fn solver_role_for_algorithm(algorithm: &str) -> &'static str {
    match algorithm {
        "anya" => "oracle-supervised",
        "visibility-graph-oracle" => "oracle",
        _ => "standalone",
    }
}

/// Optional capture disclaimer for algorithms with non-obvious ranking semantics.
#[must_use]
pub fn algorithm_disclaimer_for_algorithm(algorithm: &str) -> Option<&'static str> {
    match algorithm {
        "anya" => Some(
            "Public Anya delegates to the exact visibility-graph oracle; the interval candidate is inspect-only and deferred.",
        ),
        "visibility-graph-oracle" => Some(
            "Correctness authority only; timings are intentionally excluded from performance ranking.",
        ),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use condor_grid::{AnyAngleSearchRequest, Grid};
    use condor_harness::any_angle::AnyAngleBenchmarkScenario;

    fn sample_scenario() -> AnyAngleBenchmarkScenario {
        let grid = Grid::new(4, 4).expect("grid");
        AnyAngleBenchmarkScenario {
            benchmark_path: "v2-density/aa-fragmented/aa-v2-density-1".to_string(),
            scenario_id: "aa-v2-density-1".to_string(),
            family: "aa-fragmented".to_string(),
            slice: "v2-density".to_string(),
            benchmark_reason: "test".to_string(),
            width: 4,
            height: 4,
            grid,
            request: AnyAngleSearchRequest::new(Point2::new(0.0, 0.0), Point2::new(3.0, 3.0)),
            generator_kind: Some("salt_and_pepper".to_string()),
            generator_seed: Some(101),
            generator_version: Some(1),
            blocked_cell_count: 2,
        }
    }

    #[test]
    fn scenario_metadata_builder_is_deterministic() {
        let scenario = sample_scenario();
        let left = build_scenario_metadata(
            &scenario,
            ANY_ANGLE_V2_BASELINE_PACK_ID,
            AnyAngleV2QueryMode::OneShot,
            None,
        );
        let right = build_scenario_metadata(
            &scenario,
            ANY_ANGLE_V2_BASELINE_PACK_ID,
            AnyAngleV2QueryMode::OneShot,
            None,
        );
        assert_eq!(left, right);
        assert_eq!(left.generator_seed, Some(101));
        assert_eq!(left.topology_kind, "salt_and_pepper");
        assert_eq!(
            left.topology_counters,
            topology_counters_for_grid(&scenario.grid)
        );
    }

    #[test]
    fn visited_nodes_labels_are_solver_specific() {
        assert_ne!(
            visited_nodes_label_for_algorithm("theta-star"),
            visited_nodes_label_for_algorithm("anya")
        );
        assert_ne!(
            visited_nodes_label_for_algorithm("anya"),
            visited_nodes_label_for_algorithm("visibility-graph-oracle")
        );
    }

    #[test]
    fn no_path_slice_carries_oracle_reachability_expectation() {
        let expectation = reachability_expectation_for_slice("v2-no-path").expect("expectation");
        assert!(!expectation.oracle_expected_found);
        assert_eq!(expectation.source.as_deref(), Some("v2-no-path-slice"));
    }

    #[test]
    fn capture_environment_serializes_unknown_provenance_as_null() {
        let environment = CaptureEnvironment {
            baseline_git_revision: None,
            candidate_git_revision: None,
            rust_toolchain: None,
            target_triple: None,
            cpu_model: None,
            corpus_version: "test-corpus".to_string(),
        };
        let value = serde_json::to_value(environment).expect("serialize environment");
        for key in [
            "baseline_git_revision",
            "candidate_git_revision",
            "rust_toolchain",
            "target_triple",
            "cpu_model",
        ] {
            assert!(value.get(key).is_some(), "missing {key}");
            assert!(value.get(key).is_some_and(serde_json::Value::is_null));
        }
    }
}
