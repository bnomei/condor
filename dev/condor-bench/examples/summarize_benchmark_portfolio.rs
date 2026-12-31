//! Rank algorithms by scenario timing and summarize wins by family.
//! Pass the Markdown output path first, then at least two timed JSON reports
//! for distinct algorithms with matching scenarios and path results.

use std::{
    collections::BTreeMap,
    env,
    error::Error,
    fs,
    path::{Path, PathBuf},
};

use condor_bench::benchmark_report_support::{BenchmarkReport, load_report, validate_portfolio};

fn main() -> Result<(), Box<dyn Error>> {
    let (output_path, report_paths) = paths_from_args()?;
    let reports = report_paths
        .iter()
        .map(|path| load_report(path))
        .collect::<Result<Vec<_>, _>>()?;

    validate_portfolio(&reports)?;
    let markdown = render_portfolio_summary(&reports);
    write_output(&output_path, &markdown)?;
    println!("{}", output_path.display());

    Ok(())
}

fn paths_from_args() -> Result<(PathBuf, Vec<PathBuf>), Box<dyn Error>> {
    let args = env::args().skip(1).collect::<Vec<_>>();
    let Some((output_path, report_paths)) = args.split_first() else {
        return Err(
            "usage: cargo run --example summarize_benchmark_portfolio -- <output.md> <report-a.json> <report-b.json> [report-c.json ...]".into(),
        );
    };

    if report_paths.len() < 2 {
        return Err("expected at least two benchmark reports".into());
    }

    Ok((
        PathBuf::from(output_path),
        report_paths.iter().map(PathBuf::from).collect(),
    ))
}

fn render_portfolio_summary(reports: &[BenchmarkReport]) -> String {
    let mut scenario_wins = reports
        .iter()
        .map(|report| (report.algorithm.clone(), 0usize))
        .collect::<BTreeMap<_, _>>();
    let mut family_wins = BTreeMap::<String, BTreeMap<String, usize>>::new();
    let mut family_scenario_counts = BTreeMap::<String, usize>::new();
    let mut scenario_rows = Vec::with_capacity(reports[0].scenarios.len());

    for scenario_index in 0..reports[0].scenarios.len() {
        let reference = &reports[0].scenarios[scenario_index];
        let mut ranking = reports
            .iter()
            .map(|report| {
                let scenario = &report.scenarios[scenario_index];
                (
                    report.algorithm.as_str(),
                    scenario.slope_point_estimate_ns(),
                    scenario.visited_nodes,
                )
            })
            .collect::<Vec<_>>();
        // Each scenario contributes one win; the lowest algorithm ID breaks a timing tie.
        ranking.sort_by(|left, right| left.1.total_cmp(&right.1).then_with(|| left.0.cmp(right.0)));

        let winner = ranking[0].0.to_string();
        *scenario_wins
            .get_mut(&winner)
            .expect("winner algorithm missing from win map") += 1;
        *family_scenario_counts
            .entry(reference.family.clone())
            .or_default() += 1;
        *family_wins
            .entry(reference.family.clone())
            .or_default()
            .entry(winner.clone())
            .or_default() += 1;

        let ranking_text = ranking
            .iter()
            .map(|(algorithm, slope_ns, visited_nodes)| {
                format!(
                    "`{algorithm}` {:.2} us ({} nodes)",
                    slope_ns / 1_000.0,
                    visited_nodes
                )
            })
            .collect::<Vec<_>>()
            .join(" < ");

        scenario_rows.push(format!(
            "| `{}` | `{}` | `{}` | `{}` | `{:.2}` | {} | `ok` |",
            reference.scenario_id,
            reference.family,
            reference.slice,
            winner,
            ranking[0].1 / 1_000.0,
            ranking_text
        ));
    }

    let mut overall_rows = scenario_wins
        .iter()
        .map(|(algorithm, wins)| (algorithm.as_str(), *wins))
        .collect::<Vec<_>>();
    overall_rows.sort_by(|left, right| right.1.cmp(&left.1).then_with(|| left.0.cmp(right.0)));

    let overall_table = overall_rows
        .iter()
        .map(|(algorithm, wins)| format!("| `{algorithm}` | `{wins}` |"))
        .collect::<Vec<_>>()
        .join("\n");

    let family_table = family_scenario_counts
        .iter()
        .map(|(family, scenario_count)| {
            let counts = family_wins.get(family).expect("family counts missing");
            let win_counts = render_win_counts(&scenario_wins, counts);
            let leaders = render_family_leaders(counts);
            format!(
                "| `{family}` | `{scenario_count}` | {} | `{leaders}` |",
                win_counts
            )
        })
        .collect::<Vec<_>>()
        .join("\n");

    let algorithms = reports
        .iter()
        .map(|report| format!("`{}`", report.algorithm))
        .collect::<Vec<_>>()
        .join(", ");
    let captures = reports
        .iter()
        .map(|report| {
            format!(
                "`{}`: `{}`",
                report.algorithm, report.captured_at_epoch_seconds
            )
        })
        .collect::<Vec<_>>()
        .join(", ");

    format!(
        "# Benchmark Portfolio Summary\n\n\
Pack: `{pack}`\n\
Algorithms: {algorithms}\n\
Command: `{command}`\n\
Manifest: `{manifest}`\n\
Captured_at: {captures}\n\
Scenario count: `{scenario_count}`\n\n\
## Overall Wins\n\n\
| Algorithm | Scenario wins |\n\
| --- | ---: |\n\
{overall_table}\n\n\
## Family Winners\n\n\
| Family | Scenarios | Win counts | Current leader |\n\
| --- | ---: | --- | --- |\n\
{family_table}\n\n\
## Scenario Winners\n\n\
| Scenario | Family | Slice | Winner | Winning slope (us) | Ranking | Path-cost consistency |\n\
| --- | --- | --- | --- | ---: | --- | --- |\n\
{scenario_rows}\n",
        pack = reports[0].pack_id,
        algorithms = algorithms,
        command = reports[0].benchmark_command,
        manifest = reports[0].manifest_path,
        captures = captures,
        scenario_count = reports[0].scenarios.len(),
        overall_table = overall_table,
        family_table = family_table,
        scenario_rows = scenario_rows.join("\n"),
    )
}

fn render_win_counts(
    overall_algorithms: &BTreeMap<String, usize>,
    counts: &BTreeMap<String, usize>,
) -> String {
    let mut ordered = overall_algorithms
        .keys()
        .map(|algorithm| {
            (
                algorithm.as_str(),
                *counts.get(algorithm).unwrap_or(&0usize),
            )
        })
        .collect::<Vec<_>>();
    ordered.sort_by(|left, right| right.1.cmp(&left.1).then_with(|| left.0.cmp(right.0)));

    ordered
        .iter()
        .map(|(algorithm, wins)| format!("`{algorithm}`: {wins}"))
        .collect::<Vec<_>>()
        .join(", ")
}

fn render_family_leaders(counts: &BTreeMap<String, usize>) -> String {
    let Some(max_wins) = counts.values().max().copied() else {
        return "n/a".to_string();
    };

    counts
        .iter()
        .filter(|(_, wins)| **wins == max_wins)
        .map(|(algorithm, _)| algorithm.as_str())
        .collect::<Vec<_>>()
        .join(", ")
}

fn write_output(path: &Path, markdown: &str) -> Result<(), Box<dyn Error>> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    fs::write(path, markdown)?;
    Ok(())
}
