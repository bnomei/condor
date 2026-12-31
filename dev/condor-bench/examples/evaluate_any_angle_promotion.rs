//! Print any-angle oracle comparisons and summarize existing v2 timing reports.
//! Each standalone solver's missed routes must match the corpus witnesses.
//! Solver errors and failed exactness checks cause a nonzero exit.
//! Missing reports and scenario count mismatches are advisory.
//! Even a successful run reports `promotable: false`.
//!
//! ```sh
//! cargo run --example evaluate_any_angle_promotion
//! ```

use std::collections::{BTreeMap, HashSet};
use std::process::ExitCode;

use condor_bench::{benchmark_report_support, output::report_output_path};
use condor_harness::any_angle::{
    BaselineCorpusId, BaselineSolverId, evaluate_promotion_corpora,
    load_any_angle_baseline_corpus_v2, load_any_angle_correctness_pack,
};

const V2_PACK_ID: &str = "any-angle-promotion-corpus";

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
    let correctness_pack = load_any_angle_correctness_pack()
        .map_err(|error| format!("failed to load correctness pack: {error}"))?;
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
        if summary.illegal_paths > 0 {
            exactness_failures = true;
        }
        if *solver == BaselineSolverId::AnyaCertified
            && (summary.exact_mismatches > 0 || summary.reachability_mismatches > 0)
        {
            exactness_failures = true;
        }
    }

    let mut expected_misses = HashSet::new();
    for solver in [BaselineSolverId::ThetaStar, BaselineSolverId::LazyThetaStar] {
        for scenario in &correctness_pack.scenarios {
            if scenario.production_no_path {
                expected_misses.insert((
                    BaselineCorpusId::CorrectnessPackV0,
                    solver,
                    scenario.scenario_id.as_str(),
                ));
            }
        }
        for scenario in &v2_pack.scenarios {
            if scenario.slice == "v2-no-path" {
                expected_misses.insert((
                    BaselineCorpusId::BaselineCorpusV2,
                    solver,
                    scenario.scenario_id.as_str(),
                ));
            }
        }
    }
    for record in &exactness.records {
        let key = (record.corpus, record.solver, record.scenario_label.as_str());
        let expected_miss = record.false_no_path && expected_misses.remove(&key);
        if let Some(error) = record.solver_error {
            eprintln!("  {key:?}: solver error: {error}");
            exactness_failures = true;
        } else if !record.reachability_match && !expected_miss {
            eprintln!("  {key:?}: unexpected reachability mismatch");
            exactness_failures = true;
        }
    }
    for key in expected_misses {
        eprintln!("  {key:?}: missing declared no-path witness");
        exactness_failures = true;
    }
    println!();

    let required_captures = [
        ("theta-star", BaselineSolverId::ThetaStar),
        ("lazy-theta-star", BaselineSolverId::LazyThetaStar),
        ("anya", BaselineSolverId::AnyaCertified),
    ];

    let mut missing_captures = Vec::new();
    let mut capture_summaries = BTreeMap::new();
    println!("Same-corpus timing evidence (v2 Criterion captures):");
    for (algorithm, solver) in required_captures {
        let path = report_output_path(&format!("{algorithm}-{V2_PACK_ID}"));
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
        blockers.push("solver errors, illegal paths, or unexpected oracle comparisons");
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
         just bench-any-angle-promotion -- --sample-size 30 --warm-up-time 1 --measurement-time 3\n  \
         cargo run --example capture_benchmark_report -- any-angle-v2 theta-star\n  \
         cargo run --example capture_benchmark_report -- any-angle-v2 lazy-theta-star\n  \
         cargo run --example capture_benchmark_report -- any-angle-v2 anya\n  \
         cargo run --example capture_benchmark_report -- any-angle-v2 visibility-graph-oracle\n  \
         cargo run --example capture_prepared_any_angle_promotion_report"
    );

    if exactness_failures {
        return Err("exactness gate failed".to_string());
    }

    Ok(())
}
