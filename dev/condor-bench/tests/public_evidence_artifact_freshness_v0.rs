use condor_bench::{
    benchmark_progress_tracker::BenchmarkProgressTracker, benchmark_scorecard::BenchmarkScorecard,
    consumer_surface_index::ConsumerSurfaceIndex, stability_matrix::StabilityMatrix,
    story_family_catalog::StoryFamilyCatalog,
};
use serde::Serialize;

#[derive(Debug, Serialize)]
struct ConsumerSurfaceIndexExportRow {
    packet_id: &'static str,
    domain: &'static str,
    kind: &'static str,
    doc_path: &'static str,
    rust_entrypoint: Option<&'static str>,
    example_command: Option<&'static str>,
    artifact_path: Option<&'static str>,
    rationale: &'static str,
}

#[test]
fn public_evidence_paths_are_generated_under_target_condor() {
    let paths = BenchmarkScorecard::rows()
        .iter()
        .filter_map(|row| row.artifact_path)
        .chain(ConsumerSurfaceIndex::catalog().iter().filter_map(|entry| entry.artifact_path()))
        .chain(BenchmarkProgressTracker::rows().iter().filter_map(|row| row.artifact_path))
        .chain(
            StabilityMatrix::rows()
                .iter()
                .flat_map(|row| row.evidence.iter().copied())
                .filter(|evidence| evidence.starts_with("target/condor/")),
        );

    for path in paths {
        assert!(
            path.starts_with("target/condor/"),
            "generated evidence path: {path}"
        );
    }
    assert!(serde_json::to_value(StoryFamilyCatalog::export()).is_ok());
    assert!(serde_json::to_value(consumer_surface_index_export_rows()).is_ok());
}

fn consumer_surface_index_export_rows() -> Vec<ConsumerSurfaceIndexExportRow> {
    ConsumerSurfaceIndex::catalog()
        .iter()
        .copied()
        .map(|entry| ConsumerSurfaceIndexExportRow {
            packet_id: entry.packet_id(),
            domain: entry.domain().slug(),
            kind: entry.kind().slug(),
            doc_path: entry.doc_path(),
            rust_entrypoint: entry.rust_entrypoint(),
            example_command: entry.example_command(),
            artifact_path: entry.artifact_path(),
            rationale: entry.rationale(),
        })
        .collect()
}
