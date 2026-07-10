use condor::navmesh::{
    NavmeshFixtureOracle, load_navmesh_benchmark_pack, load_navmesh_fixture_pack,
};
use condor::{
    NavmeshQuery, NavmeshQueryResult, NavmeshSearchError, Point2, PreparedNavmesh,
    PreparedNavmeshBuilder, TRAStarBuilder, TRAStarWaypointDatabaseFixedDemotionRuleBuilder,
    TRAStarWaypointDatabasePolicyProfile, TRAStarWaypointDatabasePolicyProfileBuilder,
};

const EPSILON: f64 = 1e-9;

#[test]
fn tra_star_policy_profile_v1_builder_exposes_the_landed_policy_surface() {
    let pack = load_navmesh_fixture_pack().expect("navmesh fixture pack should load");
    let fixture = pack
        .fixtures
        .iter()
        .find(|fixture| matches!(fixture.oracle, NavmeshFixtureOracle::ExactPath { .. }))
        .expect("fixture pack should include a reachable oracle");

    let baseline = TRAStarBuilder
        .preprocess(&fixture.navmesh)
        .expect("baseline tra-star should preprocess");
    let policy_profile = TRAStarWaypointDatabasePolicyProfileBuilder::default()
        .preprocess(&fixture.navmesh)
        .expect("policy-profile waypoint tra-star should preprocess");

    assert_eq!(policy_profile.prepared_tra_star(), &baseline);
    assert_eq!(
        policy_profile.policy_profile(),
        TRAStarWaypointDatabasePolicyProfile::V1
    );
    assert_eq!(policy_profile.admission_cost_threshold(), 2.5);
    assert_eq!(policy_profile.promotion_hits_required(), 2);
    assert_eq!(
        policy_profile.query(fixture.query),
        baseline.query(fixture.query),
        "policy-profile query classification should match baseline"
    );
}

#[test]
fn tra_star_policy_profile_v1_matches_fixed_demotion_retention_behavior() {
    let pack = load_navmesh_fixture_pack().expect("navmesh fixture pack should load");
    let wide_fixture = pack
        .fixtures
        .iter()
        .find(|fixture| fixture.fixture_id == "starter-l-bend-corner")
        .expect("fixture pack should include the wider l-bend fixture");

    let fixed_demotion = TRAStarWaypointDatabaseFixedDemotionRuleBuilder
        .preprocess(&wide_fixture.navmesh)
        .expect("fixed-demotion waypoint tra-star should preprocess");
    let policy_profile = TRAStarWaypointDatabasePolicyProfileBuilder::default()
        .preprocess(&wide_fixture.navmesh)
        .expect("policy-profile waypoint tra-star should preprocess");

    for _ in 0..3 {
        assert!(
            fixed_demotion
                .search(wide_fixture.query)
                .expect("test request should be valid")
                .is_found()
        );
        assert!(
            policy_profile
                .search(wide_fixture.query)
                .expect("test request should be valid")
                .is_found()
        );
    }

    assert_eq!(
        policy_profile.retained_waypoint_count(),
        fixed_demotion.retained_waypoint_count()
    );
    assert_eq!(
        policy_profile.retained_probation_count(),
        fixed_demotion.retained_probation_count()
    );
    assert_eq!(
        policy_profile.retained_protected_count(),
        fixed_demotion.retained_protected_count()
    );
}

#[test]
fn tra_star_policy_profile_v1_preserves_path_quality_and_walkability() {
    let pack = load_navmesh_benchmark_pack().expect("navmesh benchmark pack should load");

    for scenario in &pack.scenarios {
        let baseline = TRAStarBuilder
            .preprocess(&scenario.navmesh)
            .expect("baseline tra-star should preprocess");
        let policy_profile = TRAStarWaypointDatabasePolicyProfileBuilder::default()
            .preprocess(&scenario.navmesh)
            .expect("policy-profile waypoint tra-star should preprocess");

        let baseline_result = baseline
            .search(scenario.query)
            .expect("test request should be valid");
        let policy_result = policy_profile
            .search(scenario.query)
            .expect("test request should be valid");

        assert_eq!(
            policy_result.is_found(),
            baseline_result.is_found(),
            "policy-profile and baseline found-state should match for '{}'",
            scenario.scenario_id
        );

        let policy_path = policy_result
            .path()
            .expect("policy-profile tra-star should return a path");

        assert_eq!(
            policy_path.points().first(),
            Some(&scenario.query.start),
            "policy-profile path should start at query start for '{}'",
            scenario.scenario_id
        );
        assert_eq!(
            policy_path.points().last(),
            Some(&scenario.query.goal),
            "policy-profile path should end at query goal for '{}'",
            scenario.scenario_id
        );
        assert!(
            scenario.navmesh.path_is_walkable(policy_path.points()),
            "policy-profile path should stay walkable for '{}'",
            scenario.scenario_id
        );

        let baseline_cost = baseline_result
            .path()
            .map(|path| path.cost())
            .expect("baseline tra-star should report path cost");
        let policy_cost = policy_result
            .path()
            .map(|path| path.cost())
            .expect("policy-profile tra-star should report path cost");
        assert!(
            policy_cost <= baseline_cost + EPSILON,
            "policy-profile tra-star should preserve or improve path cost for '{}' (policy-profile {policy_cost}, baseline {baseline_cost})",
            scenario.scenario_id
        );
    }
}

#[test]
fn tra_star_policy_profile_v1_preserves_invalid_and_no_path_semantics() {
    let pack = load_navmesh_fixture_pack().expect("navmesh fixture pack should load");
    let blocked_fixture = pack
        .fixtures
        .iter()
        .find(|fixture| matches!(fixture.oracle, NavmeshFixtureOracle::NoPath))
        .expect("fixture pack should include a no-path oracle");

    let baseline_blocked = TRAStarBuilder
        .preprocess(&blocked_fixture.navmesh)
        .expect("baseline blocked navmesh should preprocess");
    let policy_profile_blocked = TRAStarWaypointDatabasePolicyProfileBuilder::default()
        .preprocess(&blocked_fixture.navmesh)
        .expect("policy-profile blocked navmesh should preprocess");

    assert_eq!(
        policy_profile_blocked.query(blocked_fixture.query),
        baseline_blocked.query(blocked_fixture.query)
    );
    assert_eq!(
        policy_profile_blocked
            .search(blocked_fixture.query)
            .expect("blocked request should be valid")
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
    let policy_profile_reachable = TRAStarWaypointDatabasePolicyProfileBuilder::default()
        .preprocess(&reachable_fixture.navmesh)
        .expect("policy-profile reachable navmesh should preprocess");

    let invalid_start = NavmeshQuery::new(Point2::new(-1.0, -1.0), reachable_fixture.query.goal);
    assert_eq!(
        policy_profile_reachable.query(invalid_start),
        NavmeshQueryResult::InvalidStart
    );
    assert_eq!(
        policy_profile_reachable.query(invalid_start),
        baseline_reachable.query(invalid_start)
    );
    assert_eq!(
        policy_profile_reachable.search(invalid_start),
        Err(NavmeshSearchError::InvalidStart {
            point: invalid_start.start,
        })
    );
    assert_eq!(
        policy_profile_reachable.search(invalid_start),
        baseline_reachable.search(invalid_start)
    );

    let invalid_goal = NavmeshQuery::new(reachable_fixture.query.start, Point2::new(-1.0, -1.0));
    assert_eq!(
        policy_profile_reachable.query(invalid_goal),
        NavmeshQueryResult::InvalidGoal
    );
    assert_eq!(
        policy_profile_reachable.query(invalid_goal),
        baseline_reachable.query(invalid_goal)
    );
    assert_eq!(
        policy_profile_reachable.search(invalid_goal),
        Err(NavmeshSearchError::InvalidGoal {
            point: invalid_goal.goal,
        })
    );
    assert_eq!(
        policy_profile_reachable.search(invalid_goal),
        baseline_reachable.search(invalid_goal)
    );
}
