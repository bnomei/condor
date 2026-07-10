use condor::benchmark_scenario_pack::ScenarioPackKind;
use condor::{HPAStarBuilder, HierarchicalGridBuilder, PreparedHierarchicalGrid};

#[test]
fn hpa_star_finds_path_on_atlas_map() {
    let pack = ScenarioPackKind::Atlas
        .load()
        .expect("atlas pack should load");
    let scenario = pack
        .scenarios
        .iter()
        .find(|s| s.scenario_id == "large-atlas-1")
        .expect("scenario should exist");

    let builder = HPAStarBuilder::new(10).expect("cluster size is positive");
    let map = builder
        .preprocess(&scenario.grid)
        .expect("should preprocess");

    let result = map
        .search(scenario.request)
        .expect("test request should be valid");
    assert!(result.is_found());

    let path = result.path().expect("path should exist");
    assert_eq!(path.start(), scenario.request.start);
    assert_eq!(path.goal(), scenario.request.goal);
    assert!(scenario.grid.path_is_walkable(path.steps()));
}

#[test]
fn hpa_star_matches_exact_cost_on_simple_path() {
    let pack = ScenarioPackKind::Atlas
        .load()
        .expect("atlas pack should load");
    let scenario = pack
        .scenarios
        .iter()
        .find(|s| s.scenario_id == "large-atlas-2")
        .expect("scenario should exist");

    let builder = HPAStarBuilder::new(10).expect("cluster size is positive");
    let map = builder
        .preprocess(&scenario.grid)
        .expect("should preprocess");

    let result = map
        .search(scenario.request)
        .expect("test request should be valid");
    assert!(result.is_found());

    let path = result.path().expect("path should exist");
    assert_eq!(path.cost(), 9);
}
