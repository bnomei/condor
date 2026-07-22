use condor::{
    Point2,
    navmesh::adapter::{PolyanyaMeshAdapter, points_equal, to_external_vec2},
};
use condor_harness::navmesh::{NavmeshFixtureOracle, load_navmesh_fixture_pack};

#[test]
fn adapter_preserves_portal_subsegment_endpoints_as_mesh_vertices() {
    let pack = load_navmesh_fixture_pack().expect("navmesh fixture pack should load");
    let fixture = pack
        .fixtures
        .iter()
        .find(|fixture| fixture.fixture_id == "starter-l-bend-corner")
        .expect("fixture should exist");

    let adapter = PolyanyaMeshAdapter::from_navmesh(&fixture.navmesh)
        .expect("adapter should build from navmesh");

    let mut mesh = adapter
        .into_external_mesh()
        .expect("should convert to polyanya mesh");
    mesh.bake();

    let path = mesh
        .path(
            to_external_vec2(fixture.query.start),
            to_external_vec2(fixture.query.goal),
        )
        .expect("mesh should find a path");

    match &fixture.oracle {
        NavmeshFixtureOracle::ExactPath { expected_cost, .. } => {
            let mut waypoints = Vec::with_capacity(path.path.len() + 2);
            waypoints.push(fixture.query.start);
            waypoints.extend(
                path.path
                    .into_iter()
                    .map(|v| Point2::new(f64::from(v.x), f64::from(v.y))),
            );
            waypoints.push(fixture.query.goal);

            let actual_cost = waypoints
                .windows(2)
                .map(|pair| pair[0].distance_to(pair[1]))
                .sum::<f64>();

            assert!(
                (actual_cost - expected_cost).abs() <= 1e-9,
                "mesh search should preserve exact bend cost: expected {}, got {}",
                expected_cost,
                actual_cost
            );
        }
        NavmeshFixtureOracle::NoPath => panic!("fixture should be exact"),
    }
}

#[test]
fn adapter_supports_no_path_fixtures() {
    let pack = load_navmesh_fixture_pack().expect("navmesh fixture pack should load");
    let fixture = pack
        .fixtures
        .iter()
        .find(|fixture| fixture.fixture_id == "starter-disconnected-islands")
        .expect("fixture should exist");

    let adapter = PolyanyaMeshAdapter::from_navmesh(&fixture.navmesh)
        .expect("adapter should build from navmesh");
    let mut mesh = adapter
        .into_external_mesh()
        .expect("should convert to polyanya mesh");
    mesh.bake();

    let path = mesh.path(
        to_external_vec2(fixture.query.start),
        to_external_vec2(fixture.query.goal),
    );

    assert!(
        path.is_none(),
        "disconnected islands should have no path in the adapted mesh"
    );
}

#[test]
fn adapter_refuses_illegal_boundary_transitions() {
    let pack = load_navmesh_fixture_pack().expect("navmesh fixture pack should load");
    let fixture = pack
        .fixtures
        .iter()
        .find(|fixture| fixture.fixture_id == "starter-l-bend-corner")
        .expect("fixture should exist");

    let adapter = PolyanyaMeshAdapter::from_navmesh(&fixture.navmesh)
        .expect("adapter should build from navmesh");
    let mut mesh = adapter
        .into_external_mesh()
        .expect("should convert to polyanya mesh");
    mesh.bake();

    // Corner (4,4) is not a portal vertex; a legal shortest path would use it if welded.
    // Expect portal endpoints (4, 3.5) and (4.5, 4) instead (~7.65 vs ~7.40 via corner).
    let path = mesh
        .path(
            to_external_vec2(fixture.query.start),
            to_external_vec2(fixture.query.goal),
        )
        .expect("mesh should find a path");

    let waypoints: Vec<Point2> = path
        .path
        .iter()
        .map(|v| Point2::new(f64::from(v.x), f64::from(v.y)))
        .collect();

    assert!(
        waypoints
            .iter()
            .any(|p| points_equal(*p, Point2::new(4.0, 3.5))),
        "path should go through portal endpoint (4.0, 3.5)"
    );
    assert!(
        waypoints
            .iter()
            .any(|p| points_equal(*p, Point2::new(4.5, 4.0))),
        "path should go through portal endpoint (4.5, 4.0)"
    );
    assert!(
        !waypoints
            .iter()
            .any(|p| points_equal(*p, Point2::new(4.0, 4.0))),
        "path should NOT go through illegal corner (4.0, 4.0)"
    );
}
