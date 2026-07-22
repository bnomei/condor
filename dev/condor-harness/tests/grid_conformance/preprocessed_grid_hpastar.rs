use condor_grid::{AStar, HPAStarBuilder, Pathfinder, PreparedGridSearch, PreprocessedGridBuilder};
use condor_harness::benchmark_scenario_pack::load_story_grid_lab_pack;

#[test]
fn hpa_star_matches_astar_path_costs_on_story_grid_lab_maps() {
    // Regression: sparse long-opening entrances produced multi-hop suboptimality
    // on warehouse/rooms. Cluster size 8 matches the multi-query capture default.
    let pack = load_story_grid_lab_pack().expect("story grid lab pack loads");
    let builder = HPAStarBuilder::new(8).expect("cluster size is positive");

    let families = [
        "story-open-field",
        "story-rooms-doors",
        "story-warehouse",
        "story-comb-traps",
        "story-choke",
        "story-maze",
    ];
    for family in families {
        let scenarios: Vec<_> = pack
            .scenarios
            .iter()
            .filter(|s| s.family == family)
            .collect();
        assert!(
            !scenarios.is_empty(),
            "expected scenarios for family {family}"
        );
        let prepared =
            <HPAStarBuilder as PreprocessedGridBuilder>::preprocess(&builder, &scenarios[0].grid)
                .expect("hpa preprocess");
        for scenario in scenarios {
            let online = AStar
                .search(&scenario.grid, scenario.request)
                .expect("test request should be valid");
            let hpa = PreparedGridSearch::search(&prepared, scenario.request)
                .expect("fixture request should be valid");
            assert!(
                online.is_found() && hpa.is_found(),
                "{} should be found by both solvers",
                scenario.scenario_id
            );
            assert_eq!(
                online.path().map(|path| path.cost()),
                hpa.path().map(|path| path.cost()),
                "HPA* path cost must match A* on {} (cluster_size=8)",
                scenario.scenario_id
            );
        }
    }
}
