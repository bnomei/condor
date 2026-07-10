use condor::navmesh::{
    NavmeshFixtureOracle, load_navmesh_benchmark_pack, load_navmesh_fixture_pack,
};
use condor::{
    NavmeshQuery, NavmeshQueryResult, Point2, PreparedNavmesh, PreparedNavmeshBuilder,
    TRAStarBuilder, TRAStarWaypointDatabaseTwoTierLruBuilder,
};

const EPSILON: f64 = 1e-9;

#[test]
fn tra_star_two_tier_lru_builder_composes_prepared_tra_star() {
    let pack = load_navmesh_fixture_pack().expect("navmesh fixture pack should load");
    let fixture = pack
        .fixtures
        .iter()
        .find(|fixture| matches!(fixture.oracle, NavmeshFixtureOracle::ExactPath { .. }))
        .expect("fixture pack should include a reachable oracle");

    let baseline = TRAStarBuilder
        .preprocess(&fixture.navmesh)
        .expect("baseline tra-star should preprocess");
    let two_tier_lru = TRAStarWaypointDatabaseTwoTierLruBuilder
        .preprocess(&fixture.navmesh)
        .expect("two-tier-lru waypoint tra-star should preprocess");

    assert_eq!(two_tier_lru.prepared_tra_star(), &baseline);
    assert_eq!(
        two_tier_lru.query(fixture.query),
        baseline.query(fixture.query),
        "two-tier-lru query classification should match baseline"
    );
}

#[test]
fn tra_star_two_tier_lru_preserves_path_quality_and_walkability() {
    let pack = load_navmesh_benchmark_pack().expect("navmesh benchmark pack should load");

    for scenario in &pack.scenarios {
        let baseline = TRAStarBuilder
            .preprocess(&scenario.navmesh)
            .expect("baseline tra-star should preprocess");
        let two_tier_lru = TRAStarWaypointDatabaseTwoTierLruBuilder
            .preprocess(&scenario.navmesh)
            .expect("two-tier-lru waypoint tra-star should preprocess");

        let baseline_result = baseline
            .search(scenario.query)
            .expect("test request should be valid");
        let two_tier_result = two_tier_lru
            .search(scenario.query)
            .expect("test request should be valid");

        assert_eq!(
            two_tier_result.is_found(),
            baseline_result.is_found(),
            "two-tier-lru and baseline found-state should match for '{}'",
            scenario.scenario_id
        );

        let two_tier_path = two_tier_result
            .path()
            .expect("two-tier-lru tra-star should return a path");

        assert_eq!(
            two_tier_path.points().first(),
            Some(&scenario.query.start),
            "two-tier-lru path should start at query start for '{}'",
            scenario.scenario_id
        );
        assert_eq!(
            two_tier_path.points().last(),
            Some(&scenario.query.goal),
            "two-tier-lru path should end at query goal for '{}'",
            scenario.scenario_id
        );
        assert!(
            scenario.navmesh.path_is_walkable(two_tier_path.points()),
            "two-tier-lru path should stay walkable for '{}'",
            scenario.scenario_id
        );

        let baseline_cost = baseline_result
            .path()
            .map(|path| path.cost())
            .expect("baseline tra-star should report path cost");
        let two_tier_cost = two_tier_result
            .path()
            .map(|path| path.cost())
            .expect("two-tier-lru tra-star should report path cost");
        assert!(
            two_tier_cost <= baseline_cost + EPSILON,
            "two-tier-lru tra-star should preserve or improve path cost for '{}' (two-tier {two_tier_cost}, baseline {baseline_cost})",
            scenario.scenario_id
        );
    }
}

#[test]
fn tra_star_two_tier_lru_preserves_invalid_and_no_path_semantics() {
    let pack = load_navmesh_fixture_pack().expect("navmesh fixture pack should load");
    let blocked_fixture = pack
        .fixtures
        .iter()
        .find(|fixture| matches!(fixture.oracle, NavmeshFixtureOracle::NoPath))
        .expect("fixture pack should include a no-path oracle");

    let baseline_blocked = TRAStarBuilder
        .preprocess(&blocked_fixture.navmesh)
        .expect("baseline blocked navmesh should preprocess");
    let two_tier_blocked = TRAStarWaypointDatabaseTwoTierLruBuilder
        .preprocess(&blocked_fixture.navmesh)
        .expect("two-tier-lru blocked navmesh should preprocess");

    assert_eq!(
        two_tier_blocked.query(blocked_fixture.query),
        baseline_blocked.query(blocked_fixture.query)
    );
    assert_eq!(
        two_tier_blocked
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
    let two_tier_reachable = TRAStarWaypointDatabaseTwoTierLruBuilder
        .preprocess(&reachable_fixture.navmesh)
        .expect("two-tier-lru reachable navmesh should preprocess");

    let invalid_start = NavmeshQuery::new(Point2::new(-1.0, -1.0), reachable_fixture.query.goal);
    assert_eq!(
        two_tier_reachable.query(invalid_start),
        NavmeshQueryResult::InvalidStart
    );
    assert_eq!(
        two_tier_reachable.query(invalid_start),
        baseline_reachable.query(invalid_start)
    );
    assert_eq!(
        two_tier_reachable.search(invalid_start),
        Err(condor::NavmeshSearchError::InvalidStart {
            point: invalid_start.start,
        })
    );
    assert_eq!(
        two_tier_reachable.search(invalid_start),
        baseline_reachable.search(invalid_start)
    );

    let invalid_goal = NavmeshQuery::new(reachable_fixture.query.start, Point2::new(-1.0, -1.0));
    assert_eq!(
        two_tier_reachable.query(invalid_goal),
        NavmeshQueryResult::InvalidGoal
    );
    assert_eq!(
        two_tier_reachable.query(invalid_goal),
        baseline_reachable.query(invalid_goal)
    );
    assert_eq!(
        two_tier_reachable.search(invalid_goal),
        Err(condor::NavmeshSearchError::InvalidGoal {
            point: invalid_goal.goal,
        })
    );
    assert_eq!(
        two_tier_reachable.search(invalid_goal),
        baseline_reachable.search(invalid_goal)
    );
}

#[test]
fn tra_star_two_tier_lru_retention_is_bounded_and_segmented() {
    let pack = load_navmesh_fixture_pack().expect("navmesh fixture pack should load");
    let fixture = pack
        .fixtures
        .iter()
        .find(|fixture| matches!(fixture.oracle, NavmeshFixtureOracle::ExactPath { .. }))
        .expect("fixture pack should include a reachable oracle");

    let two_tier_lru = TRAStarWaypointDatabaseTwoTierLruBuilder
        .preprocess(&fixture.navmesh)
        .expect("two-tier-lru waypoint tra-star should preprocess");

    assert_eq!(two_tier_lru.retained_waypoint_count(), 0);
    assert_eq!(two_tier_lru.retained_probation_count(), 0);
    assert_eq!(two_tier_lru.retained_protected_count(), 0);

    for _ in 0..8 {
        let result = two_tier_lru
            .search(fixture.query)
            .expect("test request should be valid");
        assert!(result.is_found());
    }

    assert!(
        two_tier_lru.retained_waypoint_count() > 0,
        "two-tier-lru should retain waypoint entries after repeated queries"
    );
    assert!(
        two_tier_lru.retained_waypoint_count() <= two_tier_lru.lru_capacity(),
        "two-tier-lru retained entries should stay within configured capacity"
    );
    assert!(
        two_tier_lru.retained_protected_count() <= two_tier_lru.protected_segment_capacity(),
        "two-tier-lru protected segment should stay within configured capacity"
    );
    assert_eq!(
        two_tier_lru.retained_waypoint_count(),
        two_tier_lru.retained_probation_count() + two_tier_lru.retained_protected_count(),
        "two-tier-lru total retained entries should equal probation plus protected segments"
    );
}
