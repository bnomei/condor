use condor::navmesh::{
    NavmeshFixtureOracle, load_navmesh_benchmark_pack, load_navmesh_fixture_pack,
};
use condor::{
    NavmeshQuery, NavmeshQueryResult, Point2, PreparedNavmesh, PreparedNavmeshBuilder,
    TRAStarBuilder, TRAStarWaypointDatabaseStaticBuilder,
};

const EPSILON: f64 = 1e-9;

#[test]
fn tra_star_waypoint_database_builder_composes_prepared_tra_star() {
    let pack = load_navmesh_fixture_pack().expect("navmesh fixture pack should load");
    let fixture = pack
        .fixtures
        .iter()
        .find(|fixture| matches!(fixture.oracle, NavmeshFixtureOracle::ExactPath { .. }))
        .expect("fixture pack should include a reachable oracle");

    let baseline = TRAStarBuilder
        .preprocess(&fixture.navmesh)
        .expect("baseline tra-star should preprocess");
    let waypoint = TRAStarWaypointDatabaseStaticBuilder
        .preprocess(&fixture.navmesh)
        .expect("waypoint-database tra-star should preprocess");

    assert_eq!(waypoint.prepared_tra_star(), &baseline);
    assert!(
        waypoint.waypoint_entry_count() > 0,
        "waypoint-database tra-star should materialize at least one waypoint entry"
    );
    assert_eq!(waypoint.query(fixture.query), baseline.query(fixture.query));
}

#[test]
fn tra_star_waypoint_database_preserves_path_quality_and_walkability() {
    let pack = load_navmesh_benchmark_pack().expect("navmesh benchmark pack should load");

    for scenario in &pack.scenarios {
        let baseline = TRAStarBuilder
            .preprocess(&scenario.navmesh)
            .expect("baseline tra-star should preprocess");
        let waypoint = TRAStarWaypointDatabaseStaticBuilder
            .preprocess(&scenario.navmesh)
            .expect("waypoint-database tra-star should preprocess");

        let baseline_result = baseline
            .search(scenario.query)
            .expect("test request should be valid");
        let waypoint_result = waypoint
            .search(scenario.query)
            .expect("test request should be valid");

        assert_eq!(
            waypoint_result.is_found(),
            baseline_result.is_found(),
            "waypoint-database and baseline search found-state should match for '{}'",
            scenario.scenario_id
        );

        let waypoint_path = waypoint_result
            .path()
            .expect("waypoint-database tra-star should return a path");

        assert_eq!(
            waypoint_path.points().first(),
            Some(&scenario.query.start),
            "waypoint path should start at query start for '{}'",
            scenario.scenario_id
        );
        assert_eq!(
            waypoint_path.points().last(),
            Some(&scenario.query.goal),
            "waypoint path should end at query goal for '{}'",
            scenario.scenario_id
        );
        assert!(
            scenario.navmesh.path_is_walkable(waypoint_path.points()),
            "waypoint path should stay walkable for '{}'",
            scenario.scenario_id
        );

        let baseline_cost = baseline_result
            .path()
            .map(|path| path.cost())
            .expect("baseline tra-star should report path cost");
        let waypoint_cost = waypoint_result
            .path()
            .map(|path| path.cost())
            .expect("waypoint-database tra-star should report path cost");
        assert!(
            waypoint_cost <= baseline_cost + EPSILON,
            "waypoint-database tra-star should preserve or improve path cost for '{}' (waypoint {waypoint_cost}, baseline {baseline_cost})",
            scenario.scenario_id
        );
    }
}

#[test]
fn tra_star_waypoint_database_preserves_invalid_and_no_path_semantics() {
    let pack = load_navmesh_fixture_pack().expect("navmesh fixture pack should load");
    let blocked_fixture = pack
        .fixtures
        .iter()
        .find(|fixture| matches!(fixture.oracle, NavmeshFixtureOracle::NoPath))
        .expect("fixture pack should include a no-path oracle");

    let baseline_blocked = TRAStarBuilder
        .preprocess(&blocked_fixture.navmesh)
        .expect("baseline blocked navmesh should preprocess");
    let waypoint_blocked = TRAStarWaypointDatabaseStaticBuilder
        .preprocess(&blocked_fixture.navmesh)
        .expect("waypoint blocked navmesh should preprocess");

    assert_eq!(
        waypoint_blocked.query(blocked_fixture.query),
        baseline_blocked.query(blocked_fixture.query)
    );
    assert_eq!(
        waypoint_blocked
            .search(blocked_fixture.query)
            .expect("test request should be valid")
            .is_found(),
        baseline_blocked
            .search(blocked_fixture.query)
            .expect("test request should be valid")
            .is_found()
    );

    let reachable_fixture = pack
        .fixtures
        .iter()
        .find(|fixture| matches!(fixture.oracle, NavmeshFixtureOracle::ExactPath { .. }))
        .expect("fixture pack should include an exact-path oracle");

    let baseline_reachable = TRAStarBuilder
        .preprocess(&reachable_fixture.navmesh)
        .expect("baseline reachable navmesh should preprocess");
    let waypoint_reachable = TRAStarWaypointDatabaseStaticBuilder
        .preprocess(&reachable_fixture.navmesh)
        .expect("waypoint reachable navmesh should preprocess");

    let invalid_start = NavmeshQuery::new(Point2::new(-1.0, -1.0), reachable_fixture.query.goal);
    assert_eq!(
        waypoint_reachable.query(invalid_start),
        NavmeshQueryResult::InvalidStart
    );
    assert_eq!(
        waypoint_reachable.query(invalid_start),
        baseline_reachable.query(invalid_start)
    );
    assert_eq!(
        waypoint_reachable.search(invalid_start),
        Err(condor::NavmeshSearchError::InvalidStart {
            point: invalid_start.start,
        })
    );
    assert_eq!(
        waypoint_reachable.search(invalid_start),
        baseline_reachable.search(invalid_start)
    );

    let invalid_goal = NavmeshQuery::new(reachable_fixture.query.start, Point2::new(-1.0, -1.0));
    assert_eq!(
        waypoint_reachable.query(invalid_goal),
        NavmeshQueryResult::InvalidGoal
    );
    assert_eq!(
        waypoint_reachable.query(invalid_goal),
        baseline_reachable.query(invalid_goal)
    );
    assert_eq!(
        waypoint_reachable.search(invalid_goal),
        Err(condor::NavmeshSearchError::InvalidGoal {
            point: invalid_goal.goal,
        })
    );
    assert_eq!(
        waypoint_reachable.search(invalid_goal),
        baseline_reachable.search(invalid_goal)
    );
}
