use super::TerrainSkeleton;
use crate::{Cell, Grid, GridSearchError, Point};

fn assert_route(plan: &TerrainSkeleton<'_>, steps: &[Point], cost: usize) {
    let path = plan
        .query(steps[0], *steps.last().unwrap())
        .unwrap()
        .unwrap();
    assert_eq!(path.steps(), steps);
    assert_eq!(path.cost(), cost);
}

#[test]
fn repeated_rows_keep_the_ordered_turns_and_charge_only_entered_cells() {
    let grid = Grid::try_from_rows([
        "999999999",
        ".........",
        "666666666",
        "666666666",
        "666666666",
    ])
    .unwrap();
    let plan = TerrainSkeleton::new(&grid);
    // Turn into the expensive field on the goal column, not at a field corner.
    let mut steps = [
        (0, 0),
        (0, 1),
        (1, 1),
        (2, 1),
        (3, 1),
        (4, 1),
        (4, 2),
        (4, 3),
    ]
    .map(Point::from);
    assert_route(&plan, &steps, 17);
    steps.reverse();
    assert_route(&plan, &steps, 20);
}

#[test]
fn unit_steps_keep_astar_ties_even_when_the_first_descent_stalls() {
    let grid = Grid::try_from_rows(["....", "9...", "...."]).unwrap();
    let plan = TerrainSkeleton::new(&grid);
    // Going up, take the first possible turn. Coming back, A* tries the
    // top-left corner first but leaves it behind rather than pay nine.
    let up = [(0, 2), (1, 2), (1, 1), (1, 0), (2, 0), (3, 0)];
    let down = [(3, 0), (2, 0), (1, 0), (1, 1), (1, 2), (0, 2)];
    assert_route(&plan, &up.map(Point::from), 5);
    assert_route(&plan, &down.map(Point::from), 5);
}

#[test]
fn short_trip_keeps_the_direct_tie_then_escapes_to_the_upper_rim() {
    let mut grid = Grid::new(81, 64).unwrap();
    for y in 29..=35 {
        if y != 32 {
            grid.set_cell(Point::new(40, y), Cell::Blocked).unwrap();
        }
    }
    let gate = Point::new(40, 32);
    let direct = (38..=42).map(|x| Point::new(x, 32)).collect::<Vec<_>>();
    let detour = [
        (38, 32),
        (39, 32),
        (39, 31),
        (39, 30),
        (39, 29),
        (39, 28),
        (40, 28),
        (41, 28),
        (42, 28),
        (42, 29),
        (42, 30),
        (42, 31),
        (42, 32),
    ]
    .map(Point::from);
    // At nine both routes cost twelve. One more forces a choice between two
    // equal detours four rows outside the endpoints' rectangle.
    for (toll, expected) in [(9, direct.as_slice()), (10, detour.as_slice())] {
        grid.set_traversal_cost(gate, toll).unwrap();
        assert_route(&TerrainSkeleton::new(&grid), expected, 12);
    }
}

#[test]
fn rebuilding_after_closure_and_reopening_respects_reachability_and_tolls() {
    let mut grid = Grid::new(65, 3).unwrap();
    let (start, gate, goal) = (Point::new(0, 1), Point::new(32, 1), Point::new(64, 1));
    grid.set_traversal_cost(gate, 7).unwrap();
    for y in 0..3 {
        grid.set_cell(Point::new(32, y), Cell::Blocked).unwrap();
    }
    grid.index_reachability();
    let closed = TerrainSkeleton::new(&grid);
    assert_eq!(closed.query(start, goal), Ok(None));
    assert_eq!(
        closed.query(gate, Point::new(65, 1)),
        Err(GridSearchError::InvalidStart { point: gate })
    );
    assert_eq!(
        closed.query(start, gate),
        Err(GridSearchError::InvalidGoal { point: gate })
    );

    grid.set_cell(gate, Cell::Open).unwrap();
    grid.index_reachability();
    let steps: Vec<_> = (0..=64).map(|x| Point::new(x, 1)).collect();
    assert_route(&TerrainSkeleton::new(&grid), &steps, 70);
    for toll in [31, 32, 1] {
        grid.set_traversal_cost(gate, toll).unwrap();
        assert_route(&TerrainSkeleton::new(&grid), &steps, 63 + toll);
    }
}

#[test]
fn exact_maximum_is_a_route_and_one_more_is_a_miss() {
    let mut grid = Grid::new(6, 1).unwrap();
    let steps: Vec<_> = (0..6).map(|x| Point::new(x, 0)).collect();
    let (start, goal) = (steps[0], steps[5]);
    grid.set_traversal_cost(start, usize::MAX - 3).unwrap();
    grid.set_traversal_cost(goal, usize::MAX - 4).unwrap();
    let plan = TerrainSkeleton::new(&grid);
    assert_route(&plan, &steps, usize::MAX);
    assert_eq!(plan.query(goal, start), Ok(None));
    assert_route(&plan, &[start], 0);
}
