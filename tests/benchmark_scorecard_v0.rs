use condor::{BenchmarkScorecard, CoverageStatus};

#[test]
fn benchmark_scorecard_rows_are_stable() {
    let rows = BenchmarkScorecard::rows();
    assert_eq!(rows.len(), 10);
    assert!(
        rows.iter()
            .any(|row| row.surface.contains("Static grid search"))
    );
    assert!(
        rows.iter()
            .any(|row| row.surface.contains("Solver portfolio catalog"))
    );
    let gap_row = rows
        .iter()
        .find(|row| row.coverage_status == CoverageStatus::Gap)
        .expect("missing gap row");
    assert!(gap_row.gap_note.is_some());
    let navmesh_row = rows
        .iter()
        .find(|row| row.surface.contains("Exact navmesh routing"))
        .expect("navmesh row missing");
    assert_eq!(
        navmesh_row.artifact_path,
        Some("artifacts/benchmark-reports/ta-star-navmesh-benchmark-pack-v0-alpha.json")
    );
}
