use condor::navmesh::{
    NavmeshFixture, NavmeshFixtureOracle, NavmeshFixturePack, load_navmesh_fixture_pack,
};
use condor::{Navmesh, NavmeshCell, NavmeshPortal, NavmeshQuery, NavmeshQueryResult, Point2};

fn fixture<'a>(pack: &'a NavmeshFixturePack, fixture_id: &str) -> &'a NavmeshFixture {
    pack.fixtures
        .iter()
        .find(|fixture| fixture.fixture_id == fixture_id)
        .unwrap_or_else(|| panic!("missing navmesh fixture {fixture_id}"))
}

#[test]
fn navmesh_fixture_pack_matches_declared_expectations() {
    let pack = load_navmesh_fixture_pack().expect("navmesh fixture pack should load");

    assert_eq!(pack.pack_id, "navmesh-pack-v0-alpha");
    assert_eq!(pack.format_version, 1);
    assert_eq!(pack.fixtures.len(), 3);

    for fixture in &pack.fixtures {
        fixture
            .navmesh
            .validate()
            .unwrap_or_else(|error| panic!("{} should validate: {error}", fixture.fixture_id));

        let result = fixture.navmesh.query(fixture.query);
        match &fixture.oracle {
            NavmeshFixtureOracle::ExactPath { .. } => {
                assert!(
                    matches!(result, NavmeshQueryResult::Connected { .. }),
                    "{} should be connected",
                    fixture.fixture_id
                );
            }
            NavmeshFixtureOracle::NoPath => {
                assert!(
                    matches!(result, NavmeshQueryResult::NoPath { .. }),
                    "{} should be disconnected",
                    fixture.fixture_id
                );
            }
        }
    }
}

#[test]
fn navmesh_point_location_and_adjacency_are_deterministic_on_starter_pack() {
    let pack = load_navmesh_fixture_pack().expect("navmesh fixture pack should load");
    let two_cells = fixture(&pack, "starter-two-cells-straight");
    let three_cells = fixture(&pack, "starter-l-bend-corner");

    assert_eq!(
        two_cells.navmesh.locate_point(Point2::new(1.0, 1.0)),
        Some(0)
    );
    assert_eq!(
        two_cells.navmesh.locate_point(Point2::new(9.0, 1.0)),
        Some(1)
    );
    assert_eq!(
        two_cells.navmesh.locate_point(Point2::new(5.0, 2.0)),
        Some(0)
    );
    assert_eq!(two_cells.navmesh.neighbors(0), vec![1]);
    assert_eq!(two_cells.navmesh.neighbors(1), vec![0]);

    assert_eq!(
        three_cells.navmesh.locate_point(Point2::new(6.0, 2.0)),
        Some(1)
    );
    assert_eq!(three_cells.navmesh.neighbors(1), vec![0, 2]);
}

#[test]
fn navmesh_queries_report_invalid_and_no_path_outcomes() {
    let pack = load_navmesh_fixture_pack().expect("navmesh fixture pack should load");
    let disconnected = fixture(&pack, "starter-disconnected-islands");

    assert_eq!(
        disconnected.navmesh.query(NavmeshQuery::new(
            Point2::new(-1.0, 1.0),
            Point2::new(1.0, 1.0)
        )),
        NavmeshQueryResult::InvalidStart
    );
    assert_eq!(
        disconnected.navmesh.query(NavmeshQuery::new(
            Point2::new(1.0, 1.0),
            Point2::new(12.0, 1.0)
        )),
        NavmeshQueryResult::InvalidGoal
    );
    assert_eq!(
        disconnected.navmesh.query(disconnected.query),
        NavmeshQueryResult::NoPath {
            start_cell: 0,
            goal_cell: 1,
        }
    );
}

#[test]
fn navmesh_rejects_invalid_portal_geometry() {
    let navmesh = Navmesh::new(
        vec![
            NavmeshCell::new(
                "left",
                vec![
                    Point2::new(0.0, 0.0),
                    Point2::new(5.0, 0.0),
                    Point2::new(5.0, 4.0),
                    Point2::new(0.0, 4.0),
                ],
            ),
            NavmeshCell::new(
                "right",
                vec![
                    Point2::new(5.0, 0.0),
                    Point2::new(10.0, 0.0),
                    Point2::new(10.0, 4.0),
                    Point2::new(5.0, 4.0),
                ],
            ),
        ],
        vec![NavmeshPortal {
            left_cell: 0,
            right_cell: 1,
            start: Point2::new(5.0, 1.0),
            end: Point2::new(6.0, 3.0),
        }],
    );

    let error = navmesh
        .validate()
        .expect_err("invalid portal geometry should fail");
    assert!(error.to_string().contains("must lie on the boundary"));
}

#[test]
fn query_does_not_panic_on_out_of_bounds_portal_indices() {
    use std::panic::{AssertUnwindSafe, catch_unwind};

    // A navmesh built via `Navmesh::new` without `validate()` whose portal
    // references a missing cell index must not panic during connectivity BFS.
    let navmesh = Navmesh::new(
        vec![
            NavmeshCell::new(
                "left",
                vec![
                    Point2::new(0.0, 0.0),
                    Point2::new(5.0, 0.0),
                    Point2::new(5.0, 4.0),
                    Point2::new(0.0, 4.0),
                ],
            ),
            NavmeshCell::new(
                "right",
                vec![
                    Point2::new(5.0, 0.0),
                    Point2::new(10.0, 0.0),
                    Point2::new(10.0, 4.0),
                    Point2::new(5.0, 4.0),
                ],
            ),
        ],
        vec![NavmeshPortal {
            left_cell: 0,
            right_cell: 99,
            start: Point2::new(5.0, 0.0),
            end: Point2::new(5.0, 4.0),
        }],
    );

    let result = catch_unwind(AssertUnwindSafe(|| {
        navmesh.query(NavmeshQuery::new(
            Point2::new(1.0, 1.0),
            Point2::new(9.0, 1.0),
        ))
    }))
    .expect("query must not panic on out-of-bounds portal indices");

    assert!(matches!(result, NavmeshQueryResult::NoPath { .. }));
}

#[test]
fn query_routes_through_overlapping_cell_that_connects_to_goal() {
    // Cells 0 and 1 occupy the same [0,2]x[0,2] region (overlap). Only cell 1
    // has a portal to goal cell 2. A query starting in the overlap must report
    // Connected by routing through cell 1, not NoPath from arbitrarily picking
    // cell 0.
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

    let result = navmesh.query(NavmeshQuery::new(
        Point2::new(1.0, 1.0),
        Point2::new(3.0, 1.0),
    ));
    assert_eq!(
        result,
        NavmeshQueryResult::Connected {
            start_cell: 1,
            goal_cell: 2,
        },
        "query should report the connected overlap cell pair"
    );
}

#[test]
fn path_is_walkable_accepts_zero_length_wait_step() {
    // A path with duplicate consecutive vertices is a zero-length wait step;
    // since segment_is_walkable(p, p) is true for a covered point,
    // path_is_walkable([p, p]) must be true (matching grid semantics).
    let navmesh = Navmesh::new(
        vec![NavmeshCell::new(
            "cell",
            vec![
                Point2::new(0.0, 0.0),
                Point2::new(4.0, 0.0),
                Point2::new(4.0, 4.0),
                Point2::new(0.0, 4.0),
            ],
        )],
        Vec::new(),
    );
    navmesh.validate().expect("single cell navmesh is valid");

    let point = Point2::new(2.0, 2.0);
    assert!(navmesh.segment_is_walkable(point, point));
    assert!(navmesh.path_is_walkable(&[point, point]));
    // A longer path containing a wait step is also walkable.
    assert!(navmesh.path_is_walkable(&[Point2::new(1.0, 1.0), point, point, Point2::new(3.0, 3.0)]));
}
