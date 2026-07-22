use condor::navmesh::{
    NavmeshFixtureOracle, load_navmesh_benchmark_pack, load_navmesh_fixture_pack,
};
use condor::{
    ChannelSearch, NavmeshPathfinder, NavmeshQuery, NavmeshQueryResult, NavmeshSearchError, Point2,
    Polyanya, PreparedNavmesh, PreparedNavmeshBuilder, StaticPreparedNavmeshBuilder,
    TRAStarBuilder,
};

const EPSILON: f64 = 1e-9;

#[test]
fn tra_star_builder_composes_static_prepared_navmesh() {
    let pack = load_navmesh_fixture_pack().expect("navmesh fixture pack should load");
    let fixture = pack
        .fixtures
        .iter()
        .find(|fixture| matches!(fixture.oracle, NavmeshFixtureOracle::ExactPath { .. }))
        .expect("fixture pack should include a reachable oracle");

    let static_prepared = StaticPreparedNavmeshBuilder
        .preprocess(&fixture.navmesh)
        .expect("static prepared navmesh should build");
    let prepared = TRAStarBuilder
        .preprocess(&fixture.navmesh)
        .expect("tra-star should build on the static prepared substrate");

    assert_eq!(prepared.prepared_navmesh(), &static_prepared);
    assert_eq!(
        prepared.query(fixture.query),
        static_prepared.query(fixture.query)
    );
}

#[test]
fn tra_star_matches_current_navmesh_scenarios() {
    let pack = load_navmesh_benchmark_pack().expect("navmesh benchmark pack should load");

    for scenario in &pack.scenarios {
        let prepared = TRAStarBuilder
            .preprocess(&scenario.navmesh)
            .expect("benchmark navmesh should prepare cleanly");
        let result = prepared
            .search(scenario.query)
            .expect("test request should be valid");
        assert!(
            result.is_found(),
            "tra-star should find scenario '{}'",
            scenario.scenario_id
        );

        let path = result.path().expect("tra-star should return a path");
        assert_eq!(
            path.points().first(),
            Some(&scenario.query.start),
            "tra-star path should start at the query start for '{}'",
            scenario.scenario_id
        );
        assert_eq!(
            path.points().last(),
            Some(&scenario.query.goal),
            "tra-star path should end at the query goal for '{}'",
            scenario.scenario_id
        );
        assert!(
            scenario.navmesh.path_is_walkable(path.points()),
            "tra-star path should stay inside the navmesh for '{}'",
            scenario.scenario_id
        );

        let channel_cost = ChannelSearch
            .search(&scenario.navmesh, scenario.query)
            .expect("test request should be valid")
            .path()
            .map(|path| path.cost())
            .expect("channel-search should report a path cost");
        let tra_cost = result
            .path()
            .map(|path| path.cost())
            .expect("tra-star should report a path cost");
        assert!(
            tra_cost <= channel_cost + EPSILON,
            "tra-star should not be worse than channel-search for '{}'",
            scenario.scenario_id
        );

        let polyanya_cost = Polyanya
            .search(&scenario.navmesh, scenario.query)
            .expect("test request should be valid")
            .path()
            .map(|path| path.cost())
            .expect("polyanya should keep producing the exact reference path");
        assert!(
            tra_cost + EPSILON >= polyanya_cost,
            "tra-star should not beat the exact reference cost for '{}'",
            scenario.scenario_id
        );
    }
}

#[test]
fn tra_star_preserves_invalid_and_disconnected_semantics() {
    let pack = load_navmesh_fixture_pack().expect("navmesh fixture pack should load");
    let blocked_fixture = pack
        .fixtures
        .iter()
        .find(|fixture| matches!(fixture.oracle, NavmeshFixtureOracle::NoPath))
        .expect("fixture pack should include a no-path oracle");
    let blocked = TRAStarBuilder
        .preprocess(&blocked_fixture.navmesh)
        .expect("blocked navmesh should still prepare cleanly");

    assert_eq!(
        blocked.query(blocked_fixture.query),
        NavmeshQueryResult::NoPath {
            start_cell: blocked_fixture
                .navmesh
                .locate_point(blocked_fixture.query.start)
                .expect("blocked start should still resolve to a cell"),
            goal_cell: blocked_fixture
                .navmesh
                .locate_point(blocked_fixture.query.goal)
                .expect("blocked goal should still resolve to a cell"),
        }
    );
    assert!(
        !blocked
            .search(blocked_fixture.query)
            .expect("test request should be valid")
            .is_found(),
        "tra-star should not return a path for disconnected fixtures"
    );

    let reachable_fixture = pack
        .fixtures
        .iter()
        .find(|fixture| matches!(fixture.oracle, NavmeshFixtureOracle::ExactPath { .. }))
        .expect("fixture pack should include an exact oracle");
    let prepared = TRAStarBuilder
        .preprocess(&reachable_fixture.navmesh)
        .expect("reachable navmesh should prepare cleanly");

    let invalid_start = NavmeshQuery::new(Point2::new(-1.0, -1.0), reachable_fixture.query.goal);
    assert_eq!(
        prepared.query(invalid_start),
        NavmeshQueryResult::InvalidStart
    );
    assert_eq!(
        prepared.search(invalid_start),
        Err(NavmeshSearchError::InvalidStart {
            point: Point2::new(-1.0, -1.0),
        })
    );

    let invalid_goal = NavmeshQuery::new(reachable_fixture.query.start, Point2::new(-1.0, -1.0));
    assert_eq!(
        prepared.query(invalid_goal),
        NavmeshQueryResult::InvalidGoal
    );
    assert_eq!(
        prepared.search(invalid_goal),
        Err(NavmeshSearchError::InvalidGoal {
            point: Point2::new(-1.0, -1.0),
        })
    );
}
