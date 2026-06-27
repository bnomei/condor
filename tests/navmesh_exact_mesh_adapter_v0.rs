use condor::navmesh::{NavmeshFixtureOracle, load_navmesh_fixture_pack};
use condor::{
    Point2,
    navmesh::adapter::{PolyanyaMeshAdapter, points_equal, to_external_vec2},
};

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

    // Convert adapter to external mesh to verify we can still search on it
    let mut mesh = adapter
        .into_external_mesh()
        .expect("should convert to polyanya mesh");
    mesh.bake();

    // Verify the exact bend cost is preserved when searching on the mesh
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

    // The point (4.0, 4.0) is a corner of the bridge cell but NOT part of any portal.
    // Transitioning from left cell to upper cell through (4.0, 4.0) should be illegal
    // if the portals are [4.0, 0.5]-[4.0, 3.5] and [4.5, 4.0]-[7.5, 4.0].

    // We can't easily test "illegal transitions" directly on the mesh without an algorithm,
    // but the fact that the shortest path DOES go through (4, 3.5) and (4.5, 4.0)
    // instead of (4.0, 4.0) is a good sign, because (4,4) would be a shorter path
    // if it were legal.

    // Dist from (1,1) to (5,7) via (4,4):
    // dist((1,1), (4,4)) = sqrt(3^2 + 3^2) = sqrt(18) = 4.24264
    // dist((4,4), (5,7)) = sqrt(1^2 + 3^2) = sqrt(10) = 3.16228
    // Total = 7.40492
    // Our expected cost is 7.65361, which is LONGER.
    // So if (4,4) were a legal portal transition, the shortest path would use it.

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

    // The waypoints should include (4.0, 3.5) and (4.5, 4.0)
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

    // It should NOT go through (4.0, 4.0)
    assert!(
        !waypoints
            .iter()
            .any(|p| points_equal(*p, Point2::new(4.0, 4.0))),
        "path should NOT go through illegal corner (4.0, 4.0)"
    );
}

#[test]
fn adapter_reports_degenerate_cell_when_f32_quantization_collapses_triangles() {
    use condor::navmesh::adapter::PolyanyaMeshAdapterError;
    use condor::{Navmesh, NavmeshCell};

    // A 0.01-side square near (1e6, 1e6): non-degenerate in f64 (area 1e-4),
    // but every vertex rounds to the same f32 value (f32 resolution at 1e6 is
    // ~0.06), collapsing all triangles. The adapter must surface this as a
    // DegenerateCell error rather than silently emitting a cell with no
    // triangles (which would yield false no-path results downstream).
    let base = 1.0e6;
    let side = 0.01;
    let navmesh = Navmesh::new(
        vec![NavmeshCell::new(
            "far-tiny",
            vec![
                Point2::new(base, base),
                Point2::new(base + side, base),
                Point2::new(base + side, base + side),
                Point2::new(base, base + side),
            ],
        )],
        Vec::new(),
    );
    // The cell is valid under the f64 navmesh contract.
    navmesh.validate().expect("f64 cell geometry is valid");

    match PolyanyaMeshAdapter::from_navmesh(&navmesh) {
        Err(PolyanyaMeshAdapterError::DegenerateCell { cell_index }) => {
            assert_eq!(cell_index, 0);
        }
        Ok(_) => panic!("adapter must not silently drop an f32-collapsed cell"),
        Err(other) => panic!("expected DegenerateCell, got {other:?}"),
    }
}
