use std::{
    collections::BTreeMap,
    env,
    error::Error,
    fs,
    path::{Path, PathBuf},
};

use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct BenchmarkReport {
    format_version: u32,
    benchmark_command: String,
    algorithm: String,
    pack_id: String,
    manifest_path: String,
    captured_at_epoch_seconds: u64,
    scenarios: Vec<ScenarioReport>,
}

#[derive(Debug, Deserialize)]
struct ScenarioReport {
    scenario_id: String,
    family: String,
    slice: String,
    result_found: bool,
    path_cost: Option<usize>,
    visited_nodes: usize,
    timing_ns: TimingNs,
}

#[derive(Debug, Deserialize)]
struct TimingNs {
    slope_point_estimate: f64,
}

fn main() -> Result<(), Box<dyn Error>> {
    let (left_path, right_path, output_path) = paths_from_args()?;
    let left = load_report(&left_path)?;
    let right = load_report(&right_path)?;

    validate_comparable(&left, &right)?;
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

fn load_report(path: &Path) -> Result<BenchmarkReport, Box<dyn Error>> {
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

fn validate_comparable(
    left: &BenchmarkReport,
    right: &BenchmarkReport,
) -> Result<(), Box<dyn Error>> {
    if left.format_version != right.format_version {
        return Err(format!(
            "report format version mismatch: {} vs {}",
            left.format_version, right.format_version
        )
        .into());
    }

    if left.pack_id != right.pack_id {
        return Err(format!(
            "report pack mismatch: '{}' vs '{}'",
            left.pack_id, right.pack_id
        )
        .into());
    }

    let left_ids = left
        .scenarios
        .iter()
        .map(|scenario| scenario.scenario_id.as_str())
        .collect::<Vec<_>>();
    let right_ids = right
        .scenarios
        .iter()
        .map(|scenario| scenario.scenario_id.as_str())
        .collect::<Vec<_>>();

    if left_ids != right_ids {
        return Err("report scenario sets do not match".into());
    }

    Ok(())
}

fn render_comparison(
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

        let delta_ns = right_scenario.timing_ns.slope_point_estimate
            - left_scenario.timing_ns.slope_point_estimate;
        let speedup = left_scenario.timing_ns.slope_point_estimate
            / right_scenario.timing_ns.slope_point_estimate;
        let stat_consistency = left_scenario.result_found == right_scenario.result_found
            && left_scenario.path_cost == right_scenario.path_cost;

        if left_scenario.timing_ns.slope_point_estimate
            < right_scenario.timing_ns.slope_point_estimate
        {
            left_wins += 1;
        } else if right_scenario.timing_ns.slope_point_estimate
            < left_scenario.timing_ns.slope_point_estimate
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
            left_scenario.timing_ns.slope_point_estimate / 1_000.0,
            right_scenario.timing_ns.slope_point_estimate / 1_000.0,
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
