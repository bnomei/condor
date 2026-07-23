use condor_bench::{
    benchmark_progress_tracker::BenchmarkProgressTracker,
    benchmark_scorecard::BenchmarkScorecard,
    consumer_surface_index::ConsumerSurfaceIndex,
    output::{catalog_output_path, output_root, report_output_path},
    stability_matrix::StabilityMatrix,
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
    evidence_id: Option<&'static str>,
    rationale: &'static str,
}

#[test]
fn logical_evidence_ids_resolve_only_at_the_generated_output_boundary() {
    let evidence_ids = BenchmarkScorecard::rows()
        .iter()
        .filter_map(|row| row.evidence_id)
        .chain(
            ConsumerSurfaceIndex::catalog()
                .iter()
                .filter_map(|entry| entry.evidence_id()),
        )
        .chain(
            BenchmarkProgressTracker::rows()
                .iter()
                .filter_map(|row| row.evidence_id),
        )
        .collect::<Vec<_>>();

    for evidence_id in evidence_ids {
        assert!(
            !evidence_id.contains('/') && evidence_id.split_once(':').is_some(),
            "logical evidence identifier: {evidence_id}"
        );
        let resolved = if evidence_id.starts_with("benchmark-report:") {
            report_output_path(evidence_id)
        } else {
            catalog_output_path(evidence_id)
        };
        let (expected_directory, slug) = if evidence_id.starts_with("benchmark-report:") {
            (
                output_root().join("reports"),
                evidence_id.strip_prefix("benchmark-report:").unwrap(),
            )
        } else {
            (
                output_root().join("catalogs"),
                evidence_id
                    .split_once(':')
                    .map_or(evidence_id, |(_, slug)| slug),
            )
        };
        let expected = expected_directory.join(format!("{slug}.json"));
        assert_eq!(
            resolved, expected,
            "resolved evidence output for logical identifier: {evidence_id}"
        );
    }

    assert!(StabilityMatrix::rows().iter().all(|row| {
        row.evidence
            .iter()
            .all(|evidence| !evidence.starts_with("target/"))
    }));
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
            evidence_id: entry.evidence_id(),
            rationale: entry.rationale(),
        })
        .collect()
}
