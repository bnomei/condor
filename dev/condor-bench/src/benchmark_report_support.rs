//! Read JSON benchmark reports and check whether their scenario results agree.
//!
//! The comparison tools use the values stored in each report. They do not
//! reload fixtures or Criterion estimates, rerun searches, or check that the
//! measurements came from the same host.

use std::{collections::BTreeSet, error::Error, fs, path::Path};

use crate::any_angle_report::AnyAngleV2ScenarioMetadata;
use serde::Deserialize;

/// Comparison view of one algorithm's results over a scenario pack.
#[allow(dead_code)]
#[derive(Debug, Clone, Deserialize)]
pub struct BenchmarkReport {
    pub format_version: u32,
    #[serde(default)]
    pub scenario_metadata_version: Option<u32>,
    pub benchmark_command: String,
    pub algorithm: String,
    pub pack_id: String,
    pub manifest_path: String,
    /// Time of report assembly, not the timestamp of the Criterion run.
    pub captured_at_epoch_seconds: u64,
    #[serde(default)]
    pub evidence_role: Option<String>,
    #[serde(default)]
    pub capture_environment: Option<CaptureEnvironment>,
    #[serde(default)]
    pub algorithm_disclaimer: Option<String>,
    pub scenarios: Vec<ScenarioReport>,
}

/// Optional capture-host environment metadata embedded in a report.
#[allow(dead_code)]
#[derive(Debug, Clone, Deserialize)]
pub struct CaptureEnvironment {
    #[serde(default)]
    pub baseline_git_revision: Option<String>,
    #[serde(default)]
    pub candidate_git_revision: Option<String>,
    #[serde(default)]
    pub rust_toolchain: Option<String>,
    #[serde(default)]
    pub target_triple: Option<String>,
    #[serde(default)]
    pub cpu_model: Option<String>,
    pub corpus_version: String,
}

/// Search outcome and optional timing for one scenario in a [`BenchmarkReport`].
#[allow(dead_code)]
#[derive(Debug, Clone, Deserialize)]
pub struct ScenarioReport {
    pub benchmark_id: String,
    pub scenario_id: String,
    pub family: String,
    pub slice: String,
    #[serde(default)]
    pub width: Option<usize>,
    #[serde(default)]
    pub height: Option<usize>,
    pub movement_model: String,
    pub cost_model: String,
    pub benchmark_reason: String,
    #[serde(default)]
    pub scenario_metadata: Option<AnyAngleV2ScenarioMetadata>,
    pub result_found: bool,
    pub path_cost: Option<f64>,
    /// Solver-specific work count, interpreted using `visited_nodes_label`.
    pub visited_nodes: usize,
    #[serde(default)]
    pub visited_nodes_label: String,
    #[serde(default)]
    pub path_point_count: Option<usize>,
    #[serde(default)]
    pub solver_role: String,
    /// Defaults to `true` when omitted. Check `timing_ns` separately for
    /// availability; this flag does not distinguish seeded estimates.
    #[serde(default = "default_timing_measured")]
    pub timing_measured: bool,
    #[serde(default)]
    pub timing_ns: Option<TimingNs>,
}

const fn default_timing_measured() -> bool {
    true
}

/// Per-iteration estimate in nanoseconds, not an individual timing sample.
/// The capture writer uses the median when Criterion supplies no slope.
#[derive(Debug, Clone, Deserialize)]
pub struct TimingNs {
    pub slope_point_estimate: f64,
}

impl ScenarioReport {
    /// Returns the estimate stored in the report's slope field, in nanoseconds.
    ///
    /// # Panics
    ///
    /// Panics if `timing_ns` is absent, as in an untimed oracle report.
    #[must_use]
    pub fn slope_point_estimate_ns(&self) -> f64 {
        self.timing_ns
            .as_ref()
            .expect("scenario timing_ns should be present for performance captures")
            .slope_point_estimate
    }
}

/// Reads one report from disk, returning the path with any read or JSON error.
pub fn load_report(path: &Path) -> Result<BenchmarkReport, Box<dyn Error>> {
    let raw = fs::read_to_string(path).map_err(|error| {
        format!(
            "failed to read benchmark report '{}': {error}",
            path.display()
        )
    })?;
    serde_json::from_str(&raw).map_err(|error| {
        format!(
            "failed to parse benchmark report '{}': {error}",
            path.display()
        )
        .into()
    })
}

/// Checks two reports against the same ordered workload, allowing the same algorithm twice.
///
/// Requires matching format versions, command and manifest labels, pack IDs,
/// and scenario rows after stripping each algorithm prefix from benchmark IDs.
/// Optional `scenario_metadata` is compared only when present on both rows.
/// Reachability must agree and costs must match under [`same_path_cost`];
/// timings, visit counts, and path geometry are not compared.
pub fn validate_comparable_reports(
    left: &BenchmarkReport,
    right: &BenchmarkReport,
) -> Result<(), Box<dyn Error>> {
    validate_report_metadata(left, right)?;
    validate_scenario_shape(left, right)?;
    validate_result_consistency(left, right)?;
    Ok(())
}

/// Requires at least two distinct algorithms and rejects duplicate algorithm IDs.
/// Each subsequent report is checked against the first with [`validate_comparable_reports`].
pub fn validate_portfolio(reports: &[BenchmarkReport]) -> Result<(), Box<dyn Error>> {
    if reports.len() < 2 {
        return Err("expected at least two benchmark reports".into());
    }

    let mut algorithms = BTreeSet::new();
    for report in reports {
        if !algorithms.insert(report.algorithm.as_str()) {
            return Err(format!("duplicate benchmark report for '{}'", report.algorithm).into());
        }
    }

    let reference = &reports[0];
    for report in &reports[1..] {
        validate_comparable_reports(reference, report)?;
    }

    Ok(())
}

fn validate_report_metadata(
    reference: &BenchmarkReport,
    candidate: &BenchmarkReport,
) -> Result<(), Box<dyn Error>> {
    if reference.format_version != candidate.format_version {
        return Err(format!(
            "report format version mismatch: {} vs {}",
            reference.format_version, candidate.format_version
        )
        .into());
    }

    if reference.benchmark_command != candidate.benchmark_command {
        return Err(format!(
            "report benchmark command mismatch: '{}' vs '{}'",
            reference.benchmark_command, candidate.benchmark_command
        )
        .into());
    }

    if reference.pack_id != candidate.pack_id {
        return Err(format!(
            "report pack mismatch: '{}' vs '{}'",
            reference.pack_id, candidate.pack_id
        )
        .into());
    }

    if reference.manifest_path != candidate.manifest_path {
        return Err(format!(
            "report manifest mismatch: '{}' vs '{}'",
            reference.manifest_path, candidate.manifest_path
        )
        .into());
    }

    Ok(())
}

fn validate_scenario_shape(
    reference: &BenchmarkReport,
    candidate: &BenchmarkReport,
) -> Result<(), Box<dyn Error>> {
    if reference.scenarios.len() != candidate.scenarios.len() {
        return Err(format!(
            "report scenario count mismatch: {} vs {}",
            reference.scenarios.len(),
            candidate.scenarios.len()
        )
        .into());
    }

    for (reference_scenario, candidate_scenario) in
        reference.scenarios.iter().zip(candidate.scenarios.iter())
    {
        if benchmark_suffix(&reference.algorithm, &reference_scenario.benchmark_id)
            != benchmark_suffix(&candidate.algorithm, &candidate_scenario.benchmark_id)
        {
            return Err(format!(
                "report benchmark mismatch: '{}' vs '{}'",
                reference_scenario.benchmark_id, candidate_scenario.benchmark_id
            )
            .into());
        }

        if reference_scenario.scenario_id != candidate_scenario.scenario_id {
            return Err(format!(
                "report scenario mismatch: '{}' vs '{}'",
                reference_scenario.scenario_id, candidate_scenario.scenario_id
            )
            .into());
        }

        if reference_scenario.family != candidate_scenario.family
            || reference_scenario.slice != candidate_scenario.slice
            || reference_scenario.width != candidate_scenario.width
            || reference_scenario.height != candidate_scenario.height
            || reference_scenario.movement_model != candidate_scenario.movement_model
            || reference_scenario.cost_model != candidate_scenario.cost_model
            || reference_scenario.benchmark_reason != candidate_scenario.benchmark_reason
        {
            return Err(format!(
                "scenario metadata mismatch for '{}'",
                reference_scenario.scenario_id
            )
            .into());
        }

        if let (Some(left), Some(right)) = (
            reference_scenario.scenario_metadata.as_ref(),
            candidate_scenario.scenario_metadata.as_ref(),
        ) && left != right
        {
            return Err(format!(
                "scenario_metadata mismatch for '{}'",
                reference_scenario.scenario_id
            )
            .into());
        }
    }

    Ok(())
}

fn validate_result_consistency(
    reference: &BenchmarkReport,
    candidate: &BenchmarkReport,
) -> Result<(), Box<dyn Error>> {
    for (reference_scenario, candidate_scenario) in
        reference.scenarios.iter().zip(candidate.scenarios.iter())
    {
        if reference_scenario.result_found != candidate_scenario.result_found
            || !same_path_cost(reference_scenario.path_cost, candidate_scenario.path_cost)
        {
            return Err(format!(
                "path-result mismatch for scenario '{}' between '{}' and '{}'",
                reference_scenario.scenario_id, reference.algorithm, candidate.algorithm
            )
            .into());
        }
    }

    Ok(())
}

/// Matches two absent costs or two costs within an absolute tolerance of `1e-9`.
pub fn same_path_cost(left: Option<f64>, right: Option<f64>) -> bool {
    match (left, right) {
        (None, None) => true,
        (Some(left), Some(right)) => (left - right).abs() <= 1e-9,
        _ => false,
    }
}

fn benchmark_suffix<'a>(algorithm: &str, benchmark_id: &'a str) -> &'a str {
    benchmark_id
        .strip_prefix(algorithm)
        .and_then(|suffix| suffix.strip_prefix('/'))
        .unwrap_or(benchmark_id)
}
