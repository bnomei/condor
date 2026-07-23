#[path = "../../examples/compare_benchmark_candidates.rs"]
#[allow(dead_code)]
mod compare_benchmark_candidates;

use compare_benchmark_candidates::benchmark_report_support::{
    BenchmarkReport, ScenarioReport, TimingNs, validate_comparable_reports, validate_portfolio,
};

#[test]
fn comparable_validation_supports_same_algorithm_candidate_waves() {
    let baseline = report("astar", [10., 10., 10., 10., 10., 10.]);
    let candidate = report("astar", [9., 9., 9., 9., 11., 11.]);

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
    let baseline = report("astar", [10., 10., 10., 10., 10., 10.]);
    let candidate = report("astar", [9., 9., 9., 9., 11., 11.]);

    let markdown = compare_benchmark_candidates::render_candidate_wave(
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
    assert!(markdown.contains("`c039-cost-first` faster on `4` scenarios"));
    assert!(markdown.contains("`alpha` faster on `2` scenarios"));
}

#[test]
fn candidate_wave_rejects_mismatched_algorithm_identity() {
    let baseline = report("astar", [10., 10., 10., 10., 10., 10.]);
    let candidate = report("dijkstra", [9., 9., 9., 9., 11., 11.]);

    let error = compare_benchmark_candidates::render_candidate_wave(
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

fn report(algorithm: &str, estimates: [f64; 6]) -> BenchmarkReport {
    BenchmarkReport {
        format_version: 2,
        scenario_metadata_version: None,
        benchmark_command: "cargo bench --bench grid_core".to_owned(),
        algorithm: algorithm.to_owned(),
        pack_id: "weighted-benchmark".to_owned(),
        manifest_path: "fixtures/grid/weighted-conformance.toml".to_owned(),
        captured_at_epoch_seconds: 1,
        evidence_role: None,
        capture_environment: None,
        algorithm_disclaimer: None,
        scenarios: estimates
            .into_iter()
            .enumerate()
            .map(|(index, estimate)| ScenarioReport {
                benchmark_id: format!("{algorithm}/scenario-{index}"),
                scenario_id: format!("scenario-{index}"),
                family: "weighted".to_owned(),
                slice: "unit".to_owned(),
                width: Some(4),
                height: Some(4),
                movement_model: "four-way".to_owned(),
                cost_model: "weighted".to_owned(),
                benchmark_reason: "fixture-free comparison".to_owned(),
                scenario_metadata: None,
                result_found: true,
                path_cost: Some(6.0),
                visited_nodes: 10,
                visited_nodes_label: "visited nodes".to_owned(),
                path_point_count: Some(4),
                solver_role: "baseline".to_owned(),
                timing_measured: true,
                timing_ns: Some(TimingNs {
                    slope_point_estimate: estimate,
                }),
            })
            .collect(),
    }
}
