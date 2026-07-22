//! Report-only any-angle baseline gate: oracle exactness + v2 capture evidence.
//!
//! ```sh
//! cargo run --example evaluate_anya_promotion_gate
//! ```

use std::collections::BTreeMap;
use std::path::Path;
use std::process::ExitCode;

use condor::any_angle::{
    BaselineCorpusId, BaselineSolverId, evaluate_promotion_corpora,
    load_any_angle_baseline_corpus_v2,
};

// The root example remains the temporary canonical home until T008 moves this
// support atomically with its remaining root consumers.
#[path = "../../../examples/support/benchmark_report_support.rs"]
#[allow(dead_code)]
mod benchmark_report_support;

const V2_PACK_ID: &str = "any-angle-baseline-corpus-v2-alpha";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let v2_pack = load_any_angle_baseline_corpus_v2()
        .map_err(|error| format!("failed to load v2 baseline corpus: {error}"))?;
    let exactness = evaluate_promotion_corpora();

    println!("Any-angle baseline gate (report-only)");
    println!("Oracle authority: AnyAngleVisibilityGraphOracle");
    println!(
        "Benchmark corpus: {V2_PACK_ID} ({} scenarios)",
        v2_pack.scenarios.len()
    );
    println!("Performance oracle timings: excluded from ranking (correctness-only)");
    println!();

    let mut exactness_failures = false;
    println!("Exactness (correctness-pack-v0 + v2 smoke slice + v2 direct-los for anya):");
    for (corpus, solver, summary) in &exactness.summaries {
        println!(
            "  {} / {}: queries={} exact={} mismatches={} suboptimal={} false_no_path={} illegal={}",
            corpus.name(),
            solver.name(),
            summary.queries_evaluated,
            summary.exact_matches,
            summary.exact_mismatches,
            summary.suboptimal_results,
            summary.false_no_paths,
            summary.illegal_paths
        );
        if summary.illegal_paths > 0 || summary.false_no_paths > 0 {
            exactness_failures = true;
        }
        if *solver == BaselineSolverId::AnyaCertified
            && (summary.exact_mismatches > 0 || summary.reachability_mismatches > 0)
        {
            exactness_failures = true;
        }
    }
    for record in &exactness.records {
        if record.corpus != BaselineCorpusId::BaselineCorpusV2 {
            continue;
        }
        if !matches!(
            record.solver,
            BaselineSolverId::ThetaStar | BaselineSolverId::LazyThetaStar
        ) {
            continue;
        }
        if record.scenario_label.starts_with("aa-v2-no-path-") {
            continue;
        }
        if !record.reachability_match {
            exactness_failures = true;
        }
    }
    println!();

    let capture_dir = Path::new("artifacts/benchmark-reports");
    let required_captures = [
        ("theta-star", BaselineSolverId::ThetaStar),
        ("lazy-theta-star", BaselineSolverId::LazyThetaStar),
        ("anya", BaselineSolverId::AnyaCertified),
    ];

    let mut missing_captures = Vec::new();
    let mut capture_summaries = BTreeMap::new();
    println!("Same-corpus timing evidence (v2 Criterion captures):");
    for (algorithm, solver) in required_captures {
        let path = capture_dir.join(format!("{algorithm}-{V2_PACK_ID}.json"));
        match benchmark_report_support::load_report(&path) {
            Ok(report) => {
                let total_slope_ms: f64 = report
                    .scenarios
                    .iter()
                    .filter(|scenario| scenario.timing_measured)
                    .map(benchmark_report_support::ScenarioReport::slope_point_estimate_ns)
                    .sum::<f64>()
                    / 1_000_000.0;
                let scenario_match = report.scenarios.len() == v2_pack.scenarios.len();
                let label = report
                    .scenarios
                    .first()
                    .map(|scenario| scenario.visited_nodes_label.as_str())
                    .unwrap_or("missing");
                let timing_measured = report
                    .scenarios
                    .iter()
                    .filter(|scenario| scenario.timing_measured)
                    .count();
                println!(
                    "  {algorithm}: format={} pack={} scenarios={} expected={} timing_measured={}/{} slope_sum_ms={total_slope_ms:.3} visited_nodes_label={label} source={}",
                    report.format_version,
                    report.pack_id,
                    report.scenarios.len(),
                    v2_pack.scenarios.len(),
                    timing_measured,
                    report.scenarios.len(),
                    path.display()
                );
                capture_summaries.insert(
                    algorithm,
                    (report.scenarios.len(), scenario_match, total_slope_ms),
                );
                if !scenario_match {
                    missing_captures.push(format!(
                        "{algorithm}: scenario count {} != v2 pack {}",
                        report.scenarios.len(),
                        v2_pack.scenarios.len()
                    ));
                }
                if solver == BaselineSolverId::AnyaCertified {
                    println!(
                        "    note: anya capture timings measure oracle-supervised public search, not a standalone interval solver"
                    );
                }
            }
            Err(error) => {
                missing_captures.push(format!("{algorithm}: {error}"));
                println!("  {algorithm}: MISSING ({error})");
            }
        }
    }
    println!();

    let mut blockers = Vec::new();
    if exactness_failures {
        blockers.push("oracle exactness mismatches or illegal/false-no-path results");
    }
    if !missing_captures.is_empty() {
        blockers.push("incomplete or missing v2 same-corpus timing captures");
        for item in &missing_captures {
            blockers.push(item.as_str());
        }
    }
    blockers.push("anya is oracle-supervised (not a standalone promotable interval solver)");

    let promotable = false;
    println!("Promotion verdict:");
    println!("  promotable: {promotable}");
    println!("  reasons:");
    for reason in &blockers {
        println!("    - {reason}");
    }
    println!();
    println!(
        "Required captures (real Criterion, not fabricated):\n  \
         just bench-any-angle-v2 -- --sample-size 30 --warm-up-time 1 --measurement-time 3\n  \
         cargo run --example capture_benchmark_report -- any-angle-v2 theta-star\n  \
         cargo run --example capture_benchmark_report -- any-angle-v2 lazy-theta-star\n  \
         cargo run --example capture_benchmark_report -- any-angle-v2 anya\n  \
         cargo run --example capture_benchmark_report -- any-angle-v2 visibility-graph-oracle\n  \
         cargo run --example capture_prepared_any_angle_v2_report"
    );

    if exactness_failures {
        return Err("exactness gate failed: oracle mismatches present".to_string());
    }

    Ok(())
}
