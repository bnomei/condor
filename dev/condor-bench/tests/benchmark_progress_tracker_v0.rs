use std::{
    collections::HashSet,
    fs,
    path::PathBuf,
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

use condor_bench::{
    benchmark_progress_tracker::{
        BenchmarkProgressEvidenceKind, BenchmarkProgressStatus, BenchmarkProgressTracker,
    },
    benchmark_scorecard::{BenchmarkScorecard, CoverageStatus},
    community_benchmark_atlas::CommunityBenchmarkAtlas,
};
use serde::Deserialize;

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
struct BenchmarkProgressExportRow {
    row_id: String,
    domain: String,
    family: Option<String>,
    tracked_surface: String,
    status: String,
    evidence_kind: String,
    evidence: BenchmarkProgressEvidencePointers,
    standing_summary: Option<String>,
    gap_note: Option<String>,
    rationale: String,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
struct BenchmarkProgressEvidencePointers {
    artifact_path: Option<String>,
    doc_path: Option<String>,
    capture_target: Option<String>,
    atlas_family_id: Option<String>,
    atlas_source_name: Option<String>,
    atlas_provenance: Option<String>,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
struct BenchmarkProgressExport {
    schema_version: String,
    generated_by: String,
    rows: Vec<BenchmarkProgressExportRow>,
}

#[test]
fn benchmark_progress_tracker_covers_scorecard_surfaces() {
    let rows = BenchmarkProgressTracker::rows();
    assert_eq!(rows.len(), 25);

    for scorecard_row in BenchmarkScorecard::rows() {
        assert!(
            rows.iter()
                .any(|row| row.tracked_surface == scorecard_row.surface),
            "tracker should include scorecard surface {}",
            scorecard_row.surface
        );
    }

    assert!(rows.iter().any(|row| {
        row.status == BenchmarkProgressStatus::Covered
            && row.status.label() == CoverageStatus::Covered.label()
    }));
    assert!(rows.iter().any(|row| {
        row.status == BenchmarkProgressStatus::CaptureOnly
            && row.status.label() == CoverageStatus::CaptureOnly.label()
    }));
}

#[test]
fn benchmark_progress_tracker_keeps_repeated_query_capture_and_atlas_provenance_explicit() {
    let rows = BenchmarkProgressTracker::rows();

    let repeated_capture = rows
        .iter()
        .find(|row| row.row_id == "polygonal-repeated-fixed-source")
        .expect("repeated polygonal progress row should exist");
    assert_eq!(
        repeated_capture.status,
        BenchmarkProgressStatus::CaptureOnly
    );
    assert_eq!(
        repeated_capture.evidence_kind,
        BenchmarkProgressEvidenceKind::Capture
    );
    assert_eq!(
        repeated_capture.artifact_path,
        Some(
            "target/condor/benchmark-reports/continuous-shortest-path-map-polygon-scene-pack-v0-alpha.json"
        )
    );
    assert_eq!(
        repeated_capture.capture_target,
        Some("capture_continuous_shortest_path_map_report")
    );
    assert!(
        repeated_capture.gap_note.is_some_and(|note| {
            note.contains("stress")
                && note.contains("continuous-shortest-path-map-polygon-scene-stress-pack")
        }),
        "SPM tracker row should document stress capture artifact"
    );

    let atlas_family_ids = CommunityBenchmarkAtlas::families()
        .iter()
        .map(|family| family.family_id())
        .collect::<HashSet<_>>();

    for row_id in ["atlas-mai-rts-frontier", "atlas-ih-raster-choke"] {
        let row = rows
            .iter()
            .find(|row| row.row_id == row_id)
            .expect("atlas progress row should exist");
        let family_id = row
            .atlas_family_id
            .expect("atlas row should carry a family id");

        assert!(atlas_family_ids.contains(family_id));
        assert_eq!(
            row.evidence_kind,
            BenchmarkProgressEvidenceKind::AtlasProvenance
        );
        assert!(
            row.atlas_provenance
                .expect("atlas row should carry provenance")
                .contains("Condor-owned")
                || row
                    .atlas_provenance
                    .expect("atlas row should carry provenance")
                    .contains("not an official Moving AI map")
        );
    }

    let community_summary = rows
        .iter()
        .find(|row| row.row_id == "grid-community-derived-astar")
        .expect("community benchmark row should exist");
    assert!(
        community_summary
            .atlas_provenance
            .expect("community row should carry provenance")
            .contains("no official upstream parity is claimed")
    );
}

#[test]
fn benchmark_progress_tracker_has_unique_stable_ids_and_sorted_export() {
    let rows = BenchmarkProgressTracker::rows();
    let unique_row_ids = rows.iter().map(|row| row.row_id).collect::<HashSet<_>>();
    assert_eq!(unique_row_ids.len(), rows.len());

    let export = BenchmarkProgressTracker::export();
    let exported_row_ids = export.rows.iter().map(|row| row.row_id).collect::<Vec<_>>();
    let mut sorted_row_ids = exported_row_ids.clone();
    sorted_row_ids.sort_unstable();

    assert_eq!(export.schema_version, "benchmark-progress-tracker-v0");
    assert_eq!(exported_row_ids, sorted_row_ids);
}

#[test]
fn capture_benchmark_progress_tracker_writes_canonical_json() {
    let output_path = temp_output_path();
    let status = Command::new("cargo")
        .args([
            "run",
            "--quiet",
            "--example",
            "capture_benchmark_progress_tracker",
            "--",
        ])
        .arg(&output_path)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .status()
        .expect("benchmark progress tracker export example should run");

    assert!(
        status.success(),
        "benchmark progress tracker export example should succeed"
    );

    let raw = fs::read_to_string(&output_path).expect("tracker export should be readable");
    let export: BenchmarkProgressExport =
        serde_json::from_str(&raw).expect("tracker export should parse as JSON");
    let rows = export.rows;

    assert_eq!(rows.len(), BenchmarkProgressTracker::rows().len());
    assert_eq!(export.schema_version, "benchmark-progress-tracker-v0");
    assert_eq!(rows[0].row_id, "atlas-ih-raster-choke");
    assert_eq!(rows[0].status, "covered");
    assert_eq!(rows[0].evidence_kind, "atlas-provenance");
    assert_eq!(
        rows[0].evidence.doc_path.as_deref(),
        Some("docs/community-benchmark-atlas-v0.md")
    );

    let capture_row = rows
        .iter()
        .find(|row| row.row_id == "navmesh-dynamic-availability-foundation")
        .expect("dynamic navmesh row should export");
    assert_eq!(capture_row.status, "capture-only");
    assert_eq!(capture_row.evidence_kind, "capture");
    assert_eq!(
        capture_row.evidence.capture_target.as_deref(),
        Some("capture_dynamic_navmesh_report")
    );

    let repeated_row = rows
        .iter()
        .find(|row| row.row_id == "polygonal-repeated-fixed-source")
        .expect("repeated row should export");
    assert_eq!(repeated_row.status, "capture-only");
    assert_eq!(repeated_row.evidence_kind, "capture");
    assert_eq!(
        repeated_row.evidence.artifact_path.as_deref(),
        Some(
            "target/condor/benchmark-reports/continuous-shortest-path-map-polygon-scene-pack-v0-alpha.json"
        )
    );
    assert_eq!(
        repeated_row.evidence.capture_target.as_deref(),
        Some("capture_continuous_shortest_path_map_report")
    );
    assert!(
        repeated_row.gap_note.as_deref().is_some_and(|note| {
            note.contains("stress")
                && note.contains("continuous-shortest-path-map-polygon-scene-stress-pack")
        }),
        "export should document stress SPM capture"
    );

    fs::remove_file(output_path).expect("temporary tracker export should be removable");
}

fn temp_output_path() -> PathBuf {
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system time should be valid")
        .as_nanos();

    std::env::temp_dir().join(format!("benchmark-progress-tracker-v0-{unique}.json"))
}
