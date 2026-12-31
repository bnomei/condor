//! Compare two timed captures of the same algorithm on the same pack.
//! Pass the baseline and candidate JSON paths, their labels in the same order,
//! and the Markdown file to create or replace.

use std::{
    collections::BTreeMap,
    env,
    error::Error,
    fs,
    path::{Path, PathBuf},
};

use condor_bench::benchmark_report_support::{
    BenchmarkReport, load_report, same_path_cost, validate_comparable_reports,
};

/// Labels distinguish captures that share an algorithm ID.
pub struct CandidateWaveArgs {
    pub baseline_path: PathBuf,
    pub candidate_path: PathBuf,
    pub baseline_label: String,
    pub candidate_label: String,
    pub output_path: PathBuf,
}

fn main() -> Result<(), Box<dyn Error>> {
    let args = env::args().skip(1).collect::<Vec<_>>();
    let wave = candidate_wave_from_args(&args)?;
    let baseline = load_report(&wave.baseline_path)?;
    let candidate = load_report(&wave.candidate_path)?;
    let markdown = render_candidate_wave(
        &baseline,
        &candidate,
        &wave.baseline_label,
        &wave.candidate_label,
    )?;
    write_output(&wave.output_path, &markdown)?;
    println!("{}", wave.output_path.display());

    Ok(())
}

/// Parse the five positional arguments without opening either report.
pub fn candidate_wave_from_args(args: &[String]) -> Result<CandidateWaveArgs, Box<dyn Error>> {
    match args {
        [baseline, candidate, baseline_label, candidate_label, output] => Ok(CandidateWaveArgs {
            baseline_path: PathBuf::from(baseline),
            candidate_path: PathBuf::from(candidate),
            baseline_label: baseline_label.clone(),
            candidate_label: candidate_label.clone(),
            output_path: PathBuf::from(output),
        }),
        _ => Err("usage: cargo run --example compare_benchmark_candidates -- <baseline-report.json> <candidate-report.json> <baseline-label> <candidate-label> <output.md>".into()),
    }
}

/// Render candidate-to-baseline timing ratios after checking scenario order,
/// reachability and path costs. Equal slope estimates count for neither side.
///
/// # Panics
///
/// Panics if a compared scenario lacks timing data.
pub fn render_candidate_wave(
    baseline: &BenchmarkReport,
    candidate: &BenchmarkReport,
    baseline_label: &str,
    candidate_label: &str,
) -> Result<String, Box<dyn Error>> {
    if baseline.algorithm != candidate.algorithm {
        return Err(format!(
            "candidate-wave comparison requires matching algorithm ids ('{}' vs '{}'); use compare_benchmark_reports for different algorithms",
            baseline.algorithm, candidate.algorithm
        )
        .into());
    }

    validate_comparable_reports(baseline, candidate)?;

    let candidate_by_id = candidate
        .scenarios
        .iter()
        .map(|scenario| (scenario.scenario_id.as_str(), scenario))
        .collect::<BTreeMap<_, _>>();

    let mut baseline_wins = 0usize;
    let mut candidate_wins = 0usize;
    let mut equal_results = 0usize;
    let mut rows = Vec::with_capacity(baseline.scenarios.len());

    for baseline_scenario in &baseline.scenarios {
        let Some(candidate_scenario) = candidate_by_id.get(baseline_scenario.scenario_id.as_str())
        else {
            return Err(format!(
                "scenario '{}' missing from candidate report",
                baseline_scenario.scenario_id
            )
            .into());
        };

        let delta_ns = candidate_scenario.slope_point_estimate_ns()
            - baseline_scenario.slope_point_estimate_ns();
        let ratio = candidate_scenario.slope_point_estimate_ns()
            / baseline_scenario.slope_point_estimate_ns();
        let stat_consistency = baseline_scenario.result_found == candidate_scenario.result_found
            && same_path_cost(baseline_scenario.path_cost, candidate_scenario.path_cost);

        if candidate_scenario.slope_point_estimate_ns()
            < baseline_scenario.slope_point_estimate_ns()
        {
            candidate_wins += 1;
        } else if baseline_scenario.slope_point_estimate_ns()
            < candidate_scenario.slope_point_estimate_ns()
        {
            baseline_wins += 1;
        }

        if stat_consistency {
            equal_results += 1;
        }

        rows.push(format!(
            "| `{}` | `{}` | `{}` | `{:.2}` | `{:.2}` | `{:+.2}` | `{:.2}x` | `{}` / `{}` | `{}` |",
            baseline_scenario.scenario_id,
            baseline_scenario.family,
            baseline_scenario.slice,
            baseline_scenario.slope_point_estimate_ns() / 1_000.0,
            candidate_scenario.slope_point_estimate_ns() / 1_000.0,
            delta_ns / 1_000.0,
            ratio,
            baseline_scenario.visited_nodes,
            candidate_scenario.visited_nodes,
            if stat_consistency { "ok" } else { "mismatch" }
        ));
    }

    Ok(format!(
        "# Benchmark Candidate Wave\n\n\
Pack: `{pack}`\n\
Algorithm: `{algorithm}`\n\
Baseline label: `{baseline_label}`\n\
Candidate label: `{candidate_label}`\n\
Command: `{command}`\n\
Manifest: `{manifest}`\n\
Captured_at: `{baseline_captured}` vs `{candidate_captured}`\n\n\
Summary:\n\
- `{candidate_label}` faster on `{candidate_wins}` scenarios\n\
- `{baseline_label}` faster on `{baseline_wins}` scenarios\n\
- path-result consistency confirmed on `{equal_results}/{scenario_count}` scenarios\n\n\
| Scenario | Family | Slice | {baseline_label} slope (us) | {candidate_label} slope (us) | Delta {candidate_label}-{baseline_label} (us) | {candidate_label}/{baseline_label} ratio | Visited nodes ({baseline_label}/{candidate_label}) | Path-cost consistency |\n\
| --- | --- | --- | ---: | ---: | ---: | ---: | --- | --- |\n\
{rows}\n",
        pack = baseline.pack_id,
        algorithm = baseline.algorithm,
        baseline_label = baseline_label,
        candidate_label = candidate_label,
        command = baseline.benchmark_command,
        manifest = baseline.manifest_path,
        baseline_captured = baseline.captured_at_epoch_seconds,
        candidate_captured = candidate.captured_at_epoch_seconds,
        candidate_wins = candidate_wins,
        baseline_wins = baseline_wins,
        equal_results = equal_results,
        scenario_count = baseline.scenarios.len(),
        rows = rows.join("\n"),
    ))
}

fn write_output(path: &Path, markdown: &str) -> Result<(), Box<dyn Error>> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    fs::write(path, markdown)?;
    Ok(())
}
