use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
};

use condor_bench::{
    benchmark_progress_tracker::BenchmarkProgressTracker, benchmark_scorecard::BenchmarkScorecard,
    consumer_surface_index::ConsumerSurfaceIndex, stability_matrix::StabilityMatrix,
    story_family_catalog::StoryFamilyCatalog,
};
use serde::Serialize;
use serde_json::Value;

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
fn checked_in_public_evidence_exports_match_runtime_registries() {
    assert_json_matches(
        "artifacts/catalogs/benchmark-scorecard-v0.json",
        serde_json::to_value(BenchmarkScorecard::rows()).expect("scorecard rows serialize"),
    );
    assert_json_matches(
        "artifacts/catalogs/stability-matrix-v0.json",
        serde_json::to_value(StabilityMatrix::rows()).expect("stability rows serialize"),
    );
    assert_json_matches(
        "artifacts/catalogs/consumer-surface-index-v0.json",
        serde_json::to_value(consumer_surface_index_export_rows())
            .expect("consumer surface rows serialize"),
    );
    assert_json_matches(
        "artifacts/catalogs/benchmark-progress-tracker-v0.json",
        serde_json::to_value(BenchmarkProgressTracker::export())
            .expect("benchmark progress export serializes"),
    );
    assert_json_matches(
        "artifacts/catalogs/story-family-catalog-v0.json",
        serde_json::to_value(StoryFamilyCatalog::export()).expect("story family export serializes"),
    );
}

#[test]
fn public_evidence_artifact_paths_exist() {
    let mut paths = BTreeSet::new();

    paths.extend(
        BenchmarkScorecard::rows()
            .iter()
            .filter_map(|row| row.artifact_path),
    );
    paths.extend(
        ConsumerSurfaceIndex::catalog()
            .iter()
            .filter_map(|entry| entry.artifact_path()),
    );
    paths.extend(
        BenchmarkProgressTracker::rows()
            .iter()
            .filter_map(|row| row.artifact_path),
    );
    paths.extend(
        StabilityMatrix::rows()
            .iter()
            .flat_map(|row| row.evidence.iter().copied())
            .filter(|evidence| evidence.starts_with("artifacts/")),
    );

    for path in paths {
        assert!(
            repo_path(path).is_file(),
            "public evidence artifact path should exist: {path}"
        );
    }
}

fn assert_json_matches(path: &str, expected: Value) {
    let raw = fs::read_to_string(repo_path(path)).expect("checked-in export should be readable");
    let actual: Value = serde_json::from_str(&raw).expect("checked-in export should be valid JSON");
    assert_eq!(
        actual, expected,
        "{path} should match runtime registry output"
    );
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

fn repo_path(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(path)
}
