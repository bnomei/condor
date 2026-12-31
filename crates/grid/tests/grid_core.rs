//! Integration checks for route costs, ties, search limits and edits on small grids.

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
fn one_toll_can_remove_an_exact_fare_without_changing_the_cheapest_three_counts() {
    use condor_grid::{FareCount::Exact, FareLimits, FareMenu};

    let mut grid = Grid::try_from_rows(["112", "212", "231"]).unwrap();
    let limits = FareLimits {
        scratch_bytes: 1 << 20,
        work: 100_000,
    };
    let count = |grid: &Grid| {
        FareMenu::count(grid, Point::new(0, 0), Point::new(2, 2), 3, limits)
            .unwrap()
            .unwrap()
    };
    let before = count(&grid);
    assert_eq!(before.cheapest, 5);
    assert_eq!(before.routes, [1, 3, 1, 1, 1, 2, 1, 0, 0].map(Exact));

    grid.set_traversal_cost(Point::new(0, 2), 3).unwrap();
    let after = count(&grid);
    assert_eq!(after.cheapest, 5);
    assert_eq!(after.routes, [1, 3, 1, 0, 2, 1, 1, 1, 0].map(Exact));
}

#[test]
fn clearance_covers_both_shortest_orders_but_excludes_a_longer_detour() {
    use condor_grid::BookingBlock::{Cell, Step};
    use condor_grid::{Booking, RouteEdit, RouteEditLimits};

    let grid = Grid::new(4, 3).unwrap();
    let at = |i| grid.point_from_index(i);
    let before = [0, 4, 8, 9, 10, 11].map(at); // DDRRR
    let after = [0, 1, 2, 6, 10, 11].map(at); // RRDDR
    let limits = RouteEditLimits {
        ranks: 6,
        edits: 4,
        bookings: 3,
    };
    let pair = RouteEdit::prepare(&grid, &before, &after, limits).unwrap();
    let book = |ticket, block| Booking {
        ticket,
        tick: 2,
        block,
    };
    // Both shortest orders must use 5 -> 6. A longer script can also
    // visit RRRDD, using 2 -> 3, before returning to RRDDR.
    let plan = pair
        .clearance(&[
            book(8, Step(at(5), at(6))),
            book(3, Step(at(2), at(3))),
            book(2, Cell(at(5))),
        ])
        .unwrap();
    assert_eq!(plan.edits, 4);
    assert!(plan.original.is_empty() && plan.replacement.is_empty());
    assert_eq!(plan.required, [2, 8]);

    // Neither record from this new ticket appears on both walks, but its ID does.
    let next = pair
        .clearance(&[book(3, Cell(at(8))), book(3, Cell(at(2)))])
        .unwrap();
    assert_eq!(next.original, [3]);
    assert_eq!(next.replacement, [3]);
    assert_eq!(next.required, [3]);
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

#[test]
fn turn_budget_counts_seed_and_goal_and_rebuilds_after_reopening() {
    use condor_grid::{Cell, TurnBudget, TurnBudgetError};

    let mut grid = Grid::try_from_rows(["19#1"]).unwrap();
    let [start, goal, wall, island] = [0, 1, 2, 3].map(|x| Point::new(x, 0));
    for (end, cap) in [(start, 0), (goal, 1)] {
        assert_eq!(
            TurnBudget::build(&grid, start, end, cap).unwrap_err(),
            TurnBudgetError::LabelLimit
        );
    }
    let menu = TurnBudget::build(&grid, start, goal, 2).unwrap();
    let bought = menu.route(usize::MAX).unwrap().unwrap();
    assert_eq!(bought.cost(), 9);
    let empty = TurnBudget::build(&grid, start, island, 2).unwrap();
    assert_eq!(empty.breakpoints().next(), None);
    assert_eq!(empty.route(usize::MAX), Ok(None));

    grid.set_cell(wall, Cell::Open).unwrap();
    let crossing = TurnBudget::build(&grid, start, island, 4).unwrap();
    assert!(crossing.breakpoints().eq([(11, 0)]));
    assert_eq!(bought.steps(), [start, goal]);
}

#[test]
fn backup_routes_validate_the_first_bad_offset_even_without_a_crossing() {
    use condor_grid::{BackupRoutes, BackupRoutesError};

    let grid = Grid::try_from_rows(["..#."]).unwrap();
    let [start, gate, wall, goal, outside] = [0, 1, 2, 3, 4].map(|x| Point::new(x, 0));
    for result in [
        BackupRoutes::find(&grid, wall, outside, &[wall]),
        BackupRoutes::find_capped(&grid, wall, outside, &[wall], 0, 0),
    ] {
        assert_eq!(
            result,
            Err(BackupRoutesError::Endpoint(GridSearchError::InvalidStart {
                point: wall
            }))
        );
    }
    for (point, error) in [
        (outside, BackupRoutesError::InvalidDoor(1)),
        (goal, BackupRoutesError::EndpointDoor(1)),
        (wall, BackupRoutesError::UnavailableDoor(1)),
        (gate, BackupRoutesError::DuplicateDoor(1)),
    ] {
        let doors = [gate, point, start];
        assert_eq!(
            BackupRoutes::find(&grid, start, goal, &doors).unwrap_err(),
            error
        );
        assert_eq!(
            BackupRoutes::find_capped(&grid, start, goal, &doors, 0, 0).unwrap_err(),
            error
        );
    }
    assert_eq!(BackupRoutes::find(&grid, start, goal, &[gate]), Ok(None));
    assert_eq!(
        BackupRoutes::find_capped(&grid, start, goal, &[gate], u128::MAX, 1),
        Ok(None)
    );
    assert_eq!(
        BackupRoutes::find_capped(&grid, start, start, &[gate], 0, 0),
        Err(BackupRoutesError::NodeLimit)
    );
}

#[test]
fn backup_routes_minimize_the_sum_even_when_balanced_cards_exist() {
    use condor_grid::BackupRoutes;

    let grid = Grid::try_from_rows(["912", "431", "#43"]).unwrap();
    let doors = [Point::new(1, 0), Point::new(2, 1)];
    // RDDR and DRRD each cost 11. RRDD and DRDR cost 7 and 14.
    let pair = BackupRoutes::find(&grid, Point::new(0, 0), Point::new(2, 2), &doors)
        .unwrap()
        .unwrap();
    let mut fares = pair.fares;
    fares.sort_unstable();
    assert_eq!(fares, [7, 14]);
    assert_eq!(pair.total, 21);
}
