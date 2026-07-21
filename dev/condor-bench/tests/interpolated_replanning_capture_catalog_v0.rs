use std::{
    fs,
    path::PathBuf,
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

use condor_bench::replanning_capture_catalog::{
    InterpolatedReplanningCaptureCatalog, InterpolatedReplanningCaptureFamily,
    InterpolatedReplanningCaptureStage,
};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct InterpolatedReplanningCaptureCatalogRow {
    family: String,
    stage: String,
    capture_target: String,
    pack_id: String,
    artifact_path: String,
    rationale: String,
}

#[test]
fn interpolated_replanning_capture_catalog_covers_every_family_and_stage() {
    let catalog = InterpolatedReplanningCaptureCatalog::catalog();
    assert_eq!(
        catalog.len(),
        8,
        "catalog should expose eight landed surfaces"
    );

    for family in [
        InterpolatedReplanningCaptureFamily::FixedGoal,
        InterpolatedReplanningCaptureFamily::MovingGoal,
        InterpolatedReplanningCaptureFamily::PartialPath,
        InterpolatedReplanningCaptureFamily::Fallback,
    ] {
        let foundation = catalog.iter().filter(|row| {
            row.family() == family && row.stage() == InterpolatedReplanningCaptureStage::Foundation
        });
        let field_d_star = catalog.iter().filter(|row| {
            row.family() == family && row.stage() == InterpolatedReplanningCaptureStage::FieldDStar
        });

        assert_eq!(
            foundation.count(),
            1,
            "catalog should contain one foundation row for {}",
            family.slug()
        );
        assert_eq!(
            field_d_star.count(),
            1,
            "catalog should contain one field-d-star row for {}",
            family.slug()
        );
    }
}

#[test]
fn capture_interpolated_replanning_capture_catalog_writes_json() {
    let output_path = temp_output_path();
    let status = Command::new("cargo")
        .args([
            "run",
            "--quiet",
            "--example",
            "capture_interpolated_replanning_capture_catalog",
            "--",
        ])
        .arg(&output_path)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .status()
        .expect("catalog export example should run");

    assert!(status.success(), "catalog export example should succeed");

    let raw = fs::read_to_string(&output_path).expect("catalog export should be readable");
    let rows: Vec<InterpolatedReplanningCaptureCatalogRow> =
        serde_json::from_str(&raw).expect("catalog export should parse as JSON");

    assert_eq!(rows.len(), 8, "export should contain eight landed surfaces");
    assert!(rows.iter().all(|row| !row.rationale.is_empty()));

    let moving_goal = rows
        .iter()
        .find(|row| row.capture_target == "field-d-star-moving-goal")
        .expect("export should include moving-goal field-d-star row");
    assert_eq!(moving_goal.family, "moving-goal");
    assert_eq!(moving_goal.stage, "field-d-star");
    assert_eq!(
        moving_goal.pack_id,
        "interpolated-moving-goal-replan-trace-pack-v0-alpha"
    );
    assert!(moving_goal.artifact_path.ends_with(
        "field-d-star-moving-goal-interpolated-moving-goal-replan-trace-pack-v0-alpha.json"
    ));

    fs::remove_file(output_path).expect("temporary export should be removable");
}

fn temp_output_path() -> PathBuf {
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system time should be valid")
        .as_nanos();

    std::env::temp_dir().join(format!(
        "interpolated-replanning-capture-catalog-v0-{unique}.json"
    ))
}
