use condor_bench::{
    benchmark_progress_tracker::{
        BenchmarkProgressEvidenceKind, BenchmarkProgressStatus, BenchmarkProgressTracker,
    },
    consumer_surface_index::{ConsumerSurfaceIndex, ConsumerSurfaceKind},
    stability_matrix::{StabilityClass, StabilityMatrix},
};

#[test]
fn tracker_rows_cover_current_roadmap_wave_surfaces() {
    let rows = BenchmarkProgressTracker::rows();

    for (row_id, doc_path, capture_target) in [
        (
            "condor-lab-readiness-browser",
            "docs/condor-lab-tui-v0.md",
            "cargo run -p condor-lab --bin condor-lab -- --summary",
        ),
        (
            "grid-static-prepared-baseline",
            "docs/preprocessed-grid-foundation-v0.md",
            "capture_preprocessed_grid_report",
        ),
        (
            "grid-hpa-star-consumer",
            "docs/preprocessed-grid-foundation-v0.md",
            "capture_preprocessed_grid_report",
        ),
        (
            "mapf-foundation-starter-baseline",
            "docs/mapf-foundation-v0.md",
            "capture_mapf_report",
        ),
        (
            "navmesh-dynamic-availability-foundation",
            "docs/dynamic-navmesh-update-foundation-v0.md",
            "capture_dynamic_navmesh_report",
        ),
    ] {
        let row = rows
            .iter()
            .find(|row| row.row_id == row_id)
            .unwrap_or_else(|| panic!("{row_id} tracker row should exist"));

        assert_eq!(row.status, BenchmarkProgressStatus::CaptureOnly);
        assert_eq!(row.evidence_kind, BenchmarkProgressEvidenceKind::Capture);
        assert_eq!(row.doc_path, Some(doc_path));
        assert_eq!(row.capture_target, Some(capture_target));
    }
}

#[test]
fn public_readiness_surfaces_expose_tracker_export() {
    let tracker_surface = ConsumerSurfaceIndex::catalog()
        .iter()
        .find(|entry| entry.packet_id() == "benchmark-progress-tracker-v0")
        .expect("consumer surface index should expose benchmark tracker");

    assert_eq!(tracker_surface.kind(), ConsumerSurfaceKind::CatalogExport);
    assert_eq!(
        tracker_surface.rust_entrypoint(),
        Some("condor_bench::benchmark_progress_tracker::BenchmarkProgressTracker::rows")
    );
    assert_eq!(
        tracker_surface.example_command(),
        Some("cargo run -p condor-bench --example capture_benchmark_progress_tracker")
    );
    assert_eq!(
        tracker_surface.artifact_path(),
        Some("target/condor/catalogs/benchmark-progress-tracker-v0.json")
    );

    let tracker_stability = StabilityMatrix::rows()
        .iter()
        .find(|row| row.surface == "Benchmark progress tracker")
        .expect("stability matrix should expose benchmark tracker");

    assert_eq!(
        tracker_stability.stability_class,
        StabilityClass::Supporting
    );
    assert!(
        tracker_stability
            .evidence
            .contains(&"cargo run -p condor-bench --example capture_benchmark_progress_tracker")
    );
    assert!(
        tracker_stability
            .evidence
            .contains(&"target/condor/catalogs/benchmark-progress-tracker-v0.json")
    );
}
