use crate::{Cell, FareCount::*, FareError, FareLimits, FareMenu, Grid, GridSearchError, Point};

const LIMITS: FareLimits = FareLimits {
    scratch_bytes: 1 << 20,
    work: 100_000,
};

#[test]
fn includes_last_credit_and_clips_only_above_the_cap() {
    let grid = Grid::new(4, 4).unwrap();
    let count = |cap, work| {
        FareMenu::count(
            &grid,
            Point::new(0, 0),
            Point::new(3, 3),
            cap,
            FareLimits { work, ..LIMITS },
        )
    };
    // 16 queue pops and 1,142 local prefixes, including the last-credit tails.
    assert_eq!(count(0, 1_157), Err(FareError::Work));
    let menu = count(36, 1_158).unwrap().unwrap();
    assert_eq!(menu.cheapest, 6);
    assert_eq!(
        menu.routes,
        [
            Exact(20),
            Exact(0),
            Exact(36),
            Exact(0),
            AboveCap,
            Exact(0),
            AboveCap,
            Exact(0),
            Exact(32)
        ]
    );
}

#[test]
fn huge_prices_and_a_free_start_are_distinct_from_disconnection() {
    let mut grid = Grid::try_from_rows(["..#.", "..#."]).unwrap();
    let (a, b) = (Point::new(0, 0), Point::new(1, 0));
    for cell in [a, b] {
        grid.set_traversal_cost(cell, usize::MAX).unwrap();
    }
    let ask = |s, t| FareMenu::count(&grid, s, t, u128::MAX, LIMITS);
    let exact = ask(a, b).unwrap().unwrap();
    assert_eq!(exact.cheapest, usize::MAX as u128);
    assert_eq!(exact.routes, [1, 0, 1, 0, 0, 0, 0, 0, 0].map(Exact));
    assert_eq!(
        ask(Point::new(1, 1), a).unwrap().unwrap().cheapest,
        usize::MAX as u128 + 1
    );
    let empty = ask(a, a).unwrap().unwrap();
    assert_eq!(empty.cheapest, 0);
    assert_eq!(empty.routes, [1, 0, 0, 0, 0, 0, 0, 0, 0].map(Exact));
    assert_eq!(ask(a, Point::new(3, 0)), Ok(None));
    let wall = Point::new(2, 0);
    assert_eq!(
        ask(wall, wall),
        Err(FareError::Endpoint(GridSearchError::InvalidStart {
            point: wall
        }))
    );
    assert_eq!(
        ask(a, wall),
        Err(FareError::Endpoint(GridSearchError::InvalidGoal {
            point: wall
        }))
    );
}

#[test]
fn independent_forks_exceed_the_widest_counter() {
    for (n, expected) in [(127, Exact(1 << 127)), (128, AboveCap)] {
        let mut grid = Grid::new(n * 4 + 1, 3).unwrap();
        for x in 0..=n * 4 {
            for y in 0..3 {
                if (x % 4 == 0 && y != 1) || (x % 4 == 2 && y == 1) {
                    grid.set_cell(Point::new(x, y), Cell::Blocked).unwrap();
                }
            }
        }
        let menu = FareMenu::count(
            &grid,
            Point::new(0, 1),
            Point::new(n * 4, 1),
            u128::MAX,
            LIMITS,
        )
        .unwrap()
        .unwrap();
        assert_eq!(menu.cheapest, (6 * n) as u128);
        assert_eq!(menu.routes[0], expected);
        assert_eq!(menu.routes[1..], [Exact(0); 8]);
    }
}

#[test]
fn refusals_do_not_publish_partial_menus() {
    let grid = Grid::new(2, 1).unwrap();
    let start = Point::new(0, 0);
    let ask = |goal, work, scratch_bytes| {
        FareMenu::count(
            &grid,
            start,
            goal,
            0,
            FareLimits {
                work,
                scratch_bytes,
            },
        )
    };
    let outside = Point::new(2, 0);
    assert_eq!(
        ask(outside, 0, 0),
        Err(FareError::Endpoint(GridSearchError::InvalidGoal {
            point: outside
        }))
    );
    assert_eq!(ask(start, 0, 0), Err(FareError::Work));
    let stay = ask(start, 1, 0).unwrap().unwrap();
    assert_eq!(stay.cheapest, 0);
    assert_eq!(stay.routes[0], AboveCap);
    assert_eq!(stay.routes[1..], [Exact(0); 8]);

    let goal = Point::new(1, 0);
    assert_eq!(ask(goal, 4, 0), Err(FareError::Storage));
    assert_eq!(ask(goal, 3, 4096), Err(FareError::Work));
    let menu = ask(goal, 4, 4096).unwrap().unwrap();
    assert_eq!(menu.cheapest, 1);
    assert_eq!(menu.routes, stay.routes);
}
