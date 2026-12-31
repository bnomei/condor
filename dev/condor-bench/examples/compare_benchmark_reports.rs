//! Compare timed reports for two different algorithms on one benchmark pack.
//! Pass the left and right JSON paths followed by the Markdown output path.
//! The CLI rejects mismatched scenarios or path results before writing the file.

use std::{
    collections::BTreeMap,
    env,
    error::Error,
    fs,
    path::{Path, PathBuf},
};

use condor_bench::benchmark_report_support::{
    BenchmarkReport, load_report, same_path_cost, validate_portfolio,
};

fn main() -> Result<(), Box<dyn Error>> {
    let (left_path, right_path, output_path) = paths_from_args()?;
    let left = load_report(&left_path)?;
    let right = load_report(&right_path)?;

    validate_portfolio(&[left.clone(), right.clone()])?;
    let markdown = render_comparison(&left, &right)?;
    write_output(&output_path, &markdown)?;
    println!("{}", output_path.display());

    Ok(())
}

fn paths_from_args() -> Result<(PathBuf, PathBuf, PathBuf), Box<dyn Error>> {
    let args = env::args().skip(1).collect::<Vec<_>>();
    match args.as_slice() {
        [left, right, output] => Ok((
            PathBuf::from(left),
            PathBuf::from(right),
            PathBuf::from(output),
        )),
        _ => Err("usage: cargo run --example compare_benchmark_reports -- <left-report.json> <right-report.json> <output.md>".into()),
    }
}

/// Render left-to-right slope ratios for a validated pair of reports.
/// Equal estimates count as a win for neither algorithm.
///
/// # Panics
///
/// Panics if a compared scenario lacks timing data.
pub fn render_comparison(
    left: &BenchmarkReport,
    right: &BenchmarkReport,
) -> Result<String, Box<dyn Error>> {
    let right_by_id = right
        .scenarios
        .iter()
        .map(|scenario| (scenario.scenario_id.as_str(), scenario))
        .collect::<BTreeMap<_, _>>();

    let mut left_wins = 0usize;
    let mut right_wins = 0usize;
    let mut equal_results = 0usize;
    let mut rows = Vec::with_capacity(left.scenarios.len());

    for left_scenario in &left.scenarios {
        let Some(right_scenario) = right_by_id.get(left_scenario.scenario_id.as_str()) else {
            return Err(format!(
                "scenario '{}' missing from right report",
                left_scenario.scenario_id
            )
            .into());
        };

        let delta_ns =
            right_scenario.slope_point_estimate_ns() - left_scenario.slope_point_estimate_ns();
        let speedup =
            left_scenario.slope_point_estimate_ns() / right_scenario.slope_point_estimate_ns();
        let stat_consistency = left_scenario.result_found == right_scenario.result_found
            && same_path_cost(left_scenario.path_cost, right_scenario.path_cost);

        if left_scenario.slope_point_estimate_ns() < right_scenario.slope_point_estimate_ns() {
            left_wins += 1;
        } else if right_scenario.slope_point_estimate_ns() < left_scenario.slope_point_estimate_ns()
        {
            right_wins += 1;
        }

        if stat_consistency {
            equal_results += 1;
        }

        rows.push(format!(
            "| `{}` | `{}` | `{}` | `{:.2}` | `{:.2}` | `{:+.2}` | `{:.2}x` | `{}` / `{}` | `{}` |",
            left_scenario.scenario_id,
            left_scenario.family,
            left_scenario.slice,
            left_scenario.slope_point_estimate_ns() / 1_000.0,
            right_scenario.slope_point_estimate_ns() / 1_000.0,
            delta_ns / 1_000.0,
            speedup,
            left_scenario.visited_nodes,
            right_scenario.visited_nodes,
            if stat_consistency { "ok" } else { "mismatch" }
        ));
    }

    Ok(format!(
        "# Benchmark Comparison\n\n\
Pack: `{pack}`\n\
Left: `{left_algorithm}`\n\
Right: `{right_algorithm}`\n\
Command: `{command}`\n\
Manifest: `{manifest}`\n\
Captured_at: `{left_captured}` vs `{right_captured}`\n\n\
Summary:\n\
- `{left_algorithm}` faster on `{left_wins}` scenarios\n\
- `{right_algorithm}` faster on `{right_wins}` scenarios\n\
- path-result consistency confirmed on `{equal_results}/{scenario_count}` scenarios\n\n\
| Scenario | Family | Slice | {left_algorithm} slope (us) | {right_algorithm} slope (us) | Delta {right_algorithm}-{left_algorithm} (us) | {left_algorithm}/{right_algorithm} speedup | Visited nodes ({left_algorithm}/{right_algorithm}) | Path-cost consistency |\n\
| --- | --- | --- | ---: | ---: | ---: | ---: | --- | --- |\n\
{rows}\n",
        pack = left.pack_id,
        left_algorithm = left.algorithm,
        right_algorithm = right.algorithm,
        command = left.benchmark_command,
        manifest = left.manifest_path,
        left_captured = left.captured_at_epoch_seconds,
        right_captured = right.captured_at_epoch_seconds,
        left_wins = left_wins,
        right_wins = right_wins,
        equal_results = equal_results,
        scenario_count = left.scenarios.len(),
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
