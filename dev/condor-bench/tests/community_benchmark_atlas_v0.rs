use std::{
    fs,
    path::PathBuf,
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

use condor_bench::community_benchmark_atlas::{
    CommunityBenchmarkAtlas, CommunityBenchmarkDerivationMode,
};
use serde::Deserialize;

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
struct CommunityBenchmarkAtlasFamilyRow {
    family_id: String,
    display_name: String,
    source_name: String,
    source_url: String,
    citation: String,
    derivation_mode: String,
    supported_problem_models: Vec<String>,
    manifest_path: String,
    local_fixture_status: String,
    inspiration_note: String,
    rationale: String,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
struct CommunityBenchmarkAtlasScenarioRow {
    family_id: String,
    scenario_id: String,
    benchmark_path: String,
    manifest_path: String,
    local_availability: bool,
    width: usize,
    height: usize,
    movement_model: String,
    cost_model: String,
    benchmark_reason: String,
    start: [usize; 2],
    goal: [usize; 2],
    source_name: String,
    source_url: String,
    citation: String,
    derivation_mode: String,
    inspiration_note: String,
}

#[derive(Debug, Deserialize)]
struct CommunityBenchmarkAtlasExport {
    packet_id: String,
    manifest_path: String,
    families: Vec<CommunityBenchmarkAtlasFamilyRow>,
    scenarios: Vec<CommunityBenchmarkAtlasScenarioRow>,
}

#[test]
fn community_benchmark_atlas_rust_surface_stays_stable() {
    let families = CommunityBenchmarkAtlas::families();
    assert_eq!(families.len(), 2);
    assert!(families.iter().any(|family| {
        family.family_id() == "mai-rts-frontier"
            && family.derivation_mode() == CommunityBenchmarkDerivationMode::Derived
    }));
    assert!(families.iter().any(|family| {
        family.family_id() == "ih-raster-choke"
            && family.derivation_mode() == CommunityBenchmarkDerivationMode::Inspired
    }));

    let rows = CommunityBenchmarkAtlas::scenario_index().expect("atlas rows should load");
    assert_eq!(rows.len(), 4);
    assert!(rows.iter().all(|row| row.local_availability()));
    assert!(
        rows.iter()
            .any(|row| row.family_id() == "mai-rts-frontier" && row.width() == 96)
    );
    assert!(
        rows.iter()
            .any(|row| row.family_id() == "ih-raster-choke" && row.height() == 72)
    );
}

#[test]
fn capture_community_benchmark_atlas_writes_canonical_json() {
    let output_path = temp_output_path();
    let status = Command::new("cargo")
        .args([
            "run",
            "--quiet",
            "--example",
            "capture_community_benchmark_atlas",
            "--",
        ])
        .arg(&output_path)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .status()
        .expect("community benchmark atlas export example should run");

    assert!(
        status.success(),
        "community benchmark atlas export example should succeed"
    );

    let raw = fs::read_to_string(&output_path).expect("atlas export should be readable");
    let export: CommunityBenchmarkAtlasExport =
        serde_json::from_str(&raw).expect("atlas export should parse as JSON");

    assert_eq!(export.packet_id, "community-benchmark-atlas-v0");
    assert_eq!(
        export.manifest_path,
        "fixtures/community_benchmark_derived_scenario_pack_v0.toml"
    );
    assert_eq!(export.families.len(), 2);
    assert_eq!(export.scenarios.len(), 4);

    let mai_family = export
        .families
        .iter()
        .find(|family| family.family_id == "mai-rts-frontier")
        .expect("export should include the Moving AI-derived family");
    assert_eq!(mai_family.derivation_mode, "derived");
    assert!(mai_family.display_name.contains("Moving AI"));
    assert_eq!(mai_family.supported_problem_models, vec!["grid"]);
    assert_eq!(mai_family.local_fixture_status, "staged-local-fixtures");
    assert!(mai_family.source_url.contains("movingai.com"));
    assert!(
        mai_family
            .inspiration_note
            .contains("not an official Moving AI map")
    );

    let ih_row = export
        .scenarios
        .iter()
        .find(|row| row.scenario_id == "ih-raster-choke-112x72")
        .expect("export should include the Iron Harvest-inspired scenario");
    assert_eq!(ih_row.derivation_mode, "inspired");
    assert!(ih_row.local_availability);
    assert_eq!(ih_row.start, [16, 18]);
    assert_eq!(ih_row.goal, [96, 52]);
    assert!(ih_row.source_url.contains("pathfinding.ai"));

    fs::remove_file(output_path).expect("temporary atlas export should be removable");
}

fn temp_output_path() -> PathBuf {
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system time should be valid")
        .as_nanos();

    std::env::temp_dir().join(format!("community-benchmark-atlas-v0-{unique}.json"))
}
