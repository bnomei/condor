use condor::navmesh::{
    NavmeshFixtureOracle, load_navmesh_benchmark_pack, load_navmesh_fixture_pack,
};
use condor::{
    NavmeshQuery, NavmeshQueryResult, Point2, PreparedNavmesh, PreparedNavmeshBuilder,
    TRAStarBuilder, TRAStarWaypointDatabaseFixedAdmissionThresholdBuilder,
};

const EPSILON: f64 = 1e-9;

#[test]
fn tra_star_fixed_admission_threshold_builder_composes_prepared_tra_star() {
    let pack = load_navmesh_fixture_pack().expect("navmesh fixture pack should load");
    let fixture = pack
        .fixtures
        .iter()
        .find(|fixture| matches!(fixture.oracle, NavmeshFixtureOracle::ExactPath { .. }))
        .expect("fixture pack should include a reachable oracle");

    let baseline = TRAStarBuilder
        .preprocess(&fixture.navmesh)
        .expect("baseline tra-star should preprocess");
    let fixed_threshold = TRAStarWaypointDatabaseFixedAdmissionThresholdBuilder
        .preprocess(&fixture.navmesh)
        .expect("fixed-threshold waypoint tra-star should preprocess");

    assert_eq!(fixed_threshold.prepared_tra_star(), &baseline);
    assert_eq!(
        fixed_threshold.query(fixture.query),
        baseline.query(fixture.query),
        "fixed-threshold query classification should match baseline"
    );
}

#[test]
fn tra_star_fixed_admission_threshold_preserves_path_quality_and_walkability() {
    let pack = load_navmesh_benchmark_pack().expect("navmesh benchmark pack should load");

    for scenario in &pack.scenarios {
        let baseline = TRAStarBuilder
            .preprocess(&scenario.navmesh)
            .expect("baseline tra-star should preprocess");
        let fixed_threshold = TRAStarWaypointDatabaseFixedAdmissionThresholdBuilder
            .preprocess(&scenario.navmesh)
            .expect("fixed-threshold waypoint tra-star should preprocess");

        let baseline_result = baseline
            .search(scenario.query)
            .expect("test request should be valid");
        let fixed_result = fixed_threshold
            .search(scenario.query)
            .expect("test request should be valid");

        assert_eq!(
            fixed_result.is_found(),
            baseline_result.is_found(),
            "fixed-threshold and baseline found-state should match for '{}'",
            scenario.scenario_id
        );

        let fixed_path = fixed_result
            .path()
            .expect("fixed-threshold tra-star should return a path");

        assert_eq!(
            fixed_path.points().first(),
            Some(&scenario.query.start),
            "fixed-threshold path should start at query start for '{}'",
            scenario.scenario_id
        );
        assert_eq!(
            fixed_path.points().last(),
            Some(&scenario.query.goal),
            "fixed-threshold path should end at query goal for '{}'",
            scenario.scenario_id
        );
        assert!(
            scenario.navmesh.path_is_walkable(fixed_path.points()),
            "fixed-threshold path should stay walkable for '{}'",
            scenario.scenario_id
        );

        let baseline_cost = baseline_result
            .path()
            .map(|path| path.cost())
            .expect("baseline tra-star should report path cost");
        let fixed_cost = fixed_result
            .path()
            .map(|path| path.cost())
            .expect("fixed-threshold tra-star should report path cost");
        assert!(
            fixed_cost <= baseline_cost + EPSILON,
            "fixed-threshold tra-star should preserve or improve path cost for '{}' (fixed-threshold {fixed_cost}, baseline {baseline_cost})",
            scenario.scenario_id
        );
    }
}

#[test]
fn tra_star_fixed_admission_threshold_preserves_invalid_and_no_path_semantics() {
    let pack = load_navmesh_fixture_pack().expect("navmesh fixture pack should load");
    let blocked_fixture = pack
        .fixtures
        .iter()
        .find(|fixture| matches!(fixture.oracle, NavmeshFixtureOracle::NoPath))
        .expect("fixture pack should include a no-path oracle");

    let baseline_blocked = TRAStarBuilder
        .preprocess(&blocked_fixture.navmesh)
        .expect("baseline blocked navmesh should preprocess");
    let fixed_threshold_blocked = TRAStarWaypointDatabaseFixedAdmissionThresholdBuilder
        .preprocess(&blocked_fixture.navmesh)
        .expect("fixed-threshold blocked navmesh should preprocess");

    assert_eq!(
        fixed_threshold_blocked.query(blocked_fixture.query),
        baseline_blocked.query(blocked_fixture.query)
    );
    assert_eq!(
        fixed_threshold_blocked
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
    let fixed_threshold_reachable = TRAStarWaypointDatabaseFixedAdmissionThresholdBuilder
        .preprocess(&reachable_fixture.navmesh)
        .expect("fixed-threshold reachable navmesh should preprocess");

    let invalid_start = NavmeshQuery::new(Point2::new(-1.0, -1.0), reachable_fixture.query.goal);
    assert_eq!(
        fixed_threshold_reachable.query(invalid_start),
        NavmeshQueryResult::InvalidStart
    );
    assert_eq!(
        fixed_threshold_reachable.query(invalid_start),
        baseline_reachable.query(invalid_start)
    );
    assert_eq!(
        fixed_threshold_reachable.search(invalid_start).is_err(),
        baseline_reachable.search(invalid_start).is_err()
    );

    let invalid_goal = NavmeshQuery::new(reachable_fixture.query.start, Point2::new(-1.0, -1.0));
    assert_eq!(
        fixed_threshold_reachable.query(invalid_goal),
        NavmeshQueryResult::InvalidGoal
    );
    assert_eq!(
        fixed_threshold_reachable.query(invalid_goal),
        baseline_reachable.query(invalid_goal)
    );
    assert_eq!(
        fixed_threshold_reachable.search(invalid_goal).is_err(),
        baseline_reachable.search(invalid_goal).is_err()
    );
}

#[test]
fn tra_star_fixed_admission_threshold_rejects_narrow_portals_and_admits_wider_ones() {
    let pack = load_navmesh_fixture_pack().expect("navmesh fixture pack should load");
    let narrow_fixture = pack
        .fixtures
        .iter()
        .find(|fixture| fixture.fixture_id == "starter-two-cells-straight")
        .expect("fixture pack should include the narrow two-cell fixture");
    let wide_fixture = pack
        .fixtures
        .iter()
        .find(|fixture| fixture.fixture_id == "starter-l-bend-corner")
        .expect("fixture pack should include the wider l-bend fixture");

    let fixed_threshold_narrow = TRAStarWaypointDatabaseFixedAdmissionThresholdBuilder
        .preprocess(&narrow_fixture.navmesh)
        .expect("fixed-threshold narrow navmesh should preprocess");
    let fixed_threshold_wide = TRAStarWaypointDatabaseFixedAdmissionThresholdBuilder
        .preprocess(&wide_fixture.navmesh)
        .expect("fixed-threshold wide navmesh should preprocess");

    assert!(
        fixed_threshold_narrow.admission_cost_threshold() > 2.0
            && fixed_threshold_narrow.admission_cost_threshold() < 3.0,
        "fixed admission threshold should sit between the starter fixture portal widths"
    );

    for _ in 0..8 {
        assert!(
            fixed_threshold_narrow
                .search(narrow_fixture.query)
                .expect("narrow request should be valid")
                .is_found()
        );
        assert!(
            fixed_threshold_wide
                .search(wide_fixture.query)
                .expect("test request should be valid")
                .is_found()
        );
    }

    assert_eq!(
        fixed_threshold_narrow.retained_waypoint_count(),
        0,
        "below-threshold portals should not be admitted into the retained cache"
    );
    assert!(
        fixed_threshold_wide.retained_waypoint_count() > 0,
        "above-threshold portals should be admitted into the retained cache"
    );
    assert!(
        fixed_threshold_wide.retained_waypoint_count() <= fixed_threshold_wide.eviction_capacity(),
        "retained entries should stay within configured capacity"
    );
    assert!(
        fixed_threshold_wide.retained_protected_count()
            <= fixed_threshold_wide.protected_segment_capacity(),
        "protected segment should stay within configured capacity"
    );
    assert_eq!(
        fixed_threshold_wide.retained_waypoint_count(),
        fixed_threshold_wide.retained_probation_count()
            + fixed_threshold_wide.retained_protected_count(),
        "total retained entries should equal probation plus protected segments"
    );
}
