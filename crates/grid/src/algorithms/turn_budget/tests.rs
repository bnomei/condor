use super::*;

#[test]
fn cart() {
    let mut grid = Grid::try_from_rows(["1161", "2112"]).unwrap();
    let (start, goal) = (Point::new(0, 0), Point::new(3, 0));
    for (toll, expected) in [(2, [(6, 3), (7, 2), (8, 0)]), (1, [(5, 3), (6, 2), (8, 0)])] {
        grid.set_traversal_cost(Point::new(3, 1), toll).unwrap();
        let menu = TurnBudget::build(&grid, start, goal, 64).unwrap();
        assert_eq!(menu.breakpoints().collect::<Vec<_>>(), expected);
        for coins in [4, 5, 6, 7, 8, 7, 6, 5] {
            let want = expected.iter().rev().find(|&&(paid, _)| paid <= coins);
            let Some(path) = menu.route(coins).unwrap() else {
                assert!(want.is_none());
                println!("Dock {toll}, wallet {coins}: wait");
                continue;
            };
            let moves: String = path
                .steps()
                .windows(2)
                .map(|w| match (w[0], w[1]) {
                    (a, b) if b.x > a.x => 'R',
                    (a, b) if b.x < a.x => 'L',
                    (a, b) if b.y > a.y => 'D',
                    _ => 'U',
                })
                .collect();
            let bends = moves.as_bytes().windows(2).filter(|w| w[0] != w[1]).count();
            assert_eq!(Some(&(path.cost(), bends)), want);
            assert_eq!((path.start(), path.goal()), (start, goal));
            assert!(grid.path_is_walkable(path.steps()));
            println!(
                "Dock {toll}, wallet {coins}: {moves}, pay {}, {bends} bends",
                path.cost()
            );
        }
    }
}

#[test]
fn a_run_can_cross_a_cheaper_perpendicular_arrival() {
    let grid = Grid::try_from_rows(["11#", "211"]).unwrap();
    let menu = TurnBudget::build(&grid, (0, 0).into(), (2, 1).into(), 64).unwrap();
    assert_eq!(menu.breakpoints().collect::<Vec<_>>(), [(3, 2), (4, 1)]);
    assert_eq!(menu.route(4).unwrap().unwrap().steps()[1], Point::new(0, 1));
}

#[test]
fn reaching_the_minimum_fare_still_charges_the_whole_layer() {
    let grid = Grid::try_from_rows(["19", "11"]).unwrap();
    let (start, goal) = (Point::new(0, 0), Point::new(1, 0));
    // The east ray reaches the goal first, but the south ray still adds a label.
    assert_eq!(
        TurnBudget::build(&grid, start, goal, 2).unwrap_err(),
        TurnBudgetError::LabelLimit
    );
    let menu = TurnBudget::build(&grid, start, goal, 3).unwrap();
    assert!(menu.breakpoints().eq([(9, 0)]));
}

#[test]
fn invalid_unknown_unaffordable_and_exact_max_are_distinct() {
    let mut grid = Grid::try_from_rows(["1#1", "111"]).unwrap();
    let (start, goal) = (Point::new(0, 0), Point::new(2, 0));
    assert!(matches!(
        TurnBudget::build(&grid, (1, 0).into(), goal, 0),
        Err(TurnBudgetError::Endpoint(
            GridSearchError::InvalidStart { .. }
        ))
    ));
    assert!(matches!(
        TurnBudget::build(&grid, start, (3, 0).into(), 0),
        Err(TurnBudgetError::Endpoint(
            GridSearchError::InvalidGoal { .. }
        ))
    ));
    grid.set_traversal_cost(goal, usize::MAX - 3).unwrap();
    assert!(matches!(
        TurnBudget::build(&grid, start, goal, 4),
        Err(TurnBudgetError::LabelLimit)
    ));
    let menu = TurnBudget::build(&grid, start, goal, 5).unwrap();
    assert_eq!(menu.breakpoints().collect::<Vec<_>>(), [(usize::MAX, 2)]);
    assert_eq!(menu.route(usize::MAX - 1).unwrap(), None);
    assert_eq!(menu.route(usize::MAX).unwrap().unwrap().cost(), usize::MAX);
    grid.set_traversal_cost(goal, usize::MAX - 2).unwrap();
    let menu = TurnBudget::build(&grid, start, goal, 5).unwrap();
    assert_eq!(menu.route(usize::MAX).unwrap(), None);
    let here = TurnBudget::build(&grid, goal, goal, 1).unwrap();
    assert_eq!(here.route(0).unwrap().unwrap().steps(), [goal]);
}
