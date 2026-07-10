use condor::navmesh::{
    NavmeshFixtureOracle, load_navmesh_benchmark_pack, load_navmesh_fixture_pack,
};
use condor::{
    NavmeshQuery, NavmeshQueryResult, Point2, PreparedNavmesh, PreparedNavmeshBuilder,
    TRAStarBuilder, TRAStarWaypointDatabaseCostAwareEvictionBuilder,
};

const EPSILON: f64 = 1e-9;

#[test]
fn tra_star_cost_aware_builder_composes_prepared_tra_star() {
    let pack = load_navmesh_fixture_pack().expect("navmesh fixture pack should load");
    let fixture = pack
        .fixtures
        .iter()
        .find(|fixture| matches!(fixture.oracle, NavmeshFixtureOracle::ExactPath { .. }))
        .expect("fixture pack should include a reachable oracle");

    let baseline = TRAStarBuilder
        .preprocess(&fixture.navmesh)
        .expect("baseline tra-star should preprocess");
    let cost_aware = TRAStarWaypointDatabaseCostAwareEvictionBuilder
        .preprocess(&fixture.navmesh)
        .expect("cost-aware waypoint tra-star should preprocess");

    assert_eq!(cost_aware.prepared_tra_star(), &baseline);
    assert_eq!(
        cost_aware.query(fixture.query),
        baseline.query(fixture.query),
        "cost-aware query classification should match baseline"
    );
}

#[test]
fn tra_star_cost_aware_preserves_path_quality_and_walkability() {
    let pack = load_navmesh_benchmark_pack().expect("navmesh benchmark pack should load");

    for scenario in &pack.scenarios {
        let baseline = TRAStarBuilder
            .preprocess(&scenario.navmesh)
            .expect("baseline tra-star should preprocess");
        let cost_aware = TRAStarWaypointDatabaseCostAwareEvictionBuilder
            .preprocess(&scenario.navmesh)
            .expect("cost-aware waypoint tra-star should preprocess");

        let baseline_result = baseline
            .search(scenario.query)
            .expect("test request should be valid");
        let cost_aware_result = cost_aware
            .search(scenario.query)
            .expect("test request should be valid");

        assert_eq!(
            cost_aware_result.is_found(),
            baseline_result.is_found(),
            "cost-aware and baseline found-state should match for '{}'",
            scenario.scenario_id
        );

        let cost_aware_path = cost_aware_result
            .path()
            .expect("cost-aware tra-star should return a path");

        assert_eq!(
            cost_aware_path.points().first(),
            Some(&scenario.query.start),
            "cost-aware path should start at query start for '{}'",
            scenario.scenario_id
        );
        assert_eq!(
            cost_aware_path.points().last(),
            Some(&scenario.query.goal),
            "cost-aware path should end at query goal for '{}'",
            scenario.scenario_id
        );
        assert!(
            scenario.navmesh.path_is_walkable(cost_aware_path.points()),
            "cost-aware path should stay walkable for '{}'",
            scenario.scenario_id
        );

        let baseline_cost = baseline_result
            .path()
            .map(|path| path.cost())
            .expect("baseline tra-star should report path cost");
        let cost_aware_cost = cost_aware_result
            .path()
            .map(|path| path.cost())
            .expect("cost-aware tra-star should report path cost");
        assert!(
            cost_aware_cost <= baseline_cost + EPSILON,
            "cost-aware tra-star should preserve or improve path cost for '{}' (cost-aware {cost_aware_cost}, baseline {baseline_cost})",
            scenario.scenario_id
        );
    }
}

#[test]
fn tra_star_cost_aware_preserves_invalid_and_no_path_semantics() {
    let pack = load_navmesh_fixture_pack().expect("navmesh fixture pack should load");
    let blocked_fixture = pack
        .fixtures
        .iter()
        .find(|fixture| matches!(fixture.oracle, NavmeshFixtureOracle::NoPath))
        .expect("fixture pack should include a no-path oracle");

    let baseline_blocked = TRAStarBuilder
        .preprocess(&blocked_fixture.navmesh)
        .expect("baseline blocked navmesh should preprocess");
    let cost_aware_blocked = TRAStarWaypointDatabaseCostAwareEvictionBuilder
        .preprocess(&blocked_fixture.navmesh)
        .expect("cost-aware blocked navmesh should preprocess");

    assert_eq!(
        cost_aware_blocked.query(blocked_fixture.query),
        baseline_blocked.query(blocked_fixture.query)
    );
    assert_eq!(
        cost_aware_blocked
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
    let cost_aware_reachable = TRAStarWaypointDatabaseCostAwareEvictionBuilder
        .preprocess(&reachable_fixture.navmesh)
        .expect("cost-aware reachable navmesh should preprocess");

    let invalid_start = NavmeshQuery::new(Point2::new(-1.0, -1.0), reachable_fixture.query.goal);
    assert_eq!(
        cost_aware_reachable.query(invalid_start),
        NavmeshQueryResult::InvalidStart
    );
    assert_eq!(
        cost_aware_reachable.query(invalid_start),
        baseline_reachable.query(invalid_start)
    );
    assert_eq!(
        cost_aware_reachable.search(invalid_start),
        Err(condor::NavmeshSearchError::InvalidStart {
            point: invalid_start.start,
        })
    );
    assert_eq!(
        cost_aware_reachable.search(invalid_start),
        baseline_reachable.search(invalid_start)
    );

    let invalid_goal = NavmeshQuery::new(reachable_fixture.query.start, Point2::new(-1.0, -1.0));
    assert_eq!(
        cost_aware_reachable.query(invalid_goal),
        NavmeshQueryResult::InvalidGoal
    );
    assert_eq!(
        cost_aware_reachable.query(invalid_goal),
        baseline_reachable.query(invalid_goal)
    );
    assert_eq!(
        cost_aware_reachable.search(invalid_goal),
        Err(condor::NavmeshSearchError::InvalidGoal {
            point: invalid_goal.goal,
        })
    );
    assert_eq!(
        cost_aware_reachable.search(invalid_goal),
        baseline_reachable.search(invalid_goal)
    );
}

#[test]
fn tra_star_cost_aware_retention_is_bounded_and_segmented() {
    let pack = load_navmesh_fixture_pack().expect("navmesh fixture pack should load");
    let fixture = pack
        .fixtures
        .iter()
        .find(|fixture| matches!(fixture.oracle, NavmeshFixtureOracle::ExactPath { .. }))
        .expect("fixture pack should include a reachable oracle");

    let cost_aware = TRAStarWaypointDatabaseCostAwareEvictionBuilder
        .preprocess(&fixture.navmesh)
        .expect("cost-aware waypoint tra-star should preprocess");

    assert_eq!(cost_aware.retained_waypoint_count(), 0);
    assert_eq!(cost_aware.retained_probation_count(), 0);
    assert_eq!(cost_aware.retained_protected_count(), 0);

    for _ in 0..8 {
        let result = cost_aware
            .search(fixture.query)
            .expect("test request should be valid");
        assert!(result.is_found());
    }

    assert!(
        cost_aware.retained_waypoint_count() > 0,
        "cost-aware should retain waypoint entries after repeated queries"
    );
    assert!(
        cost_aware.retained_waypoint_count() <= cost_aware.eviction_capacity(),
        "cost-aware retained entries should stay within configured capacity"
    );
    assert!(
        cost_aware.retained_protected_count() <= cost_aware.protected_segment_capacity(),
        "cost-aware protected segment should stay within configured capacity"
    );
    assert_eq!(
        cost_aware.retained_waypoint_count(),
        cost_aware.retained_probation_count() + cost_aware.retained_protected_count(),
        "cost-aware total retained entries should equal probation plus protected segments"
    );
}
