//! S2 checks A* and Dijkstra cost agreement on weighted bands and traps.
//! The hop baseline is Manhattan distance, not the number of steps in the path.

use condor_grid::{AStar, Dijkstra, Pathfinder};
use condor_harness::{
    benchmark_scenario_pack::{ScenarioPackKind, load_story_weighted_lab_pack},
    story_gate::{MIN_RELATIVE, assert_fraction_gate},
};
use std::collections::BTreeMap;

#[test]
fn story_weighted_lab_pack_loads_two_families() {
    let pack = load_story_weighted_lab_pack().expect("weighted story lab should load");
    assert_eq!(pack.pack_id, "story-weighted-lab-pack-v0-alpha");
    assert_eq!(pack.scenarios.len(), 32);
    let mut by_family = BTreeMap::new();
    for scenario in &pack.scenarios {
        *by_family.entry(scenario.family.as_str()).or_insert(0usize) += 1;
        assert_eq!(scenario.cost_model, "weighted");
        assert!(scenario.map_id.is_some());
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
    for scenario in &pack.scenarios {
        let dijkstra = Dijkstra
            .search(&scenario.grid, scenario.request)
            .expect("valid request");
        let astar = AStar
            .search(&scenario.grid, scenario.request)
            .expect("valid request");
        assert!(
            dijkstra.is_found() && astar.is_found(),
            "{}",
            scenario.scenario_id
        );
        assert_eq!(
            dijkstra.path().map(|path| path.cost()),
            astar.path().map(|path| path.cost()),
            "cost mismatch on {}",
            scenario.scenario_id
        );
    }
}

#[test]
fn story_weighted_bands_cost_exceeds_hops_by_relative_gate() {
    let pack = load_story_weighted_lab_pack().expect("load");
    let bands: Vec<_> = pack
        .scenarios
        .iter()
        .filter(|scenario| scenario.family == "story-weighted-bands")
        .collect();
    assert_eq!(bands.len(), 16);

    assert_fraction_gate(
        "story-weighted-bands",
        &bands,
        |scenario| {
            let result = Dijkstra
                .search(&scenario.grid, scenario.request)
                .expect("valid request");
            let hops = scenario.request.start.x.abs_diff(scenario.request.goal.x)
                + scenario.request.start.y.abs_diff(scenario.request.goal.y);
            let cost = result.path().expect("cost").cost() as f64;
            (cost - hops.max(1) as f64) / cost.max(1.0) >= MIN_RELATIVE
        },
        "weighted cost exceeds hop-distance by at least 15% on a majority of band queries",
    );
}

#[test]
fn story_weighted_traps_majority_force_cost_above_hops() {
    let pack = load_story_weighted_lab_pack().expect("load");
    let traps: Vec<_> = pack
        .scenarios
        .iter()
        .filter(|scenario| scenario.family == "story-weighted-traps")
        .collect();
    assert_eq!(traps.len(), 16);

    assert_fraction_gate(
        "story-weighted-traps",
        &traps,
        |scenario| {
            let result = Dijkstra
                .search(&scenario.grid, scenario.request)
                .expect("valid request");
            let hops = scenario.request.start.x.abs_diff(scenario.request.goal.x)
                + scenario.request.start.y.abs_diff(scenario.request.goal.y);
            result.path().expect("cost").cost() > hops
        },
        "weighted cost exceeds hop-distance on a majority of trap queries",
    );
}
