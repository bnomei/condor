use super::{
    DetourCount as Count, DetourError as BuildError, DetourRank as Rank, Grid, GridSearchError,
    Point, TwoStepDetours as Detours,
};
use crate::Cell;

#[test]
fn ferry_on_turn_four() {
    // The floes crack behind you. Board the ferry exactly on turn four.
    let grid = Grid::new(3, 2).unwrap();
    let start = Point::new(0, 0);
    let goal = Point::new(2, 0);
    let book = Detours::build(&grid, start, goal, None).unwrap().unwrap();
    assert_eq!(book.optimum(), 2);
    assert_eq!(
        book.count(),
        Count {
            value: 3,
            clipped: false
        }
    );
    let pick = std::env::var("DETOUR_PICK").unwrap_or_else(|_| "1".to_owned());
    println!("S.F / ...   3 crossings. Choose rank 0–2 or give four moves (L R U D).");
    let rank = if let Ok(rank) = pick.parse() {
        rank
    } else {
        let mut at = start;
        let mut played = vec![at];
        for direction in pick.chars() {
            match direction {
                'L' if at.x > 0 => at.x -= 1,
                'R' if at.x + 1 < grid.width() => at.x += 1,
                'U' if at.y > 0 => at.y -= 1,
                'D' if at.y + 1 < grid.height() => at.y += 1,
                _ => return println!("Off the ice: {pick}"),
            }
            played.push(at);
        }
        let Rank::At(rank) = book.rank(&played) else {
            return println!("Missed the ferry or reused a floe: {pick}");
        };
        rank
    };
    let path = match book.select(rank) {
        Ok(Some(path)) => path,
        Ok(None) => return println!("No crossing at rank {rank}"),
        Err(_) => return println!("No room for the crossing. Retry rank {rank} later."),
    };
    assert_eq!(book.rank(path.steps()), Rank::At(rank));
    assert_eq!(path.cost(), 4);
    for (turn, &cell) in path.steps().iter().enumerate() {
        println!("turn {turn}: ({},{})", cell.x, cell.y);
    }
    println!("Aboard! Replay rank {rank}");
}

#[test]
fn both_final_descents_and_the_earlier_descent_in_move_order() {
    let grid = Grid::new(3, 2).unwrap();
    let p = |i| grid.point_from_index(i);
    let routes = [[0, 1, 4, 5, 2], [0, 3, 4, 5, 2], [0, 3, 4, 1, 2]];
    for cap in [0, 1, 2, 3, 4, u64::MAX] {
        let book = Detours::build(&grid, p(0), p(2), Some(cap))
            .unwrap()
            .unwrap();
        assert_eq!(
            book.count(),
            Count {
                value: cap.min(3),
                clipped: cap < 3
            }
        );
        for (i, cells) in routes.into_iter().enumerate() {
            let steps = cells.map(p);
            let rank = i as u64;
            if rank < cap {
                assert_eq!(book.select(rank).unwrap().unwrap().steps(), steps);
                assert_eq!(book.rank(&steps), Rank::At(rank));
            } else {
                assert_eq!(book.select(rank).unwrap(), None);
                assert_eq!(book.rank(&steps), Rank::OutsideCap);
            }
        }
        for invalid in [
            [0, 1, 0, 1, 2],
            [0, 1, 2, 5, 2],
            [0, 3, 4, 3, 2],
            [0, 3, 4, 4, 2],
        ] {
            assert_eq!(book.rank(&invalid.map(p)), Rank::Invalid);
        }
        assert_eq!(book.rank(&[]), Rank::Invalid);
        assert_eq!(book.rank(&[p(0), p(1), p(2)]), Rank::Invalid);
        assert_eq!(book.select(3).unwrap(), None);
        assert_eq!(book.select(u64::MAX).unwrap(), None);
    }
}

#[test]
fn walls_disconnection_and_validation() {
    let mut grid = Grid::try_from_rows(["...", "#.."]).unwrap();
    let s = Point::new(0, 0);
    let t = Point::new(2, 0);
    let gate = Point::new(1, 0);
    let book = Detours::build(&grid, s, t, Some(1)).unwrap().unwrap();
    assert_eq!(
        book.count(),
        Count {
            value: 1,
            clipped: false
        }
    );
    let path = book.select(0).unwrap().unwrap();
    assert_eq!(book.rank(path.steps()), Rank::At(0));
    assert_eq!(
        book.rank(&[0, 3, 4, 5, 2].map(|i| grid.point_from_index(i))),
        Rank::Invalid
    );
    grid.set_cell(gate, Cell::Blocked).unwrap();
    assert!(Detours::build(&grid, s, t, None).unwrap().is_none());
    assert_eq!(
        Detours::build(&grid, s, s, Some(0))
            .unwrap()
            .unwrap()
            .count(),
        Count {
            value: 0,
            clipped: false
        }
    );
    grid.set_traversal_cost(t, usize::MAX).unwrap();
    assert_eq!(
        Detours::build(&grid, s, t, None).err(),
        Some(BuildError::Weighted)
    );
    assert_eq!(
        Detours::build(&grid, gate, gate, None).err(),
        Some(BuildError::Endpoint(GridSearchError::InvalidStart {
            point: gate
        }))
    );
    let outside = Point::new(usize::MAX, 0);
    assert_eq!(
        Detours::build(&grid, s, outside, None).err(),
        Some(BuildError::Endpoint(GridSearchError::InvalidGoal {
            point: outside
        }))
    );
    grid.set_cell(t, Cell::Blocked).unwrap();
    assert!(Detours::build(&grid, s, s, Some(0)).is_ok());
}

#[test]
fn saturation_does_not_alias_late_or_malformed_walks() {
    let grid = Grid::new(36, 36).unwrap();
    let start = Point::new(0, 0);
    let goal = Point::new(35, 35);
    let book = Detours::build(&grid, start, goal, None).unwrap().unwrap();
    assert_eq!(
        book.count(),
        Count {
            value: u64::MAX,
            clipped: true
        }
    );
    for rank in [0, u32::MAX as u64 + 1, u64::MAX - 1, u64::MAX] {
        let path = book.select(rank).unwrap().unwrap();
        assert_eq!(path.cost(), 72);
        assert_eq!(book.rank(path.steps()), Rank::At(rank));
    }
    let capped = Detours::build(&grid, start, goal, Some(u64::MAX))
        .unwrap()
        .unwrap();
    assert_eq!(capped.select(u64::MAX).unwrap(), None);
    assert_eq!(
        capped.rank(book.select(u64::MAX).unwrap().unwrap().steps()),
        Rank::OutsideCap
    );
    // Start down, then right, up, and right again. The first-right block
    // alone has more than MAX routes. A corrupt final move still fails.
    let mut tail = vec![Point::new(0, 0), Point::new(0, 1), Point::new(1, 1)];
    tail.extend((1..=35).map(|x| Point::new(x, 0)));
    tail.extend((1..=35).map(|y| Point::new(35, y)));
    assert_eq!(book.rank(&tail), Rank::OutsideCap);
    tail[71] = Point::new(usize::MAX, usize::MAX);
    assert_eq!(book.rank(&tail), Rank::Invalid);
}

#[test]
fn the_fence_reaches_far_beyond_the_rectangle_between_the_ends() {
    let grid = Grid::try_from_rows([
        ".#.####", ".#.####", ".#.####", ".#.####", ".#.####", ".#.####", "...####", "#..####",
    ])
    .unwrap();
    let book = Detours::build(&grid, Point::new(0, 0), Point::new(2, 0), None)
        .unwrap()
        .unwrap();
    assert_eq!(book.optimum(), 14);
    assert_eq!(
        book.count(),
        Count {
            value: 1,
            clipped: false
        }
    );
    // Down the lane, around the only bay, and back up.
    let mut route: Vec<_> = (0..=6).map(|y| Point::new(0, y)).collect();
    route.extend([Point::new(1, 6), Point::new(1, 7), Point::new(2, 7)]);
    route.extend((0..=6).rev().map(|y| Point::new(2, y)));
    assert_eq!(book.select(0).unwrap().unwrap().steps(), route);
    assert_eq!(book.rank(&route), Rank::At(0));
}
