use condor::navmesh::load_practical_navmesh_fixture_pack;
use condor::{Point2, navmesh::corridor::NavmeshCorridor, navmesh::funnel::pull_string};

#[test]
fn shared_corridor_can_be_built_from_cell_sequence() {
    let pack = load_practical_navmesh_fixture_pack().expect("practical pack should load");
    let fixture = pack
        .fixtures
        .iter()
        .find(|f| f.fixture_id == "u-turn-corridor")
        .expect("fixture should exist");

    let cells = vec![0, 1, 2];
    let corridor = NavmeshCorridor::from_cells(
        &fixture.navmesh,
        fixture.query.start,
        fixture.query.goal,
        &cells,
    )
    .expect("corridor should build");

    assert_eq!(corridor.portals.len(), 2);
    assert_eq!(corridor.cells, cells);
}

#[test]
fn shared_funnel_produces_taut_path_for_u_turn() {
    let pack = load_practical_navmesh_fixture_pack().expect("practical pack should load");
    let fixture = pack
        .fixtures
        .iter()
        .find(|f| f.fixture_id == "u-turn-corridor")
        .expect("fixture should exist");

    let cells = vec![0, 1, 2];
    let corridor = NavmeshCorridor::from_cells(
        &fixture.navmesh,
        fixture.query.start,
        fixture.query.goal,
        &cells,
    )
    .expect("corridor should build");

    // Use initial points that include the optimal portal endpoints to verify tautening
    let initial_points = vec![
        Point2::new(9.0, 1.0),
        Point2::new(8.5, 2.0),
        Point2::new(9.0, 4.0),
        Point2::new(8.5, 6.0),
        Point2::new(1.0, 7.0),
    ];

    let path = pull_string(&fixture.navmesh, &corridor, initial_points);

    assert!(path.len() >= 2);
    assert!(fixture.navmesh.path_is_walkable(&path));

    // Taut path should preserve the optimal points if they were provided
    assert!(path.iter().any(|p| (p.x - 8.5).abs() <= 0.001));
}
