use condor::navmesh::{
    NavmeshFixtureOracle, load_navmesh_benchmark_pack, load_navmesh_fixture_pack,
};
use condor::{
    NavmeshQuery, NavmeshQueryResult, Point2, PreparedNavmesh, PreparedNavmeshBuilder,
    TRAStarBuilder, TRAStarWaypointDatabaseFixedDemotionRuleBuilder,
};

const EPSILON: f64 = 1e-9;

#[test]
fn tra_star_fixed_demotion_rule_builder_composes_prepared_tra_star() {
    let pack = load_navmesh_fixture_pack().expect("navmesh fixture pack should load");
    let fixture = pack
        .fixtures
        .iter()
        .find(|fixture| matches!(fixture.oracle, NavmeshFixtureOracle::ExactPath { .. }))
        .expect("fixture pack should include a reachable oracle");

    let baseline = TRAStarBuilder
        .preprocess(&fixture.navmesh)
        .expect("baseline tra-star should preprocess");
    let fixed_demotion = TRAStarWaypointDatabaseFixedDemotionRuleBuilder
        .preprocess(&fixture.navmesh)
        .expect("fixed-demotion waypoint tra-star should preprocess");

    assert_eq!(fixed_demotion.prepared_tra_star(), &baseline);
    assert_eq!(fixed_demotion.admission_cost_threshold(), 2.5);
    assert_eq!(fixed_demotion.promotion_hits_required(), 2);
    assert_eq!(
        fixed_demotion.query(fixture.query),
        baseline.query(fixture.query),
        "fixed-demotion query classification should match baseline"
    );
}

#[test]
fn tra_star_fixed_demotion_rule_preserves_path_quality_and_walkability() {
    let pack = load_navmesh_benchmark_pack().expect("navmesh benchmark pack should load");

    for scenario in &pack.scenarios {
        let baseline = TRAStarBuilder
            .preprocess(&scenario.navmesh)
            .expect("baseline tra-star should preprocess");
        let fixed_demotion = TRAStarWaypointDatabaseFixedDemotionRuleBuilder
            .preprocess(&scenario.navmesh)
            .expect("fixed-demotion waypoint tra-star should preprocess");

        let baseline_result = baseline
            .search(scenario.query)
            .expect("test request should be valid");
        let fixed_result = fixed_demotion
            .search(scenario.query)
            .expect("test request should be valid");

        assert_eq!(
            fixed_result.is_found(),
            baseline_result.is_found(),
            "fixed-demotion and baseline found-state should match for '{}'",
            scenario.scenario_id
        );

        let fixed_path = fixed_result
            .path()
            .expect("fixed-demotion tra-star should return a path");

        assert_eq!(
            fixed_path.points().first(),
            Some(&scenario.query.start),
            "fixed-demotion path should start at query start for '{}'",
            scenario.scenario_id
        );
        assert_eq!(
            fixed_path.points().last(),
            Some(&scenario.query.goal),
            "fixed-demotion path should end at query goal for '{}'",
            scenario.scenario_id
        );
        assert!(
            scenario.navmesh.path_is_walkable(fixed_path.points()),
            "fixed-demotion path should stay walkable for '{}'",
            scenario.scenario_id
        );

        let baseline_cost = baseline_result
            .path()
            .map(|path| path.cost())
            .expect("baseline tra-star should report path cost");
        let fixed_cost = fixed_result
            .path()
            .map(|path| path.cost())
            .expect("fixed-demotion tra-star should report path cost");
        assert!(
            fixed_cost <= baseline_cost + EPSILON,
            "fixed-demotion tra-star should preserve or improve path cost for '{}' (fixed-demotion {fixed_cost}, baseline {baseline_cost})",
            scenario.scenario_id
        );
    }
}

#[test]
fn tra_star_fixed_demotion_rule_preserves_invalid_and_no_path_semantics() {
    let pack = load_navmesh_fixture_pack().expect("navmesh fixture pack should load");
    let blocked_fixture = pack
        .fixtures
        .iter()
        .find(|fixture| matches!(fixture.oracle, NavmeshFixtureOracle::NoPath))
        .expect("fixture pack should include a no-path oracle");

    let baseline_blocked = TRAStarBuilder
        .preprocess(&blocked_fixture.navmesh)
        .expect("baseline blocked navmesh should preprocess");
    let fixed_demotion_blocked = TRAStarWaypointDatabaseFixedDemotionRuleBuilder
        .preprocess(&blocked_fixture.navmesh)
        .expect("fixed-demotion blocked navmesh should preprocess");

    assert_eq!(
        fixed_demotion_blocked.query(blocked_fixture.query),
        baseline_blocked.query(blocked_fixture.query)
    );
    assert_eq!(
        fixed_demotion_blocked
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
    let fixed_demotion_reachable = TRAStarWaypointDatabaseFixedDemotionRuleBuilder
        .preprocess(&reachable_fixture.navmesh)
        .expect("fixed-demotion reachable navmesh should preprocess");

    let invalid_start = NavmeshQuery::new(Point2::new(-1.0, -1.0), reachable_fixture.query.goal);
    assert_eq!(
        fixed_demotion_reachable.query(invalid_start),
        NavmeshQueryResult::InvalidStart
    );
    assert_eq!(
        fixed_demotion_reachable.query(invalid_start),
        baseline_reachable.query(invalid_start)
    );
    assert_eq!(
        fixed_demotion_reachable.search(invalid_start),
        baseline_reachable.search(invalid_start)
    );

    let invalid_goal = NavmeshQuery::new(reachable_fixture.query.start, Point2::new(-1.0, -1.0));
    assert_eq!(
        fixed_demotion_reachable.query(invalid_goal),
        NavmeshQueryResult::InvalidGoal
    );
    assert_eq!(
        fixed_demotion_reachable.query(invalid_goal),
        baseline_reachable.query(invalid_goal)
    );
    assert_eq!(
        fixed_demotion_reachable.search(invalid_goal),
        baseline_reachable.search(invalid_goal)
    );
}
