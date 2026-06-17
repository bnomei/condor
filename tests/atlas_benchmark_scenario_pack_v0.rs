use condor::Point;
use condor::benchmark_scenario_pack::ScenarioPackKind;

#[test]
fn atlas_pack_loads_expected_metadata_and_grid() {
    let pack = ScenarioPackKind::Atlas
        .load()
        .expect("atlas pack should load");
    assert_eq!(pack.pack_id, "moving-ai-atlas-v0-alpha");
    assert_eq!(pack.scenarios.len(), 3);

    let scenario = &pack.scenarios[0];
    assert_eq!(scenario.scenario_id, "tiny-atlas-1");
    assert_eq!(scenario.width, 4);
    assert_eq!(scenario.height, 4);
    assert_eq!(scenario.request.start, Point::new(0, 0));
    assert_eq!(scenario.request.goal, Point::new(3, 3));

    // Check blocked cell from atlas map
    assert!(!scenario.grid.is_walkable(Point::new(1, 1)));
    assert!(scenario.grid.is_walkable(Point::new(0, 0)));

    // Check provenance
    let provenance = scenario
        .provenance
        .as_ref()
        .expect("atlas scenario should have provenance");
    assert_eq!(provenance.source_map, "fixtures/atlas/tiny.map");
    assert_eq!(provenance.source_scen, "fixtures/atlas/tiny.map.scen");
    assert_eq!(provenance.source_line, 0);
    assert!((provenance.source_optimal_length - 4.24264069).abs() <= 1e-8);
}
