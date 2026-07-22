use condor_harness::replanning::load_replan_story_pack;

#[test]
fn replan_story_pack_has_thesis_and_both_antithesis_families() {
    let pack = load_replan_story_pack().expect("load");
    assert_eq!(pack.pack_id, "replan-story-pack-v0-alpha");
    assert!(pack.traces.len() >= 12);

    let families: std::collections::BTreeSet<_> = pack
        .traces
        .iter()
        .map(|trace| trace.family.as_str())
        .collect();
    assert!(families.contains("replan-local-block"));
    assert!(families.contains("replan-local-onpath") || families.contains("replan-corridor-door"));
    assert!(families.contains("replan-large-rewrite"));
    assert!(families.contains("replan-tiny"));
}
