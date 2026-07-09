use condor::story_family_catalog::{
    StoryCiPolicy, StoryFamilyCatalog, StoryFamilyStatus, StoryProvenance, StoryQueryPolicy,
    StorySizeClass,
};
use std::collections::BTreeSet;

#[test]
fn story_family_catalog_has_unique_ids_and_seed_rows() {
    let rows = StoryFamilyCatalog::rows();
    assert_eq!(rows.len(), 23);

    let ids = rows.iter().map(|row| row.story_id).collect::<BTreeSet<_>>();
    assert_eq!(ids.len(), rows.len());

    assert!(rows.iter().all(|row| !row.story_id.is_empty()));
    assert!(rows.iter().all(|row| !row.thesis.is_empty()));
    assert!(rows.iter().all(|row| !row.pack_path.is_empty()));

    let seed_count = rows
        .iter()
        .filter(|row| row.status == StoryFamilyStatus::Seed)
        .count();
    assert_eq!(seed_count, 13, "legacy seed rows remain");
    let active_count = rows
        .iter()
        .filter(|row| row.status == StoryFamilyStatus::Active)
        .count();
    assert_eq!(
        active_count, 10,
        "S1+S2 active story families (grid + weighted + any-angle)"
    );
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
            && row.query_policy == StoryQueryPolicy::Single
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
