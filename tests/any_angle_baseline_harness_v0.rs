#[path = "support/mod.rs"]
mod support;

use std::collections::HashSet;

use condor::any_angle::{
    BaselineCorpusId, BaselineSolverId, compare_solver_vs_oracle,
    evaluate_correctness_pack_baseline, evaluate_promotion_corpora,
    load_any_angle_baseline_corpus_v2, load_any_angle_correctness_pack,
    production_baseline_solvers,
};

#[test]
fn baseline_corpus_v2_loads_with_required_slices() {
    let pack = load_any_angle_baseline_corpus_v2().expect("v2 corpus should load");
    assert_eq!(pack.pack_id, "any-angle-baseline-corpus-v2-alpha");
    assert!(pack.scenarios.len() >= 20);
    assert!(
        pack.scenarios
            .iter()
            .any(|scenario| scenario.slice == "v2-scale")
    );
    assert!(
        pack.scenarios
            .iter()
            .any(|scenario| scenario.slice == "v2-density")
    );
    assert!(
        pack.scenarios
            .iter()
            .any(|scenario| scenario.slice == "v2-topology")
    );
    assert!(
        pack.scenarios
            .iter()
            .any(|scenario| scenario.slice == "v2-direct-los")
    );
    assert!(
        pack.scenarios
            .iter()
            .any(|scenario| scenario.slice == "v2-no-path")
    );
}

#[test]
fn promotion_corpora_anya_certified_matches_oracle_on_correctness_pack() {
    let report = evaluate_correctness_pack_baseline();
    let summary = report
        .summaries
        .iter()
        .find(|(corpus, solver, _)| {
            *corpus == BaselineCorpusId::CorrectnessPackV0
                && *solver == BaselineSolverId::AnyaCertified
        })
        .map(|(_, _, summary)| summary)
        .expect("anya-certified correctness-pack summary");
    assert_eq!(summary.exact_mismatches, 0);
    assert_eq!(summary.reachability_mismatches, 0);
}

#[test]
fn promotion_corpora_do_not_duplicate_solver_scenarios() {
    let report = evaluate_promotion_corpora();
    let unique: HashSet<_> = report
        .records
        .iter()
        .map(|record| (record.corpus, record.solver, record.scenario_label.as_str()))
        .collect();
    assert_eq!(
        unique.len(),
        report.records.len(),
        "promotion totals must not count one solver/corpus/scenario more than once"
    );
}

#[test]
fn promotion_corpora_anya_certified_matches_oracle_on_v2_direct_los_slice() {
    let pack = load_any_angle_baseline_corpus_v2().expect("v2 corpus");
    for scenario in pack
        .scenarios
        .iter()
        .filter(|scenario| scenario.scenario_id == "aa-v2-direct-los-short-32")
    {
        let record = compare_solver_vs_oracle(
            BaselineCorpusId::BaselineCorpusV2,
            &scenario.scenario_id,
            &scenario.grid,
            scenario.request,
            BaselineSolverId::AnyaCertified,
        );
        assert!(
            record.exact_match,
            "anya-certified mismatch on {}",
            scenario.scenario_id
        );
    }
}

#[test]
fn promotion_corpora_standalone_solvers_have_no_illegal_paths_on_correctness_pack() {
    let report = evaluate_correctness_pack_baseline();
    for (corpus, solver, summary) in &report.summaries {
        if *corpus != BaselineCorpusId::CorrectnessPackV0 {
            continue;
        }
        if !matches!(
            solver,
            BaselineSolverId::ThetaStar | BaselineSolverId::LazyThetaStar
        ) {
            continue;
        }
        assert_eq!(
            summary.illegal_paths,
            0,
            "{} illegal paths on {}",
            solver.name(),
            corpus.name()
        );
        assert_eq!(
            summary.false_no_paths,
            0,
            "{} false no-paths on {}",
            solver.name(),
            corpus.name()
        );
    }
}

#[test]
fn production_baseline_solver_set_is_stable() {
    assert_eq!(
        production_baseline_solvers(),
        [
            BaselineSolverId::ThetaStar,
            BaselineSolverId::LazyThetaStar,
            BaselineSolverId::AnyaCertified,
        ]
    );
}

#[test]
fn correctness_pack_remains_available_to_baseline_harness() {
    let pack = load_any_angle_correctness_pack().expect("correctness pack");
    assert_eq!(pack.scenarios.len(), 10);
}

#[test]
fn promotion_corpora_v2_no_path_scenarios_are_oracle_reachable_production_no_path_witnesses() {
    let pack = load_any_angle_baseline_corpus_v2().expect("v2 corpus");
    for scenario in pack
        .scenarios
        .iter()
        .filter(|scenario| scenario.slice == "v2-no-path")
    {
        let oracle = compare_solver_vs_oracle(
            BaselineCorpusId::BaselineCorpusV2,
            &scenario.scenario_id,
            &scenario.grid,
            scenario.request,
            BaselineSolverId::VisibilityGraphOracle,
        );
        assert!(
            oracle.oracle_found,
            "oracle should find a path on {}",
            scenario.scenario_id
        );
        for solver in [BaselineSolverId::ThetaStar, BaselineSolverId::LazyThetaStar] {
            let record = compare_solver_vs_oracle(
                BaselineCorpusId::BaselineCorpusV2,
                &scenario.scenario_id,
                &scenario.grid,
                scenario.request,
                solver,
            );
            assert!(
                !record.solver_found,
                "{} should report production no-path on {}",
                solver.name(),
                scenario.scenario_id
            );
        }
        let anya = compare_solver_vs_oracle(
            BaselineCorpusId::BaselineCorpusV2,
            &scenario.scenario_id,
            &scenario.grid,
            scenario.request,
            BaselineSolverId::AnyaCertified,
        );
        assert!(
            anya.exact_match,
            "anya-certified should match oracle on {}",
            scenario.scenario_id
        );
    }
}
