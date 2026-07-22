use condor::navmesh::{
    NavmeshFixtureOracle, load_navmesh_benchmark_pack, load_navmesh_fixture_pack,
};
use condor::{ChannelSearch, NavmeshPathfinder, NavmeshSearchError, Point2, Polyanya, TAStar};

const EPSILON: f64 = 1e-9;

#[test]
fn ta_star_matches_current_navmesh_scenarios() {
    let pack = load_navmesh_benchmark_pack().expect("navmesh benchmark pack should load");

    for scenario in &pack.scenarios {
        let ta_result = TAStar
            .search(&scenario.navmesh, scenario.query)
            .expect("test request should be valid");
        assert!(
            ta_result.is_found(),
            "ta-star should find scenario '{}'",
            scenario.scenario_id
        );

        let path = ta_result.path().expect("ta-star should return a path");
        assert_eq!(
            path.points().first(),
            Some(&scenario.query.start),
            "ta-star path should start at the query start for '{}'",
            scenario.scenario_id
        );
        assert_eq!(
            path.points().last(),
            Some(&scenario.query.goal),
            "ta-star path should end at the query goal for '{}'",
            scenario.scenario_id
        );
        assert!(
            scenario.navmesh.path_is_walkable(path.points()),
            "ta-star path should stay inside the navmesh for '{}'",
            scenario.scenario_id
        );

        let channel_cost = ChannelSearch
            .search(&scenario.navmesh, scenario.query)
            .expect("test request should be valid")
            .path()
            .map(|path| path.cost())
            .expect("channel-search should report a path cost");
        let ta_cost = ta_result
            .path()
            .map(|path| path.cost())
            .expect("ta-star should report a path cost");
        assert!(
            ta_cost <= channel_cost + EPSILON,
            "ta-star should not be worse than channel-search for '{}'",
            scenario.scenario_id
        );

        let polyanya_cost = Polyanya
            .search(&scenario.navmesh, scenario.query)
            .expect("test request should be valid")
            .path()
            .map(|path| path.cost())
            .expect("polyanya should keep producing the exact reference path");
        assert!(
            ta_cost + EPSILON >= polyanya_cost,
            "ta-star should not beat the exact reference cost for '{}'",
            scenario.scenario_id
        );
    }
}

#[test]
fn ta_star_reports_no_path_for_invalid_and_disconnected_queries() {
    let pack = load_navmesh_fixture_pack().expect("navmesh fixture pack should load");
    let blocked_fixture = pack
        .fixtures
        .iter()
        .find(|fixture| matches!(fixture.oracle, NavmeshFixtureOracle::NoPath))
        .expect("fixture pack should include a no-path oracle");

    let blocked = TAStar
        .search(&blocked_fixture.navmesh, blocked_fixture.query)
        .expect("test request should be valid");
    assert!(
        !blocked.is_found(),
        "ta-star should not return a path for disconnected fixtures"
    );

    let reachable_fixture = pack
        .fixtures
        .iter()
        .find(|fixture| matches!(fixture.oracle, NavmeshFixtureOracle::ExactPath { .. }))
        .expect("fixture pack should include an exact oracle");
    let invalid = TAStar.search(
        &reachable_fixture.navmesh,
        condor::NavmeshQuery::new(
            condor::Point2::new(-1.0, -1.0),
            reachable_fixture.query.goal,
        ),
    );
    assert_eq!(
        invalid,
        Err(NavmeshSearchError::InvalidStart {
            point: Point2::new(-1.0, -1.0),
        })
    );
}
