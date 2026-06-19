use std::collections::VecDeque;

use condor::navmesh::{NavmeshFixtureOracle, load_navmesh_fixture_pack};
use condor::{
    Navmesh, NavmeshCell, NavmeshQuery, NavmeshQueryResult, Point2, PreparedNavmesh,
    PreparedNavmeshBuilder, StaticPreparedNavmeshBuilder,
};

#[test]
fn prepared_navmesh_builder_rejects_invalid_navmesh() {
    let error = StaticPreparedNavmeshBuilder
        .preprocess(&Navmesh::new(
            vec![NavmeshCell::new(
                "degenerate",
                vec![Point2::new(0.0, 0.0), Point2::new(1.0, 0.0)],
            )],
            Vec::new(),
        ))
        .expect_err("preparing an invalid navmesh should fail");

    assert_eq!(
        error.message(),
        "navmesh cell 'degenerate' must have at least three vertices"
    );
}

#[test]
fn prepared_navmesh_matches_raw_locator_and_query_semantics() {
    let pack = load_navmesh_fixture_pack().expect("navmesh fixture pack should load");
    let builder = StaticPreparedNavmeshBuilder;

    for fixture in &pack.fixtures {
        let prepared = builder
            .preprocess(&fixture.navmesh)
            .expect("fixture navmesh should prepare cleanly");

        assert_eq!(
            prepared.locate_point(fixture.query.start),
            fixture.navmesh.locate_point(fixture.query.start),
            "prepared locator should match the raw navmesh at the fixture start"
        );
        assert_eq!(
            prepared.locate_cells(fixture.query.goal),
            fixture.navmesh.locate_cells(fixture.query.goal),
            "prepared locator should match the raw navmesh at the fixture goal"
        );

        assert_same_query_result(
            fixture.navmesh.query(fixture.query),
            prepared.query(fixture.query),
            "fixture",
        );
    }

    let reachable_fixture = pack
        .fixtures
        .iter()
        .find(|fixture| matches!(fixture.oracle, NavmeshFixtureOracle::ExactPath { .. }))
        .expect("fixture pack should include a reachable oracle");
    let prepared = builder
        .preprocess(&reachable_fixture.navmesh)
        .expect("reachable fixture should prepare cleanly");

    let invalid_start = NavmeshQuery::new(Point2::new(-1.0, -1.0), reachable_fixture.query.goal);
    assert_same_query_result(
        reachable_fixture.navmesh.query(invalid_start),
        prepared.query(invalid_start),
        "invalid-start",
    );

    let invalid_goal = NavmeshQuery::new(reachable_fixture.query.start, Point2::new(-1.0, -1.0));
    assert_same_query_result(
        reachable_fixture.navmesh.query(invalid_goal),
        prepared.query(invalid_goal),
        "invalid-goal",
    );
}

#[test]
fn prepared_navmesh_reuses_neighbor_portal_and_corridor_substrate() {
    let pack = load_navmesh_fixture_pack().expect("navmesh fixture pack should load");
    let fixture = pack
        .fixtures
        .iter()
        .find(|fixture| matches!(fixture.oracle, NavmeshFixtureOracle::ExactPath { .. }))
        .expect("fixture pack should include a reachable oracle");
    let prepared = StaticPreparedNavmeshBuilder
        .preprocess(&fixture.navmesh)
        .expect("fixture navmesh should prepare cleanly");

    for cell_index in 0..fixture.navmesh.cells().len() {
        let expected_neighbors = fixture.navmesh.neighbors(cell_index);
        let prepared_neighbors = prepared
            .neighbors(cell_index)
            .expect("prepared navmesh should cache every cell's neighbors");
        assert_eq!(
            prepared_neighbors,
            expected_neighbors.as_slice(),
            "prepared neighbors should match the raw navmesh for cell {cell_index}"
        );

        let expected_portals = fixture
            .navmesh
            .portals_from(cell_index)
            .into_iter()
            .copied()
            .collect::<Vec<_>>();
        let prepared_portals = prepared
            .portals_from(cell_index)
            .expect("prepared navmesh should cache every cell's portals");
        assert_eq!(
            prepared_portals,
            expected_portals.as_slice(),
            "prepared portals should match the raw navmesh for cell {cell_index}"
        );
    }

    let start_cell = prepared
        .locate_point(fixture.query.start)
        .expect("reachable fixture start should be inside the navmesh");
    let goal_cell = prepared
        .locate_point(fixture.query.goal)
        .expect("reachable fixture goal should be inside the navmesh");
    assert!(
        prepared.cells_connected(start_cell, goal_cell),
        "prepared connectivity should agree with the reachable fixture"
    );

    let corridor_cells = shortest_cell_chain(&prepared, start_cell, goal_cell)
        .expect("reachable fixture should have a cell chain");
    let direct_corridor = condor::navmesh::corridor::NavmeshCorridor::from_cells(
        &fixture.navmesh,
        fixture.query.start,
        fixture.query.goal,
        &corridor_cells,
    )
    .expect("raw navmesh should materialize a corridor");
    let prepared_corridor = prepared
        .materialize_corridor(fixture.query.start, fixture.query.goal, &corridor_cells)
        .expect("prepared navmesh should reuse corridor materialization");
    assert_eq!(prepared_corridor, direct_corridor);

    for window in corridor_cells.windows(2) {
        let left = window[0];
        let right = window[1];
        assert_eq!(
            prepared.portal_between(left, right),
            direct_corridor.portals.iter().copied().find(|portal| {
                (portal.left_cell == left && portal.right_cell == right)
                    || (portal.left_cell == right && portal.right_cell == left)
            }),
            "prepared portal lookup should agree with the direct corridor between {left} and {right}"
        );
    }
}

fn assert_same_query_result(expected: NavmeshQueryResult, actual: NavmeshQueryResult, label: &str) {
    match (expected, actual) {
        (NavmeshQueryResult::InvalidStart, NavmeshQueryResult::InvalidStart)
        | (NavmeshQueryResult::InvalidGoal, NavmeshQueryResult::InvalidGoal) => {}
        (
            NavmeshQueryResult::Connected {
                start_cell: expected_start,
                goal_cell: expected_goal,
            },
            NavmeshQueryResult::Connected {
                start_cell: actual_start,
                goal_cell: actual_goal,
            },
        )
        | (
            NavmeshQueryResult::NoPath {
                start_cell: expected_start,
                goal_cell: expected_goal,
            },
            NavmeshQueryResult::NoPath {
                start_cell: actual_start,
                goal_cell: actual_goal,
            },
        ) => {
            assert_eq!(
                (actual_start, actual_goal),
                (expected_start, expected_goal),
                "query cell resolution mismatch for '{label}'"
            );
        }
        (expected, actual) => {
            panic!("query result mismatch for '{label}': expected {expected:?}, got {actual:?}");
        }
    }
}

fn shortest_cell_chain(
    prepared: &impl PreparedNavmesh,
    start_cell: usize,
    goal_cell: usize,
) -> Option<Vec<usize>> {
    let cell_count = prepared.navmesh().cells().len();
    if start_cell >= cell_count || goal_cell >= cell_count {
        return None;
    }

    let mut parents = vec![None; cell_count];
    let mut seen = vec![false; cell_count];
    let mut frontier = VecDeque::from([start_cell]);
    seen[start_cell] = true;

    while let Some(cell_index) = frontier.pop_front() {
        if cell_index == goal_cell {
            let mut chain = vec![goal_cell];
            let mut cursor = goal_cell;

            while cursor != start_cell {
                cursor = parents[cursor]?;
                chain.push(cursor);
            }

            chain.reverse();
            return Some(chain);
        }

        for &neighbor in prepared.neighbors(cell_index)? {
            if seen[neighbor] {
                continue;
            }

            seen[neighbor] = true;
            parents[neighbor] = Some(cell_index);
            frontier.push_back(neighbor);
        }
    }

    None
}
