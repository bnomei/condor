use condor::navmesh::{
    NavmeshFixtureOracle, load_navmesh_benchmark_pack, load_navmesh_fixture_pack,
};
use condor::{
    ChannelSearch, Navmesh, NavmeshCell, NavmeshPathfinder, NavmeshPortal, NavmeshQuery,
    NavmeshSearchError, Point2, Polyanya, PreparedNavmeshBuilder, TAStar, TRAStarBuilder,
};

const EPSILON: f64 = 1e-9;

#[test]
fn channel_search_matches_current_navmesh_scenarios() {
    let pack = load_navmesh_benchmark_pack().expect("navmesh benchmark pack should load");

    for scenario in &pack.scenarios {
        let result = ChannelSearch
            .search(&scenario.navmesh, scenario.query)
            .expect("test request should be valid");
        assert!(
            result.is_found(),
            "channel-search should find scenario '{}'",
            scenario.scenario_id
        );

        let path = result.path().expect("channel-search should return a path");
        assert_eq!(
            path.points().first(),
            Some(&scenario.query.start),
            "channel-search path should start at the query start for '{}'",
            scenario.scenario_id
        );
        assert_eq!(
            path.points().last(),
            Some(&scenario.query.goal),
            "channel-search path should end at the query goal for '{}'",
            scenario.scenario_id
        );
        assert!(
            scenario.navmesh.path_is_walkable(path.points()),
            "channel-search path should stay inside the navmesh for '{}'",
            scenario.scenario_id
        );

        let polyanya_cost = Polyanya
            .search(&scenario.navmesh, scenario.query)
            .expect("test request should be valid")
            .path()
            .map(|path| path.cost())
            .expect("polyanya should keep producing the exact reference path");
        let channel_cost = result
            .path()
            .map(|path| path.cost())
            .expect("channel-search should report a path cost");
        assert!(
            channel_cost + EPSILON >= polyanya_cost,
            "channel-search should not beat the exact reference cost for '{}'",
            scenario.scenario_id
        );
    }
}

#[test]
fn channel_search_reports_no_path_for_invalid_and_disconnected_queries() {
    let pack = load_navmesh_fixture_pack().expect("navmesh fixture pack should load");
    let blocked_fixture = pack
        .fixtures
        .iter()
        .find(|fixture| matches!(fixture.oracle, NavmeshFixtureOracle::NoPath))
        .expect("fixture pack should include a no-path oracle");

    let blocked = ChannelSearch
        .search(&blocked_fixture.navmesh, blocked_fixture.query)
        .expect("test request should be valid");
    assert!(
        !blocked.is_found(),
        "channel-search should not return a path for disconnected fixtures"
    );

    let reachable_fixture = pack
        .fixtures
        .iter()
        .find(|fixture| matches!(fixture.oracle, NavmeshFixtureOracle::ExactPath { .. }))
        .expect("fixture pack should include an exact oracle");
    let invalid = ChannelSearch.search(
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

#[test]
fn channel_and_ta_search_ignore_out_of_bounds_portal_neighbors() {
    let navmesh = Navmesh::new(
        vec![
            NavmeshCell::new(
                "left",
                vec![
                    Point2::new(0.0, 0.0),
                    Point2::new(2.0, 0.0),
                    Point2::new(2.0, 2.0),
                    Point2::new(0.0, 2.0),
                ],
            ),
            NavmeshCell::new(
                "right",
                vec![
                    Point2::new(2.0, 0.0),
                    Point2::new(4.0, 0.0),
                    Point2::new(4.0, 2.0),
                    Point2::new(2.0, 2.0),
                ],
            ),
        ],
        vec![
            NavmeshPortal {
                left_cell: 0,
                right_cell: 1,
                start: Point2::new(2.0, 0.0),
                end: Point2::new(2.0, 2.0),
            },
            NavmeshPortal {
                left_cell: 0,
                right_cell: 99,
                start: Point2::new(2.0, 0.0),
                end: Point2::new(2.0, 2.0),
            },
        ],
    );
    let query = NavmeshQuery::new(Point2::new(1.0, 1.0), Point2::new(3.0, 1.0));

    let channel = std::panic::catch_unwind(|| ChannelSearch.search(&navmesh, query))
        .expect("channel-search must not panic on malformed portal neighbor")
        .expect("test request should be valid");
    assert!(channel.is_found());

    let ta = std::panic::catch_unwind(|| TAStar.search(&navmesh, query))
        .expect("ta-star must not panic on malformed portal neighbor")
        .expect("test request should be valid");
    assert!(ta.is_found());
}

#[test]
fn navmesh_pathfinders_use_connected_overlap_cells_from_query() {
    let navmesh = Navmesh::new(
        vec![
            NavmeshCell::new(
                "overlap-a",
                vec![
                    Point2::new(0.0, 0.0),
                    Point2::new(2.0, 0.0),
                    Point2::new(2.0, 2.0),
                    Point2::new(0.0, 2.0),
                ],
            ),
            NavmeshCell::new(
                "overlap-b",
                vec![
                    Point2::new(0.0, 0.0),
                    Point2::new(2.0, 0.0),
                    Point2::new(2.0, 2.0),
                    Point2::new(0.0, 2.0),
                ],
            ),
            NavmeshCell::new(
                "goal-c",
                vec![
                    Point2::new(2.0, 0.0),
                    Point2::new(4.0, 0.0),
                    Point2::new(4.0, 2.0),
                    Point2::new(2.0, 2.0),
                ],
            ),
        ],
        vec![NavmeshPortal {
            left_cell: 1,
            right_cell: 2,
            start: Point2::new(2.0, 0.0),
            end: Point2::new(2.0, 2.0),
        }],
    );
    navmesh.validate().expect("overlapping cells are permitted");
    let query = NavmeshQuery::new(Point2::new(1.0, 1.0), Point2::new(3.0, 1.0));

    assert!(
        ChannelSearch
            .search(&navmesh, query)
            .expect("test request should be valid")
            .is_found()
    );
    assert!(
        TAStar
            .search(&navmesh, query)
            .expect("test request should be valid")
            .is_found()
    );

    let prepared = TRAStarBuilder
        .preprocess(&navmesh)
        .expect("overlapping navmesh should prepare");
    assert!(
        prepared
            .search(query)
            .expect("test request should be valid")
            .is_found()
    );
}
