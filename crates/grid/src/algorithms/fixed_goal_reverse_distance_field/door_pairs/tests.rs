use super::*;
use crate::{Cell, Dijkstra, Pathfinder, algorithms::shortest_path_count::ShortestPathCount};

#[test]
fn ferry_shift_example() {
    // A courier can afford ten coins. Schedule maintenance on the north
    // and south ramps without stranding the courier at the toll ferry.
    let (s, t) = (Point::new(0, 1), Point::new(8, 1));
    let doors = [(4, 2), (1, 1), (4, 0)].map(Point::from);
    for (row, after) in [
        ("....5....", Some(12)),
        ("....#....", None),
        ("....3....", Some(10)),
    ] {
        let grid = Grid::try_from_rows(["##.....##", row, "##.....##"]).unwrap();
        let cuts = discover(&grid, s, t, &doors, 1).unwrap().unwrap();
        assert_eq!((cuts.price, &cuts.singles[..]), (10, &[1][..]));
        if after == Some(10) {
            assert!(cuts.pairs.is_empty());
        } else {
            assert_eq!(cuts.pairs, [[0, 2]]);
        }
        let travel = |ids: &[usize]| {
            let mut edited = grid.clone();
            for &id in ids {
                edited.set_cell(doors[id], Cell::Blocked).unwrap();
            }
            Dijkstra
                .search(&edited, SearchRequest::new(s, t))
                .unwrap()
                .cost()
        };
        let prices = [
            travel(&[]),
            travel(&[0]),
            travel(&[2]),
            travel(&[0, 2]),
            travel(&[1]),
        ];
        assert_eq!(prices, [Some(10), Some(10), Some(10), after, None]);
        eprintln!(
            "Ferry {row} 0=south 1=throat 2=north: {cuts:?}; original/S/N/S+N/throat: {prices:?}"
        );
    }
}

#[test]
fn a_skipped_price_layer_is_not_a_throat() {
    let mut grid = Grid::try_from_rows(["131", "111"]).unwrap();
    let (s, t) = (Point::new(0, 0), Point::new(2, 0));
    let doors = [(2, 1), (0, 1), (1, 0), (1, 1)].map(Point::from);
    grid.set_traversal_cost(s, usize::MAX).unwrap();
    for (start, goal, price) in [(s, t, 4), (t, s, usize::MAX as u128 + 3)] {
        assert_eq!(
            discover(&grid, start, goal, &doors, 2),
            Err(Failure::PairLimit)
        );
        let mut cuts = discover(&grid, start, goal, &doors, 3).unwrap().unwrap();
        cuts.pairs.sort_unstable();
        assert_eq!(
            cuts,
            Cuts {
                price,
                singles: vec![],
                pairs: vec![[0, 2], [1, 2], [2, 3]]
            }
        );
    }
}

#[test]
fn pairs_follow_the_first_witness_then_the_second() {
    // Offsets are shuffled on both ways around the block. Report them in
    // travel order of the way below, then of the way above.
    let grid = Grid::try_from_rows([".....", ".###.", "....."]).unwrap();
    let doors = [(3, 0), (1, 2), (1, 0), (3, 2)].map(Point::from);
    let query = |cap| discover(&grid, Point::new(0, 1), Point::new(4, 1), &doors, cap);
    let cuts = query(4).unwrap().unwrap();
    assert_eq!(cuts.pairs, [[1, 2], [0, 1], [2, 3], [0, 3]]);
    assert_eq!(query(3), Err(Failure::PairLimit));
}

#[test]
fn saturated_rooms_share_one_throat_but_have_separate_pairs() {
    let grid = Grid::builder(73, 36)
        .blocked((0..35).map(|y| (36, y)))
        .build()
        .unwrap();
    let (s, t) = (Point::new(0, 0), Point::new(72, 0));
    let count = ShortestPathCount
        .count(&grid, SearchRequest::new(s, t))
        .unwrap();
    assert_eq!(count.path().unwrap().paths, u64::MAX);
    let doors = [(1, 0), (0, 1), (1, 1), (36, 35), (71, 0), (72, 1)].map(Point::from);
    let mut cuts = discover(&grid, s, t, &doors, 2).unwrap().unwrap();
    cuts.pairs.sort_unstable();
    assert_eq!(
        cuts,
        Cuts {
            price: 142,
            singles: vec![3],
            pairs: vec![[0, 1], [4, 5]]
        }
    );
}

#[test]
fn distinguish_bad_doors_absence_and_a_stationary_trip() {
    let grid = Grid::try_from_rows(["..#."]).unwrap();
    let [s, d, wall, t, outside] = [0, 1, 2, 3, 4].map(|x| Point::new(x, 0));
    let query = |a, b, list: &[Point]| discover(&grid, a, b, list, 0);
    for door in [s, t, wall, outside] {
        assert_eq!(query(s, t, &[d, door]), Err(Failure::InvalidDoor(1)));
    }
    assert_eq!(query(s, t, &[d, d]), Err(Failure::DuplicateDoor(1)));
    assert_eq!(
        query(wall, outside, &[]),
        Err(Failure::Endpoint(GridSearchError::InvalidStart {
            point: wall
        }))
    );
    assert_eq!(
        query(s, outside, &[]),
        Err(Failure::Endpoint(GridSearchError::InvalidGoal {
            point: outside
        }))
    );
    assert_eq!(query(s, t, &[d]), Ok(None));
    assert_eq!(
        query(s, s, &[d]),
        Ok(Some(Cuts {
            price: 0,
            singles: vec![],
            pairs: vec![]
        }))
    );
}
