use condor::navmesh::{
    NavmeshFixtureOracle, load_navmesh_benchmark_pack, load_navmesh_fixture_pack,
};
use condor::{
    NavmeshQuery, NavmeshQueryResult, NavmeshSearchError, Point2, PreparedNavmesh,
    PreparedNavmeshBuilder, TRAStarBuilder, TRAStarWaypointDatabaseLazyQueryBuilder,
};

const EPSILON: f64 = 1e-9;

#[test]
fn tra_star_lazy_waypoint_builder_composes_prepared_tra_star() {
    let pack = load_navmesh_fixture_pack().expect("navmesh fixture pack should load");
    let fixture = pack
        .fixtures
        .iter()
        .find(|fixture| matches!(fixture.oracle, NavmeshFixtureOracle::ExactPath { .. }))
        .expect("fixture pack should include a reachable oracle");

    let baseline = TRAStarBuilder
        .preprocess(&fixture.navmesh)
        .expect("baseline tra-star should preprocess");
    let lazy_waypoint = TRAStarWaypointDatabaseLazyQueryBuilder
        .preprocess(&fixture.navmesh)
        .expect("lazy waypoint tra-star should preprocess");

    assert_eq!(lazy_waypoint.prepared_tra_star(), &baseline);
    assert_eq!(
        lazy_waypoint.query(fixture.query),
        baseline.query(fixture.query),
        "lazy waypoint query classification should match baseline"
    );
}

#[test]
fn tra_star_lazy_waypoint_preserves_path_quality_and_walkability() {
    let pack = load_navmesh_benchmark_pack().expect("navmesh benchmark pack should load");

    for scenario in &pack.scenarios {
        let baseline = TRAStarBuilder
            .preprocess(&scenario.navmesh)
            .expect("baseline tra-star should preprocess");
        let lazy_waypoint = TRAStarWaypointDatabaseLazyQueryBuilder
            .preprocess(&scenario.navmesh)
            .expect("lazy waypoint tra-star should preprocess");

        let baseline_result = baseline
            .search(scenario.query)
            .expect("test request should be valid");
        let lazy_result = lazy_waypoint
            .search(scenario.query)
            .expect("test request should be valid");

        assert_eq!(
            lazy_result.is_found(),
            baseline_result.is_found(),
            "lazy-waypoint and baseline found-state should match for '{}'",
            scenario.scenario_id
        );

        let lazy_path = lazy_result
            .path()
            .expect("lazy-waypoint tra-star should return a path");

        assert_eq!(
            lazy_path.points().first(),
            Some(&scenario.query.start),
            "lazy-waypoint path should start at query start for '{}'",
            scenario.scenario_id
        );
        assert_eq!(
            lazy_path.points().last(),
            Some(&scenario.query.goal),
            "lazy-waypoint path should end at query goal for '{}'",
            scenario.scenario_id
        );
        assert!(
            scenario.navmesh.path_is_walkable(lazy_path.points()),
            "lazy-waypoint path should stay walkable for '{}'",
            scenario.scenario_id
        );

        let baseline_cost = baseline_result
            .path()
            .map(|path| path.cost())
            .expect("baseline tra-star should report path cost");
        let lazy_cost = lazy_result
            .path()
            .map(|path| path.cost())
            .expect("lazy-waypoint tra-star should report path cost");
        assert!(
            lazy_cost <= baseline_cost + EPSILON,
            "lazy-waypoint tra-star should preserve or improve path cost for '{}' (lazy {lazy_cost}, baseline {baseline_cost})",
            scenario.scenario_id
        );
    }
}

#[test]
fn tra_star_lazy_waypoint_preserves_invalid_and_no_path_semantics() {
    let pack = load_navmesh_fixture_pack().expect("navmesh fixture pack should load");
    let blocked_fixture = pack
        .fixtures
        .iter()
        .find(|fixture| matches!(fixture.oracle, NavmeshFixtureOracle::NoPath))
        .expect("fixture pack should include a no-path oracle");

    let baseline_blocked = TRAStarBuilder
        .preprocess(&blocked_fixture.navmesh)
        .expect("baseline blocked navmesh should preprocess");
    let lazy_blocked = TRAStarWaypointDatabaseLazyQueryBuilder
        .preprocess(&blocked_fixture.navmesh)
        .expect("lazy-waypoint blocked navmesh should preprocess");

    assert_eq!(
        lazy_blocked.query(blocked_fixture.query),
        baseline_blocked.query(blocked_fixture.query)
    );
    assert_eq!(
        lazy_blocked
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
    let lazy_reachable = TRAStarWaypointDatabaseLazyQueryBuilder
        .preprocess(&reachable_fixture.navmesh)
        .expect("lazy-waypoint reachable navmesh should preprocess");

    let invalid_start = NavmeshQuery::new(Point2::new(-1.0, -1.0), reachable_fixture.query.goal);
    assert_eq!(
        lazy_reachable.query(invalid_start),
        NavmeshQueryResult::InvalidStart
    );
    assert_eq!(
        lazy_reachable.query(invalid_start),
        baseline_reachable.query(invalid_start)
    );
    assert_eq!(
        lazy_reachable.search(invalid_start),
        Err(NavmeshSearchError::InvalidStart {
            point: invalid_start.start,
        })
    );
    assert_eq!(
        lazy_reachable.search(invalid_start),
        baseline_reachable.search(invalid_start)
    );

    let invalid_goal = NavmeshQuery::new(reachable_fixture.query.start, Point2::new(-1.0, -1.0));
    assert_eq!(
        lazy_reachable.query(invalid_goal),
        NavmeshQueryResult::InvalidGoal
    );
    assert_eq!(
        lazy_reachable.query(invalid_goal),
        baseline_reachable.query(invalid_goal)
    );
    assert_eq!(
        lazy_reachable.search(invalid_goal),
        Err(NavmeshSearchError::InvalidGoal {
            point: invalid_goal.goal,
        })
    );
    assert_eq!(
        lazy_reachable.search(invalid_goal),
        baseline_reachable.search(invalid_goal)
    );
}
