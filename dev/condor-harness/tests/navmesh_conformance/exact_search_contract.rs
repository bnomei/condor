use crate::support::{
    assert_navmesh_exact_path_cost, assert_navmesh_path_valid, assert_navmesh_search_exact_cost,
    assert_navmesh_search_no_path, expect_found_navmesh_path,
};
use condor::{
    NavmeshPathfinder, NavmeshQuery, NavmeshSearchResult, NavmeshSearchStats, PolygonPath,
    SearchOutcome,
};
use condor_harness::navmesh::{
    NavmeshFixture, NavmeshFixtureOracle, NavmeshFixturePack, load_navmesh_fixture_pack,
};

fn fixture<'a>(pack: &'a NavmeshFixturePack, fixture_id: &str) -> &'a NavmeshFixture {
    pack.fixtures
        .iter()
        .find(|fixture| fixture.fixture_id == fixture_id)
        .unwrap_or_else(|| panic!("missing navmesh fixture {fixture_id}"))
}

/// Replays fixture witnesses to test the `NavmeshPathfinder` result contract without routing.
#[derive(Clone)]
struct FixtureWitnessNavmeshPathfinder {
    fixtures: Vec<NavmeshFixture>,
}

impl FixtureWitnessNavmeshPathfinder {
    fn new(fixtures: Vec<NavmeshFixture>) -> Self {
        Self { fixtures }
    }
}

impl NavmeshPathfinder for FixtureWitnessNavmeshPathfinder {
    fn name(&self) -> &'static str {
        "fixture-witness-navmesh"
    }

    fn search(&self, navmesh: &condor::Navmesh, query: NavmeshQuery) -> NavmeshSearchResult {
        let fixture = self
            .fixtures
            .iter()
            .find(|fixture| fixture.navmesh == *navmesh && fixture.query == query)
            .unwrap_or_else(|| {
                panic!(
                    "missing fixture replay for query {:?} -> {:?}",
                    query.start, query.goal
                )
            });

        match &fixture.oracle {
            NavmeshFixtureOracle::ExactPath { witness_path, .. } => Ok(SearchOutcome::found(
                PolygonPath::from_points(witness_path.clone())
                    .expect("polygon path contains at least one point"),
                NavmeshSearchStats {
                    visited_nodes: witness_path.len(),
                },
            )),
            NavmeshFixtureOracle::NoPath => Ok(SearchOutcome::no_path(NavmeshSearchStats {
                visited_nodes: 0,
            })),
        }
    }
}

#[test]
fn navmesh_fixture_pack_widens_to_exact_oracles_and_no_path() {
    let pack = load_navmesh_fixture_pack().expect("navmesh fixture pack should load");

    assert_eq!(pack.pack_id, "navmesh-pack-v0-alpha");
    assert_eq!(pack.format_version, 1);
    assert_eq!(pack.fixtures.len(), 3);

    let straight = fixture(&pack, "starter-two-cells-straight");
    let bend = fixture(&pack, "starter-l-bend-corner");
    let disconnected = fixture(&pack, "starter-disconnected-islands");

    match &straight.oracle {
        NavmeshFixtureOracle::ExactPath {
            expected_cost,
            witness_path,
        } => assert_navmesh_exact_path_cost(
            &straight.navmesh,
            straight.query,
            *expected_cost,
            witness_path,
            straight.fixture_id.as_str(),
        ),
        NavmeshFixtureOracle::NoPath => panic!("straight fixture should be exact"),
    }

    match &bend.oracle {
        NavmeshFixtureOracle::ExactPath {
            expected_cost,
            witness_path,
        } => assert_navmesh_exact_path_cost(
            &bend.navmesh,
            bend.query,
            *expected_cost,
            witness_path,
            bend.fixture_id.as_str(),
        ),
        NavmeshFixtureOracle::NoPath => panic!("bend fixture should be exact"),
    }

    assert!(
        matches!(disconnected.oracle, NavmeshFixtureOracle::NoPath),
        "disconnected fixture should remain a no-path oracle"
    );
}

#[test]
fn fixture_witness_navmesh_pathfinder_exercises_exact_navmesh_contract() {
    let pack = load_navmesh_fixture_pack().expect("navmesh fixture pack should load");
    let pathfinder = FixtureWitnessNavmeshPathfinder::new(pack.fixtures.clone());

    for fixture in &pack.fixtures {
        let result = pathfinder
            .search(&fixture.navmesh, fixture.query)
            .expect("test request should be valid");

        match &fixture.oracle {
            NavmeshFixtureOracle::ExactPath {
                expected_cost,
                witness_path: _,
            } => {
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
