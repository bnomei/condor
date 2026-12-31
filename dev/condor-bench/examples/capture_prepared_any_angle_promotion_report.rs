//! Write a JSON report of prepared-grid admission and query results for the
//! any-angle v2 promotion corpus. The first argument overrides the output path.
//!
//! ```sh
//! cargo run --example capture_prepared_any_angle_promotion_report
//! ```

use std::{
    env,
    error::Error,
    fs,
    path::{Path, PathBuf},
    time::SystemTime,
};

use condor::{PreparedAnyAngleBenchmarkAdmission, PreparedAnyAngleGridBuilder};
use condor_bench::{
    any_angle_report::{
        ANY_ANGLE_V2_REPORT_FORMAT_VERSION, ANY_ANGLE_V2_SCENARIO_METADATA_VERSION,
        AnyAngleV2PreparedAdmission, AnyAngleV2PreparedBuildDiagnostics,
        AnyAngleV2PreparedQueryDiagnostics, AnyAngleV2QueryMode, AnyAngleV2ScenarioMetadata,
        AnyAngleV2TimingPhase, CaptureEnvironment, build_scenario_metadata, is_v2_baseline_pack,
    },
    capture::{capture_environment, resolve_estimate_coverage},
};
use condor_harness::any_angle::{AnyAngleBenchmarkPack, load_any_angle_baseline_corpus_v2};
use serde::{Deserialize, Serialize};

const V2_MANIFEST_PATH: &str = "fixtures/any-angle/promotion-corpus.toml";
const BATCH_QUERY_COUNT: usize = 32;
const ALGORITHM: &str = "prepared-any-angle-grid";
const BENCHMARK_COMMAND: &str = "just bench-prepared-any-angle-promotion";

#[derive(Debug, Serialize)]
struct PreparedAnyAngleV2Report {
    format_version: u32,
    scenario_metadata_version: u32,
    benchmark_command: String,
    algorithm: String,
    pack_id: String,
    manifest_path: String,
    captured_at_epoch_seconds: u64,
    evidence_role: String,
    capture_environment: CaptureEnvironment,
    scenarios: Vec<PreparedScenarioReport>,
}

#[derive(Debug, Serialize)]
struct PreparedScenarioReport {
    scenario_id: String,
    benchmark_path: String,
    prepared_admission: AnyAngleV2PreparedAdmission,
    #[serde(skip_serializing_if = "Option::is_none")]
    prepared_admission_detail: Option<String>,
    scenario_metadata: AnyAngleV2ScenarioMetadata,
    #[serde(skip_serializing_if = "Option::is_none")]
    result_found: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    path_cost: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    visited_nodes: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    visited_nodes_label: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    solver_diagnostics: Option<PreparedScenarioDiagnostics>,
    timing_measured: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    measurements: Option<Vec<PreparedMeasurementReport>>,
}

#[derive(Debug, Serialize)]
struct PreparedScenarioDiagnostics {
    #[serde(skip_serializing_if = "Option::is_none")]
    build: Option<AnyAngleV2PreparedBuildDiagnostics>,
    #[serde(skip_serializing_if = "Option::is_none")]
    query: Option<AnyAngleV2PreparedQueryDiagnostics>,
}

#[derive(Debug, Serialize)]
struct PreparedMeasurementReport {
    benchmark_id: String,
    query_mode: AnyAngleV2QueryMode,
    timing_phase: AnyAngleV2TimingPhase,
    timing_measured: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    timing_ns: Option<TimingNs>,
}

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

fn main() -> Result<(), Box<dyn Error>> {
    let output_path = parse_output_path();
    let pack = load_any_angle_baseline_corpus_v2()?;
    capture_prepared_any_angle_promotion_report(pack, &criterion_root(), &output_path)?;
    println!("{}", output_path.display());
    Ok(())
}

fn parse_output_path() -> PathBuf {
    let mut args = env::args().skip(1);
    args.next()
        .map(PathBuf::from)
        .unwrap_or_else(default_output_path)
}

fn default_output_path() -> PathBuf {
    condor_bench::output::report_output_path("prepared-any-angle-grid-promotion-corpus")
}

fn criterion_root() -> PathBuf {
    env::var_os("CONDOR_CRITERION_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new("target").join("criterion"))
}

/// Record deferred and unsupported scenarios without running queries. For an
/// admitted scenario, keep the solver diagnostics but omit timings unless all
/// three Criterion estimates load: preprocessing, warm query and batch of 32.
pub fn capture_prepared_any_angle_promotion_report(
    pack: AnyAngleBenchmarkPack,
    criterion_root: &Path,
    output_path: &Path,
) -> Result<(), Box<dyn Error>> {
    if !is_v2_baseline_pack(&pack.pack_id) {
        return Err("prepared v2 capture requires the baseline corpus v2 pack".into());
    }

    let builder = PreparedAnyAngleGridBuilder::new();
    let mut scenarios = Vec::with_capacity(pack.scenarios.len());

    for scenario in &pack.scenarios {
        let scenario_metadata = build_scenario_metadata(
            scenario,
            &pack.pack_id,
            AnyAngleV2QueryMode::WarmRepeated,
            None,
        );

        match builder.default_benchmark_admission(&scenario.grid) {
            PreparedAnyAngleBenchmarkAdmission::Measure { node_count } => {
                let prepared = builder.preprocess(&scenario.grid)?;
                let (result, query_diagnostics) =
                    prepared.search_with_diagnostics(scenario.request);
                let result = result?;
                let build = prepared.build_diagnostics();
                let measurements =
                    load_prepared_measurements(criterion_root, &scenario.benchmark_path).ok();
                let timing_measured = measurements.is_some();

                scenarios.push(PreparedScenarioReport {
                    scenario_id: scenario.scenario_id.clone(),
                    benchmark_path: scenario.benchmark_path.clone(),
                    prepared_admission: AnyAngleV2PreparedAdmission::Measure,
                    prepared_admission_detail: Some(format!("{node_count} retained nodes")),
                    scenario_metadata,
                    result_found: Some(result.is_found()),
                    path_cost: result.cost(),
                    visited_nodes: Some(result.visited_nodes()),
                    visited_nodes_label: Some(
                        "visibility-graph settled nodes (prepared warm query)".to_string(),
                    ),
                    solver_diagnostics: Some(PreparedScenarioDiagnostics {
                        build: Some(AnyAngleV2PreparedBuildDiagnostics {
                            boundary_edges: build.boundary_edges,
                            prepared_nodes: build.prepared_nodes,
                            directed_edges: build.directed_edges,
                            visibility_checks: build.visibility_checks,
                            accepted_undirected_edges: build.accepted_undirected_edges,
                            retained_bytes: build.retained_bytes,
                        }),
                        query: Some(AnyAngleV2PreparedQueryDiagnostics {
                            endpoint_visibility_tests: query_diagnostics.endpoint_visibility_tests,
                            endpoint_accepted_edges: query_diagnostics.endpoint_accepted_edges,
                            direct_start_goal_tested: query_diagnostics.direct_start_goal_tested,
                            direct_start_goal_visible: query_diagnostics.direct_start_goal_visible,
                            settled_nodes: query_diagnostics.settled_nodes,
                            pushes: query_diagnostics.pushes,
                            stale_pops: query_diagnostics.stale_pops,
                            path_point_count: query_diagnostics.path_point_count,
                        }),
                    }),
                    timing_measured,
                    measurements,
                });
            }
            PreparedAnyAngleBenchmarkAdmission::DeferredHeavy { node_count } => {
                scenarios.push(PreparedScenarioReport {
                    scenario_id: scenario.scenario_id.clone(),
                    benchmark_path: scenario.benchmark_path.clone(),
                    prepared_admission: AnyAngleV2PreparedAdmission::DeferredHeavy,
                    prepared_admission_detail: Some(format!("{node_count} retained nodes")),
                    scenario_metadata,
                    result_found: None,
                    path_cost: None,
                    visited_nodes: None,
                    visited_nodes_label: None,
                    solver_diagnostics: None,
                    timing_measured: false,
                    measurements: None,
                });
            }
            PreparedAnyAngleBenchmarkAdmission::Unsupported { error } => {
                scenarios.push(PreparedScenarioReport {
                    scenario_id: scenario.scenario_id.clone(),
                    benchmark_path: scenario.benchmark_path.clone(),
                    prepared_admission: AnyAngleV2PreparedAdmission::Unsupported,
                    prepared_admission_detail: Some(error.to_string()),
                    scenario_metadata,
                    result_found: None,
                    path_cost: None,
                    visited_nodes: None,
                    visited_nodes_label: None,
                    solver_diagnostics: None,
                    timing_measured: false,
                    measurements: None,
                });
            }
        }
    }

    let pack_id = pack.pack_id.clone();
    let environment = capture_environment(&pack_id);
    let report = PreparedAnyAngleV2Report {
        format_version: ANY_ANGLE_V2_REPORT_FORMAT_VERSION,
        scenario_metadata_version: ANY_ANGLE_V2_SCENARIO_METADATA_VERSION,
        benchmark_command: BENCHMARK_COMMAND.to_string(),
        algorithm: ALGORITHM.to_string(),
        pack_id,
        manifest_path: V2_MANIFEST_PATH.to_string(),
        captured_at_epoch_seconds: SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_secs(),
        evidence_role: "performance-prepared".to_string(),
        capture_environment: environment,
        scenarios,
    };

    write_report(output_path, &report)
}

fn load_prepared_measurements(
    criterion_root: &Path,
    benchmark_path: &str,
) -> Result<Vec<PreparedMeasurementReport>, Box<dyn Error>> {
    let specs = [
        (
            format!("prepared-any-angle-grid-preprocess/{benchmark_path}"),
            AnyAngleV2QueryMode::Preprocess,
            AnyAngleV2TimingPhase::PreparedPreprocess,
        ),
        (
            format!("prepared-any-angle-grid-repeated-query/{benchmark_path}"),
            AnyAngleV2QueryMode::WarmRepeated,
            AnyAngleV2TimingPhase::WarmRepeatedQuery,
        ),
        (
            format!("prepared-any-angle-grid-batch-{BATCH_QUERY_COUNT}/{benchmark_path}"),
            AnyAngleV2QueryMode::WarmBatch32,
            AnyAngleV2TimingPhase::WarmBatch32,
        ),
    ];

    let benchmark_ids = specs
        .iter()
        .map(|(benchmark_id, _, _)| benchmark_id.clone())
        .collect::<Vec<_>>();
    let resolved = resolve_estimate_coverage(criterion_root, BENCHMARK_COMMAND, benchmark_ids)?;

    let mut measurements = Vec::with_capacity(resolved.len());
    for (resolved_benchmark, (expected_id, query_mode, timing_phase)) in
        resolved.iter().zip(specs.iter())
    {
        let estimates = load_estimates(&resolved_benchmark.estimates_path)?;
        let slope = estimates.slope.as_ref().unwrap_or(&estimates.median);
        measurements.push(PreparedMeasurementReport {
            benchmark_id: expected_id.clone(),
            query_mode: *query_mode,
            timing_phase: *timing_phase,
            timing_measured: true,
            timing_ns: Some(TimingNs {
                slope_point_estimate: slope.point_estimate,
                slope_confidence_lower: slope.confidence_interval.lower_bound,
                slope_confidence_upper: slope.confidence_interval.upper_bound,
                median_point_estimate: estimates.median.point_estimate,
            }),
        });
    }
    Ok(measurements)
}

fn load_estimates(path: &Path) -> Result<CriterionEstimates, Box<dyn Error>> {
    let raw = fs::read_to_string(path)?;
    Ok(serde_json::from_str(&raw)?)
}

fn write_report(path: &Path, report: &PreparedAnyAngleV2Report) -> Result<(), Box<dyn Error>> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let json = serde_json::to_string_pretty(report)?;
    fs::write(path, json)?;
    Ok(())
}
