use condor::benchmark_scenario_pack::{load_story_grid_lab_pack, load_story_weighted_lab_pack};
use condor::story_family_catalog::{
    StoryCiPolicy, StoryFamilyCatalog, StoryFamilyStatus, StoryProvenance, StorySizeClass,
};
use std::collections::BTreeSet;
use std::path::Path;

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
fn story_active_grid_and_weighted_families_appear_in_loaded_packs() {
    let grid = load_story_grid_lab_pack().expect("story grid pack");
    let weighted = load_story_weighted_lab_pack().expect("story weighted pack");
    let grid_families: BTreeSet<&str> = grid.scenarios.iter().map(|s| s.family.as_str()).collect();
    let weighted_families: BTreeSet<&str> = weighted
        .scenarios
        .iter()
        .map(|s| s.family.as_str())
        .collect();

    for row in StoryFamilyCatalog::rows()
        .iter()
        .filter(|row| row.status == StoryFamilyStatus::Active)
    {
        assert!(
            Path::new(row.pack_path).exists(),
            "pack_path missing for {}: {}",
            row.story_id,
            row.pack_path
        );

        // Map catalog story_id suffix to fixture family names.
        let family = match row.story_id {
            "grid-story-open-field-lab" => Some("story-open-field"),
            "grid-story-open-field-stress" => Some("story-open-field-stress"),
            "grid-story-rooms-doors-lab" => Some("story-rooms-doors"),
            "grid-story-warehouse-lab" => Some("story-warehouse"),
            "grid-story-comb-traps-lab" => Some("story-comb-traps"),
            "grid-story-choke-lab" => Some("story-choke"),
            "grid-story-maze-lab" => Some("story-maze"),
            "grid-story-weighted-bands-lab" => Some("story-weighted-bands"),
            "grid-story-weighted-traps-lab" => Some("story-weighted-traps"),
            "grid-story-any-angle-open-lab" | "grid-story-any-angle-walls-lab" => None,
            id if id.starts_with("poly-") || id.contains("pillar") || id.contains("macro") => None,
            _ => None,
        };
        if let Some(family) = family {
            let found = if family.starts_with("story-weighted") {
                weighted_families.contains(family)
            } else {
                grid_families.contains(family)
            };
            assert!(
                found,
                "active catalog row {} expects fixture family {family}",
                row.story_id
            );
        }
    }
}
