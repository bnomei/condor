use condor::any_angle::load_any_angle_benchmark_pack;
use condor::polygonal::load_polygon_scene_stress_pack;
use condor_bench::story_family_catalog::{
    StoryCiPolicy, StoryFamilyCatalog, StoryFamilyStatus, StoryProvenance, StorySizeClass,
};
use condor_harness::benchmark_scenario_pack::{
    load_story_grid_lab_pack, load_story_weighted_lab_pack,
};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

#[test]
fn story_family_catalog_has_unique_ids_and_seed_rows() {
    let rows = StoryFamilyCatalog::rows();
    assert_eq!(rows.len(), 26);

    let ids = rows.iter().map(|row| row.story_id).collect::<BTreeSet<_>>();
    assert_eq!(ids.len(), rows.len());

    assert!(rows.iter().all(|row| !row.story_id.is_empty()));
    assert!(rows.iter().all(|row| !row.thesis.is_empty()));
    assert!(rows.iter().all(|row| !row.pack_path.is_empty()));

    let seed_count = rows
        .iter()
        .filter(|row| row.status == StoryFamilyStatus::Seed)
        .count();
    assert_eq!(seed_count, 10, "remaining legacy seed rows");
    let active_count = rows
        .iter()
        .filter(|row| row.status == StoryFamilyStatus::Active)
        .count();
    assert_eq!(
        active_count, 16,
        "S1+S2+S3 active story families including stress"
    );
    assert!(rows.iter().any(|row| {
        row.story_id == "grid-story-open-field-stress"
            && row.ci_policy == StoryCiPolicy::StressNightly
            && row.size_class == StorySizeClass::Stress
    }));
    assert!(
        rows.iter()
            .any(|row| row.story_id == "grid-synthetic-choke-legacy")
    );

    assert!(rows.iter().any(|row| {
        row.provenance == StoryProvenance::CondorInspiredMai && row.ci_policy == StoryCiPolicy::Lab
    }));
    assert!(rows.iter().any(|row| {
        row.story_id.contains("pillar")
            && row.size_class == StorySizeClass::Lab
            && row.status == StoryFamilyStatus::Active
    }));

    // Continuous actives use *-lab ids (not *-seed).
    for id in [
        "poly-macro-boulder-lab",
        "poly-pillar-forest-lab",
        "poly-u-trap-lab",
    ] {
        assert!(
            rows.iter().any(|row| row.story_id == id),
            "expected continuous lab story_id {id}"
        );
    }
    assert!(
        rows.iter()
            .all(|row| !row.story_id.ends_with("-seed") || row.status == StoryFamilyStatus::Seed),
        "active rows should not use -seed suffix"
    );
}

#[test]
fn story_family_export_uses_stable_labels() {
    let export = StoryFamilyCatalog::export();
    assert_eq!(export.schema_version, "story-family-catalog-v0");
    assert_eq!(export.rows.len(), StoryFamilyCatalog::rows().len());
    assert!(export.rows.iter().all(|row| row.size_class == "toy"
        || row.size_class == "lab"
        || row.size_class == "stress"
        || row.size_class == "scale"));
    assert!(
        export
            .rows
            .iter()
            .all(|row| row.ci_policy == "lab" || row.ci_policy == "stress-nightly")
    );
}

#[test]
fn story_active_families_appear_in_loaded_packs() {
    let grid = load_story_grid_lab_pack().expect("story grid pack");
    let weighted = load_story_weighted_lab_pack().expect("story weighted pack");
    let any_angle = load_any_angle_benchmark_pack().expect("any-angle pack");
    let continuous = load_polygon_scene_stress_pack().expect("continuous stress pack");

    let grid_families: BTreeSet<&str> = grid.scenarios.iter().map(|s| s.family.as_str()).collect();
    let weighted_families: BTreeSet<&str> = weighted
        .scenarios
        .iter()
        .map(|s| s.family.as_str())
        .collect();
    let any_angle_families: BTreeSet<&str> = any_angle
        .scenarios
        .iter()
        .map(|s| s.family.as_str())
        .collect();
    let continuous_families: BTreeSet<&str> = continuous
        .scenes
        .iter()
        .map(|s| s.family.as_str())
        .collect();

    for row in StoryFamilyCatalog::rows()
        .iter()
        .filter(|row| row.status == StoryFamilyStatus::Active)
    {
        assert!(
            workspace_path(row.pack_path).exists(),
            "pack_path missing for {}: {}",
            row.story_id,
            row.pack_path
        );

        let expected = match row.story_id {
            "grid-story-open-field-lab" => Some(("grid", "story-open-field")),
            "grid-story-open-field-stress" => Some(("grid", "story-open-field-stress")),
            "grid-story-rooms-doors-lab" => Some(("grid", "story-rooms-doors")),
            "grid-story-warehouse-lab" => Some(("grid", "story-warehouse")),
            "grid-story-comb-traps-lab" => Some(("grid", "story-comb-traps")),
            "grid-story-choke-lab" => Some(("grid", "story-choke")),
            "grid-story-maze-lab" => Some(("grid", "story-maze")),
            "grid-story-weighted-bands-lab" => Some(("weighted", "story-weighted-bands")),
            "grid-story-weighted-traps-lab" => Some(("weighted", "story-weighted-traps")),
            "grid-story-any-angle-open-lab" => Some(("any-angle", "story-any-angle-open")),
            "grid-story-any-angle-walls-lab" => Some(("any-angle", "story-any-angle-walls")),
            "poly-macro-boulder-lab" => Some(("continuous", "macro-boulder-open")),
            "poly-pillar-forest-lab" => Some(("continuous", "pillar-forest")),
            "poly-u-trap-lab" => Some(("continuous", "u-trap-arena")),
            "poly-slalom-lab" => Some(("continuous", "poly-slalom")),
            "poly-repeated-query-lab" => Some(("continuous", "repeated-query-static")),
            other => panic!("unmapped active story_id {other}"),
        };

        if let Some((pack_kind, family)) = expected {
            let found = match pack_kind {
                "grid" => grid_families.contains(family),
                "weighted" => weighted_families.contains(family),
                "any-angle" => any_angle_families.contains(family),
                "continuous" => continuous_families.contains(family),
                _ => false,
            };
            assert!(
                found,
                "active catalog row {} expects {pack_kind} fixture family {family}",
                row.story_id
            );
        }

        fn workspace_path(path: &str) -> PathBuf {
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../..")
                .join(path)
        }
    }
}
