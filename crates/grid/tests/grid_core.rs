//! Fixture-free direct grid-owner smoke and weighted-cost contract checks.

use condor_grid::{
    AStar, AllOptimalPaths, Grid, GridSearchError, OptimalPathCount, Pathfinder, Point,
    SearchBudget, SearchRequest, ShortestPathCount,
};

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
fn cheapest_walks_follow_backward_ties_and_stop_before_pricier_routes() {
    let mut grid = Grid::try_from_rows(["935", "..."]).unwrap();
    let [start, bridge, goal] = [0, 1, 2].map(|x| Point::new(x, 0));
    let [a, b, c] = [0, 1, 2].map(|x| Point::new(x, 1));
    let trip = SearchRequest::new(start, goal);
    let total = ShortestPathCount.count(&grid, trip).unwrap();
    assert_eq!(total.path(), Some(&OptimalPathCount { cost: 8, paths: 2 }));
    let all = AllOptimalPaths {
        max_paths: usize::MAX,
    };
    let result = all.enumerate(&grid, trip).unwrap();
    let walks = result.path().unwrap();
    assert_eq!(walks.len(), 2);
    assert_eq!(walks[0].steps(), [start, a, b, c, goal]);
    assert_eq!(walks[1].steps(), [start, bridge, goal]);
    assert!(walks.iter().all(|path| path.cost() == 8));
    let first = AllOptimalPaths { max_paths: 1 }
        .enumerate(&grid, trip)
        .unwrap();
    assert_eq!(first.path().unwrap(), &walks[..1]);

    grid.set_traversal_cost(bridge, 4).unwrap();
    let revised = all.enumerate(&grid, trip).unwrap();
    assert_eq!(revised, first);
    assert_eq!(
        ShortestPathCount
            .count(&grid, trip)
            .unwrap()
            .path()
            .unwrap()
            .paths,
        1
    );
}

#[test]
fn cheapest_walks_validate_before_cap_and_stationary_shortcuts() {
    let grid = Grid::try_from_rows([".#"]).unwrap();
    let start = Point::new(0, 0);
    let blocked = Point::new(1, 0);
    let zero = AllOptimalPaths { max_paths: 0 };
    assert_eq!(
        zero.enumerate(&grid, SearchRequest::new(start, blocked)),
        Err(GridSearchError::InvalidGoal { point: blocked })
    );
    let stay = SearchRequest::new(start, start).with_budget(SearchBudget::max_expansions(0));
    let empty = zero.enumerate(&grid, stay).unwrap();
    assert!(!empty.is_found());
    assert_eq!(empty.visited_nodes(), 0);
    let one = AllOptimalPaths::default().enumerate(&grid, stay).unwrap();
    assert_eq!(one.visited_nodes(), 1);
    assert_eq!(one.path().unwrap()[0].steps(), [start]);
    assert_eq!(
        ShortestPathCount.count(&grid, stay).unwrap().path(),
        Some(&OptimalPathCount { cost: 0, paths: 1 })
    );
}

#[test]
fn cheapest_walks_charge_settlements_through_the_goal_only() {
    use condor_grid::BudgetExhausted;

    let grid = Grid::new(3, 3).unwrap();
    // From the center, top and left settle before right, then bottom.
    let trip = SearchRequest::new(Point::new(1, 1), Point::new(2, 1));
    let listing = AllOptimalPaths::default();
    let exact = trip.with_budget(SearchBudget::max_expansions(4));
    assert_eq!(
        ShortestPathCount
            .count(&grid, exact)
            .unwrap()
            .visited_nodes(),
        4
    );
    assert_eq!(listing.enumerate(&grid, exact).unwrap().visited_nodes(), 4);
    for limit in [0, 3] {
        let capped = trip.with_budget(SearchBudget::max_expansions(limit));
        let error = GridSearchError::BudgetExhausted(BudgetExhausted::Expansions {
            limit,
            expansions: limit.max(1),
        });
        assert_eq!(ShortestPathCount.count(&grid, capped), Err(error));
        assert_eq!(listing.enumerate(&grid, capped), Err(error));
    }
}

#[test]
fn cheapest_walks_distinguish_maximum_price_from_overflow() {
    let mut grid = Grid::new(3, 1).unwrap();
    let trip = SearchRequest::new(Point::new(0, 0), Point::new(2, 0));
    let listing = AllOptimalPaths::default();
    grid.set_traversal_cost(trip.goal, usize::MAX - 1).unwrap();
    assert_eq!(
        ShortestPathCount.count(&grid, trip).unwrap().path(),
        Some(&OptimalPathCount {
            cost: usize::MAX,
            paths: 1
        })
    );
    assert_eq!(
        listing.enumerate(&grid, trip).unwrap().path().unwrap()[0].cost(),
        usize::MAX
    );
    grid.set_traversal_cost(trip.goal, usize::MAX).unwrap();
    assert!(!ShortestPathCount.count(&grid, trip).unwrap().is_found());
    assert!(!listing.enumerate(&grid, trip).unwrap().is_found());
}

#[test]
fn cheapest_walk_count_saturates_without_materializing_the_room() {
    let grid = Grid::new(35, 35).unwrap();
    let trip = SearchRequest::new(Point::new(0, 0), Point::new(34, 34));
    // 68 choose 34 exceeds u64::MAX.
    assert_eq!(
        ShortestPathCount.count(&grid, trip).unwrap().path(),
        Some(&OptimalPathCount {
            cost: 68,
            paths: u64::MAX
        })
    );
    let preview = AllOptimalPaths { max_paths: 2 }
        .enumerate(&grid, trip)
        .unwrap();
    let paths = preview.path().unwrap();
    assert_eq!(paths.len(), 2);
    assert_ne!(paths[0], paths[1]);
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
