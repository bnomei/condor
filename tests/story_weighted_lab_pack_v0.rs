use condor::benchmark_scenario_pack::{ScenarioPackKind, load_story_weighted_lab_pack};
use condor::{AStar, Dijkstra, Pathfinder};
use std::collections::BTreeMap;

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
        let d = Dijkstra.search(&s.grid, s.request);
        let a = AStar.search(&s.grid, s.request);
        assert!(d.is_found() && a.is_found(), "{}", s.scenario_id);
        assert_eq!(
            d.stats.path_cost, a.stats.path_cost,
            "cost mismatch on {}",
            s.scenario_id
        );
    }
}

#[test]
fn story_weighted_bands_bfs_hops_often_disagree_with_weighted_cost() {
    let pack = load_story_weighted_lab_pack().expect("load");
    let bands: Vec<_> = pack
        .scenarios
        .iter()
        .filter(|s| s.family == "story-weighted-bands")
        .collect();
    let mut disagree = 0usize;
    for s in &bands {
        let d = Dijkstra.search(&s.grid, s.request);
        let hops = s.request.start.x.abs_diff(s.request.goal.x)
            + s.request.start.y.abs_diff(s.request.goal.y);
        let cost = d.stats.path_cost.expect("cost");
        if cost != hops {
            disagree += 1;
        }
    }
    assert!(
        disagree >= bands.len() / 2,
        "weighted bands should make cost != hop-distance often ({disagree}/{})",
        bands.len()
    );
}

#[test]
fn story_weighted_traps_sometimes_prefer_detour_over_expensive_short() {
    // On trap map, expensive corridor cost 12 on middle strip; cheap path goes around.
    // At least some queries should have optimal cost > hop-distance (uniform would be smaller).
    let pack = load_story_weighted_lab_pack().expect("load");
    let traps: Vec<_> = pack
        .scenarios
        .iter()
        .filter(|s| s.family == "story-weighted-traps")
        .collect();
    let mut high_cost = 0usize;
    for s in &traps {
        let d = Dijkstra.search(&s.grid, s.request);
        let hops = s.request.start.x.abs_diff(s.request.goal.x)
            + s.request.start.y.abs_diff(s.request.goal.y);
        let cost = d.stats.path_cost.expect("cost");
        if cost > hops {
            high_cost += 1;
        }
    }
    // Not every sampled query hits the expensive strip; require a clear minority+ signal.
    assert!(
        high_cost >= 4,
        "weighted traps should force cost > hop-distance on several queries ({high_cost}/{})",
        traps.len()
    );
}
