//! Fixture-free direct grid-owner smoke and weighted-cost contract checks.

use condor_grid::{AStar, Grid, Pathfinder, Point, SearchRequest};

#[path = "grid_core/weighted_costs.rs"]
mod weighted_costs;

#[test]
fn astar_returns_a_direct_grid_result() {
    let grid = Grid::new(3, 3).expect("small grid is valid");
    let result = AStar
        .search(
            &grid,
            SearchRequest::new(Point::new(0, 0), Point::new(2, 2)),
        )
        .expect("open endpoints are valid");

    assert!(result.is_found());
    assert_eq!(result.path().map(|path| path.cost()), Some(4));
}

#[test]
fn a_gate_can_change_the_rank_of_a_still_valid_detour() {
    use condor_grid::{Cell, DetourRank, TwoStepDetours};

    let mut grid = Grid::new(3, 3).unwrap();
    let (start, goal) = (Point::new(0, 1), Point::new(2, 1));
    let before = TwoStepDetours::build(&grid, start, goal, None)
        .unwrap()
        .unwrap();
    let crossing = before.select(1).unwrap().unwrap();
    // The upper route RURD disappears, moving RDRU to the front.
    grid.set_cell(Point::new(1, 0), Cell::Blocked).unwrap();
    let after = TwoStepDetours::build(&grid, start, goal, None)
        .unwrap()
        .unwrap();
    assert_eq!(after.rank(crossing.steps()), DetourRank::At(0));
    assert_eq!(after.select(0).unwrap(), Some(crossing));
}
