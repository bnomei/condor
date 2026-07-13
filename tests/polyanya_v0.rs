#[path = "support/mod.rs"]
mod support;

use condor::navmesh::{NavmeshFixtureOracle, load_navmesh_fixture_pack};
use condor::{NavmeshPathfinder, Polyanya};
use support::{
    assert_navmesh_path_valid, assert_navmesh_search_exact_cost, assert_navmesh_search_no_path,
    expect_found_navmesh_path,
};

#[test]
fn polyanya_exercises_the_starter_exact_navmesh_pack() {
    let pack = load_navmesh_fixture_pack().expect("navmesh fixture pack should load");
    let pathfinder = Polyanya;

    for fixture in &pack.fixtures {
        let result = pathfinder
            .search(&fixture.navmesh, fixture.query)
            .expect("test request should be valid");

        match &fixture.oracle {
            NavmeshFixtureOracle::ExactPath { expected_cost, .. } => {
                let path = expect_found_navmesh_path(
                    &result,
                    pathfinder.name(),
                    fixture.fixture_id.as_str(),
                );
                assert_navmesh_path_valid(
                    &fixture.navmesh,
                    fixture.query,
                    path.points(),
                    pathfinder.name(),
                    fixture.fixture_id.as_str(),
                );
                assert_navmesh_search_exact_cost(
                    &result,
                    *expected_cost,
                    pathfinder.name(),
                    fixture.fixture_id.as_str(),
                );
            }
            NavmeshFixtureOracle::NoPath => {
                assert_navmesh_search_no_path(
                    &result,
                    pathfinder.name(),
                    fixture.fixture_id.as_str(),
                );
            }
        }
    }
}

#[test]
fn polyanya_propagates_f32_mesh_precision_collapse() {
    use condor::navmesh::adapter::PolyanyaMeshAdapterError;
    use condor::{Navmesh, NavmeshCell, NavmeshQuery, NavmeshSearchError, Point2};
    use std::error::Error as _;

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
    navmesh.validate().expect("f64 cell geometry is valid");

    let error = Polyanya
        .search(
            &navmesh,
            NavmeshQuery::new(
                Point2::new(base + 0.002, base + 0.002),
                Point2::new(base + 0.008, base + 0.008),
            ),
        )
        .expect_err("f32 precision collapse must be an adapter error, not no-path");

    match &error {
        NavmeshSearchError::PolyanyaMeshAdapter {
            source: PolyanyaMeshAdapterError::DegenerateCell { cell_index },
        } => assert_eq!(*cell_index, 0),
        other => panic!("expected propagated DegenerateCell, got {other:?}"),
    }
    assert!(
        error.source().is_some(),
        "public search error must preserve its adapter source"
    );
}
