use crate::support::{
    assert_navmesh_path_valid, assert_navmesh_search_exact_cost, assert_navmesh_search_no_path,
    expect_found_navmesh_path,
};
use condor::{NavmeshPathfinder, Polyanya};
use condor_harness::navmesh::{NavmeshFixtureOracle, load_navmesh_fixture_pack};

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
