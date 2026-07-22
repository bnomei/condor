use condor_bench::benchmark_scorecard::{BenchmarkScorecard, CoverageStatus};

#[test]
fn benchmark_scorecard_rows_are_stable() {
    let rows = BenchmarkScorecard::rows();
    assert_eq!(rows.len(), 22);
    assert!(
        rows.iter()
            .any(|row| row.surface.contains("Story grid lab pack"))
    );
    assert!(
        rows.iter()
            .any(|row| row.surface.contains("Story weighted lab pack"))
    );
    assert!(
        rows.iter()
            .any(|row| row.surface.contains("Static grid search"))
    );
    assert!(
        rows.iter()
            .any(|row| row.surface.contains("Community-derived grid stress pack"))
    );
    assert!(
        rows.iter()
            .any(|row| row.surface.contains("Solver portfolio catalog"))
    );
    assert!(
        rows.iter()
            .any(|row| row.coverage_status == CoverageStatus::Covered)
    );
    assert!(
        rows.iter()
            .any(|row| row.coverage_status == CoverageStatus::CaptureOnly)
    );
    let repeated_row = rows
        .iter()
        .find(|row| row.surface == "Repeated polygonal fixed-source queries")
        .expect("repeated polygonal row missing");
    assert_eq!(repeated_row.coverage_status, CoverageStatus::CaptureOnly);
    assert_eq!(
        repeated_row.artifact_path,
        Some(
            "target/condor/benchmark-reports/continuous-shortest-path-map-polygon-scene-pack-v0-alpha.json"
        )
    );
    assert_eq!(
        repeated_row.capture_target,
        Some("capture_continuous_shortest_path_map_report")
    );
    assert!(
        repeated_row.gap_note.is_some_and(|note| {
            note.contains("stress")
                && note.contains("continuous-shortest-path-map-polygon-scene-stress-pack")
        }),
        "SPM row should point at stress capture artifact"
    );
    assert!(repeated_row.rationale.contains("preprocess-once"));
    let navmesh_row = rows
        .iter()
        .find(|row| row.surface.contains("Exact navmesh routing"))
        .expect("navmesh row missing");
    assert_eq!(
        navmesh_row.artifact_path,
        Some("target/condor/benchmark-reports/ta-star-navmesh-benchmark-pack-v0-alpha.json")
    );
    let dynamic_navmesh_row = rows
        .iter()
        .find(|row| row.surface == "Dynamic navmesh availability foundation")
        .expect("dynamic navmesh row missing");
    assert_eq!(
        dynamic_navmesh_row.coverage_status,
        CoverageStatus::CaptureOnly
    );
    assert_eq!(
        dynamic_navmesh_row.capture_target,
        Some("capture_dynamic_navmesh_report")
    );
    assert!(
        dynamic_navmesh_row
            .rationale
            .contains("rebuild-backed prepared requery")
    );
    assert!(dynamic_navmesh_row.rationale.contains("does not claim"));
    let community_row = rows
        .iter()
        .find(|row| row.surface.contains("Community-derived"))
        .expect("community-derived row missing");
    assert_eq!(
        community_row.artifact_path,
        Some(
            "target/condor/benchmark-reports/astar-community-benchmark-derived-scenario-pack-v0-alpha.json"
        )
    );
    let prepared_baseline_row = rows
        .iter()
        .find(|row| row.surface == "Prepared static grid baseline (StaticPreparedGrid)")
        .expect("prepared baseline row missing");
    assert_eq!(
        prepared_baseline_row.coverage_status,
        CoverageStatus::CaptureOnly
    );
    assert!(
        prepared_baseline_row
            .rationale
            .contains("without claiming acceleration")
    );
    let hpa_consumer_row = rows
        .iter()
        .find(|row| row.surface == "Prepared grid HPA* consumer (HPAStarBuilder)")
        .expect("prepared HPA* consumer row missing");
    assert_eq!(
        hpa_consumer_row.artifact_path,
        Some("target/condor/benchmark-reports/static-prepared-grid-foundation-v0.json")
    );
    assert!(
        hpa_consumer_row
            .rationale
            .contains("first concrete prepared-grid consumer")
    );
    let mapf_row = rows
        .iter()
        .find(|row| row.surface == "MAPF foundation and starter baseline")
        .expect("MAPF row missing");
    assert_eq!(mapf_row.coverage_status, CoverageStatus::CaptureOnly);
    assert_eq!(mapf_row.capture_target, Some("capture_mapf_report"));
    assert!(
        mapf_row
            .rationale
            .contains("bounded fixed-order starter planner baseline")
    );
    assert!(mapf_row.rationale.contains("does not claim complete"));
}
