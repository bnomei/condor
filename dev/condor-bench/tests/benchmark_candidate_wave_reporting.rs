use std::path::{Path, PathBuf};

#[path = "../examples/compare_candidate_benchmark_reports.rs"]
#[allow(dead_code)]
mod compare_candidate_benchmark_reports;

use compare_candidate_benchmark_reports::benchmark_report_support::{
    load_report, validate_comparable_reports, validate_portfolio,
};

#[test]
fn comparable_validation_supports_same_algorithm_candidate_waves() {
    let baseline = load_report(&workspace_path(
        "target/condor/benchmark-reports/astar-weighted-benchmark-pack-v0-alpha.json",
    ))
    .expect("baseline report should load");
    let candidate = load_report(&workspace_path(
        "target/condor/benchmark-reports/astar-weighted-benchmark-pack-v0-c039.json",
    ))
    .expect("candidate report should load");

    validate_comparable_reports(&baseline, &candidate)
        .expect("same-algorithm candidate wave should still be comparable");

    let error = validate_portfolio(&[baseline, candidate])
        .expect_err("portfolio validation should still reject duplicate algorithms");
    assert!(
        error
            .to_string()
            .contains("duplicate benchmark report for 'astar'")
    );
}

#[test]
fn candidate_wave_render_includes_labels_and_algorithm_identity() {
    let baseline = load_report(&workspace_path(
        "target/condor/benchmark-reports/astar-weighted-benchmark-pack-v0-alpha.json",
    ))
    .expect("baseline report should load");
    let candidate = load_report(&workspace_path(
        "target/condor/benchmark-reports/astar-weighted-benchmark-pack-v0-c039.json",
    ))
    .expect("candidate report should load");

    let markdown = compare_candidate_benchmark_reports::render_candidate_wave(
        &baseline,
        &candidate,
        "alpha",
        "c039-cost-first",
    )
    .expect("candidate wave markdown should render");

    assert!(markdown.contains("# Benchmark Candidate Wave"));
    assert!(markdown.contains("Algorithm: `astar`"));
    assert!(markdown.contains("Baseline label: `alpha`"));
    assert!(markdown.contains("Candidate label: `c039-cost-first`"));
    assert!(markdown.contains("`c039-cost-first` faster on `2` scenarios"));
    assert!(markdown.contains("`alpha` faster on `4` scenarios"));
}

#[test]
fn candidate_wave_rejects_mismatched_algorithm_identity() {
    let baseline = load_report(&workspace_path(
        "target/condor/benchmark-reports/astar-weighted-benchmark-pack-v0-alpha.json",
    ))
    .expect("baseline report should load");
    let candidate = load_report(&workspace_path(
        "target/condor/benchmark-reports/dijkstra-weighted-benchmark-pack-v0-alpha.json",
    ))
    .expect("different algorithm report should load");

    let error = compare_candidate_benchmark_reports::render_candidate_wave(
        &baseline,
        &candidate,
        "alpha",
        "wrong-candidate",
    )
    .expect_err("mismatched algorithms should fail");
    let rendered = error.to_string();
    assert!(rendered.contains("matching algorithm ids"));
    assert!(rendered.contains("compare_benchmark_reports"));
}

fn workspace_path(relative: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(relative)
}
