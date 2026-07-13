//! Weighted story lab pack gates (corpus S2).

#[path = "support/mod.rs"]
mod support;

use condor::benchmark_scenario_pack::{ScenarioPackKind, load_story_weighted_lab_pack};
use condor::{AStar, Dijkstra, Pathfinder};
use std::collections::BTreeMap;
use support::story_gate::{MIN_RELATIVE, assert_fraction_gate};

#[test]
fn story_weighted_lab_pack_loads_two_families() {
    let pack = load_story_weighted_lab_pack().expect("weighted story lab should load");
    assert_eq!(pack.pack_id, "story-weighted-lab-pack-v0-alpha");
    assert_eq!(pack.scenarios.len(), 32);
    let mut by_family = BTreeMap::new();
    for s in &pack.scenarios {
        *by_family.entry(s.family.as_str()).or_insert(0usize) += 1;
        assert_eq!(s.cost_model, "weighted");
        assert!(s.map_id.is_some());
    }
    assert_eq!(by_family.get("story-weighted-bands"), Some(&16));
    assert_eq!(by_family.get("story-weighted-traps"), Some(&16));
    assert_eq!(
        ScenarioPackKind::StoryWeightedLab
            .load()
            .unwrap()
            .scenarios
            .len(),
        32
    );
}

#[test]
fn story_weighted_dijkstra_and_astar_agree_on_cost() {
    let pack = load_story_weighted_lab_pack().expect("load");
    for s in &pack.scenarios {
        let d = Dijkstra
            .search(&s.grid, s.request)
            .expect("test request should be valid");
        let a = AStar
            .search(&s.grid, s.request)
            .expect("test request should be valid");
        assert!(d.is_found() && a.is_found(), "{}", s.scenario_id);
        assert_eq!(
            d.path().map(|path| path.cost()),
            a.path().map(|path| path.cost()),
            "cost mismatch on {}",
            s.scenario_id
        );
    }
}

#[test]
fn story_weighted_bands_cost_exceeds_hops_by_relative_gate() {
    let pack = load_story_weighted_lab_pack().expect("load");
    let bands: Vec<_> = pack
        .scenarios
        .iter()
        .filter(|s| s.family == "story-weighted-bands")
        .collect();
    assert_eq!(bands.len(), 16);

    assert_fraction_gate(
        "story-weighted-bands",
        &bands,
        |s| {
            let d = Dijkstra
                .search(&s.grid, s.request)
                .expect("test request should be valid");
            let hops = s.request.start.x.abs_diff(s.request.goal.x)
                + s.request.start.y.abs_diff(s.request.goal.y);
            let cost = d.path().map(|path| path.cost()).expect("cost");
            let hops = hops.max(1) as f64;
            let cost = cost as f64;
            (cost - hops) / cost.max(1.0) >= MIN_RELATIVE
        },
        "weighted cost exceeds hop-distance by ≥15% on ≥50% of band queries",
    );
}

#[test]
fn story_weighted_traps_majority_force_cost_above_hops() {
    // Expensive corridor vs cheap detour: majority of multi-query samples should
    // have optimal weighted cost > manhattan hop-distance (not hop-count BFS model).
    let pack = load_story_weighted_lab_pack().expect("load");
    let traps: Vec<_> = pack
        .scenarios
        .iter()
        .filter(|s| s.family == "story-weighted-traps")
        .collect();
    assert_eq!(traps.len(), 16);

    assert_fraction_gate(
        "story-weighted-traps",
        &traps,
        |s| {
            let d = Dijkstra
                .search(&s.grid, s.request)
                .expect("test request should be valid");
            let hops = s.request.start.x.abs_diff(s.request.goal.x)
                + s.request.start.y.abs_diff(s.request.goal.y);
            let cost = d.path().map(|path| path.cost()).expect("cost");
            cost > hops
        },
        "weighted cost > hop-distance on ≥50% of trap queries",
    );
}
