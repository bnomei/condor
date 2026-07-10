use condor::navmesh::{
    NavmeshFixtureOracle, load_navmesh_benchmark_pack, load_navmesh_fixture_pack,
};
use condor::{
    NavmeshQuery, NavmeshQueryResult, NavmeshSearchError, Point2, PreparedNavmesh,
    PreparedNavmeshBuilder, TRAStarBuilder, TRAStarWaypointDatabaseAdaptiveLruBuilder,
};

const EPSILON: f64 = 1e-9;

#[test]
fn tra_star_adaptive_lru_builder_composes_prepared_tra_star() {
    let pack = load_navmesh_fixture_pack().expect("navmesh fixture pack should load");
    let fixture = pack
        .fixtures
        .iter()
        .find(|fixture| matches!(fixture.oracle, NavmeshFixtureOracle::ExactPath { .. }))
        .expect("fixture pack should include a reachable oracle");

    let baseline = TRAStarBuilder
        .preprocess(&fixture.navmesh)
        .expect("baseline tra-star should preprocess");
    let adaptive_lru = TRAStarWaypointDatabaseAdaptiveLruBuilder
        .preprocess(&fixture.navmesh)
        .expect("adaptive-lru waypoint tra-star should preprocess");

    assert_eq!(adaptive_lru.prepared_tra_star(), &baseline);
    assert_eq!(
        adaptive_lru.query(fixture.query),
        baseline.query(fixture.query),
        "adaptive-lru query classification should match baseline"
    );
}

#[test]
fn tra_star_adaptive_lru_preserves_path_quality_and_walkability() {
    let pack = load_navmesh_benchmark_pack().expect("navmesh benchmark pack should load");

    for scenario in &pack.scenarios {
        let baseline = TRAStarBuilder
            .preprocess(&scenario.navmesh)
            .expect("baseline tra-star should preprocess");
        let adaptive_lru = TRAStarWaypointDatabaseAdaptiveLruBuilder
            .preprocess(&scenario.navmesh)
            .expect("adaptive-lru waypoint tra-star should preprocess");

        let baseline_result = baseline
            .search(scenario.query)
            .expect("test request should be valid");
        let adaptive_result = adaptive_lru
            .search(scenario.query)
            .expect("test request should be valid");

        assert_eq!(
            adaptive_result.is_found(),
            baseline_result.is_found(),
            "adaptive-lru and baseline found-state should match for '{}'",
            scenario.scenario_id
        );

        let adaptive_path = adaptive_result
            .path()
            .expect("adaptive-lru tra-star should return a path");

        assert_eq!(
            adaptive_path.points().first(),
            Some(&scenario.query.start),
            "adaptive-lru path should start at query start for '{}'",
            scenario.scenario_id
        );
        assert_eq!(
            adaptive_path.points().last(),
            Some(&scenario.query.goal),
            "adaptive-lru path should end at query goal for '{}'",
            scenario.scenario_id
        );
        assert!(
            scenario.navmesh.path_is_walkable(adaptive_path.points()),
            "adaptive-lru path should stay walkable for '{}'",
            scenario.scenario_id
        );

        let baseline_cost = baseline_result
            .path()
            .map(|path| path.cost())
            .expect("baseline tra-star should report path cost");
        let adaptive_cost = adaptive_result
            .path()
            .map(|path| path.cost())
            .expect("adaptive-lru tra-star should report path cost");
        assert!(
            adaptive_cost <= baseline_cost + EPSILON,
            "adaptive-lru tra-star should preserve or improve path cost for '{}' (adaptive {adaptive_cost}, baseline {baseline_cost})",
            scenario.scenario_id
        );
    }
}

#[test]
fn tra_star_adaptive_lru_preserves_invalid_and_no_path_semantics() {
    let pack = load_navmesh_fixture_pack().expect("navmesh fixture pack should load");
    let blocked_fixture = pack
        .fixtures
        .iter()
        .find(|fixture| matches!(fixture.oracle, NavmeshFixtureOracle::NoPath))
        .expect("fixture pack should include a no-path oracle");

    let baseline_blocked = TRAStarBuilder
        .preprocess(&blocked_fixture.navmesh)
        .expect("baseline blocked navmesh should preprocess");
    let adaptive_blocked = TRAStarWaypointDatabaseAdaptiveLruBuilder
        .preprocess(&blocked_fixture.navmesh)
        .expect("adaptive-lru blocked navmesh should preprocess");

    assert_eq!(
        adaptive_blocked.query(blocked_fixture.query),
        baseline_blocked.query(blocked_fixture.query)
    );
    assert_eq!(
        adaptive_blocked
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
    let adaptive_reachable = TRAStarWaypointDatabaseAdaptiveLruBuilder
        .preprocess(&reachable_fixture.navmesh)
        .expect("adaptive-lru reachable navmesh should preprocess");

    let invalid_start = NavmeshQuery::new(Point2::new(-1.0, -1.0), reachable_fixture.query.goal);
    assert_eq!(
        adaptive_reachable.query(invalid_start),
        NavmeshQueryResult::InvalidStart
    );
    assert_eq!(
        adaptive_reachable.query(invalid_start),
        baseline_reachable.query(invalid_start)
    );
    assert_eq!(
        adaptive_reachable.search(invalid_start),
        Err(NavmeshSearchError::InvalidStart {
            point: invalid_start.start,
        })
    );
    assert_eq!(
        adaptive_reachable.search(invalid_start),
        baseline_reachable.search(invalid_start)
    );

    let invalid_goal = NavmeshQuery::new(reachable_fixture.query.start, Point2::new(-1.0, -1.0));
    assert_eq!(
        adaptive_reachable.query(invalid_goal),
        NavmeshQueryResult::InvalidGoal
    );
    assert_eq!(
        adaptive_reachable.query(invalid_goal),
        baseline_reachable.query(invalid_goal)
    );
    assert_eq!(
        adaptive_reachable.search(invalid_goal),
        Err(NavmeshSearchError::InvalidGoal {
            point: invalid_goal.goal,
        })
    );
    assert_eq!(
        adaptive_reachable.search(invalid_goal),
        baseline_reachable.search(invalid_goal)
    );
}

#[test]
fn tra_star_adaptive_lru_retention_is_bounded() {
    let pack = load_navmesh_fixture_pack().expect("navmesh fixture pack should load");
    let fixture = pack
        .fixtures
        .iter()
        .find(|fixture| matches!(fixture.oracle, NavmeshFixtureOracle::ExactPath { .. }))
        .expect("fixture pack should include a reachable oracle");

    let adaptive_lru = TRAStarWaypointDatabaseAdaptiveLruBuilder
        .preprocess(&fixture.navmesh)
        .expect("adaptive-lru waypoint tra-star should preprocess");

    assert_eq!(adaptive_lru.retained_waypoint_count(), 0);
    for _ in 0..8 {
        let result = adaptive_lru
            .search(fixture.query)
            .expect("test request should be valid");
        assert!(result.is_found());
    }

    assert!(
        adaptive_lru.retained_waypoint_count() > 0,
        "adaptive-lru should retain waypoint entries after repeated queries"
    );
    assert!(
        adaptive_lru.retained_waypoint_count() <= adaptive_lru.lru_capacity(),
        "adaptive-lru retained entries should stay within configured capacity"
    );
}
