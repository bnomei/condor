use condor_grid::{AStar, Grid, Pathfinder, Point, SearchRequest};
use condor_harness::{
    atlas::{AtlasMap, load_atlas_request},
    benchmark_scenario_pack::ScenarioPackKind,
};

#[path = "grid_conformance/community_derived_scenario_pack.rs"]
mod community_derived_scenario_pack;
#[path = "grid_conformance/preprocessed_grid_foundation.rs"]
mod preprocessed_grid_foundation;
#[path = "grid_conformance/preprocessed_grid_hpastar.rs"]
mod preprocessed_grid_hpastar;
#[path = "grid_conformance/subgoal_graph_foundation.rs"]
mod subgoal_graph_foundation;
#[path = "grid_conformance/support.rs"]
mod support;
#[path = "grid_conformance/uniform_scenario_pack.rs"]
mod uniform_scenario_pack;
#[path = "grid_conformance/weighted_correctness.rs"]
mod weighted_correctness;
#[path = "grid_conformance/weighted_scenario_pack.rs"]
mod weighted_scenario_pack;

#[test]
fn astar_returns_a_direct_grid_result() {
    let grid = Grid::new(3, 3).expect("small grid is valid");
    let result = AStar
        .search(
            &grid,
            SearchRequest::new(Point::new(0, 0), Point::new(2, 2)),
        )
        .expect("open endpoints are valid");

    assert!(result.is_found());
    assert_eq!(result.path().map(|path| path.cost()), Some(4));
}

#[test]
fn atlas_resolves_only_the_four_frozen_logical_assets() {
    let map = AtlasMap::load("fixtures/atlas/tiny.map").expect("known atlas map");
    assert_eq!((map.width, map.height), (4, 4));

    let (_, request, _) =
        load_atlas_request("fixtures/atlas/tiny.map", "fixtures/atlas/tiny.map.scen", 0)
            .expect("known atlas pair");
    assert_eq!(request.start, Point::new(0, 0));

    let error = AtlasMap::load("/tmp/untrusted.map").expect_err("arbitrary paths are rejected");
    assert!(error.to_string().contains("logical_key"));
}

#[test]
fn atlas_pack_preserves_serialized_provenance_keys() {
    let pack = ScenarioPackKind::Atlas.load().expect("atlas pack");
    let provenance = pack.scenarios[0]
        .provenance
        .as_ref()
        .expect("atlas provenance");
    assert_eq!(provenance.source_map, "fixtures/atlas/tiny.map");
    assert_eq!(provenance.source_scen, "fixtures/atlas/tiny.map.scen");
}
