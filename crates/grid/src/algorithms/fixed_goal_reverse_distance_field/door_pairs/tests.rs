use super::*;
use crate::{Cell, Dijkstra, Pathfinder, algorithms::shortest_path_count::ShortestPathCount};

#[test]
fn ferry_shift_example() {
    // Closing both ramps is a cut unless the middle crossing ties them
    // at the original cost of ten. The entrance alone always disconnects.
    let (s, t) = (Point::new(0, 1), Point::new(8, 1));
    let doors = [(4, 2), (1, 1), (4, 0)].map(Point::from);
    for (row, after) in [
        ("....5....", Some(12)),
        ("....#....", None),
        ("....3....", Some(10)),
    ] {
        let grid = Grid::try_from_rows(["##.....##", row, "##.....##"]).unwrap();
        let cuts = DoorCuts::find(&grid, s, t, &doors, 1).unwrap().unwrap();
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
            DoorCuts::find(&grid, start, goal, &doors, 2),
            Err(DoorCutsError::PairLimit)
        );
        let mut cuts = DoorCuts::find(&grid, start, goal, &doors, 3)
            .unwrap()
            .unwrap();
        cuts.pairs.sort_unstable();
        assert_eq!(
            cuts,
            DoorCuts {
                price,
                singles: vec![],
                pairs: vec![[0, 2], [1, 2], [2, 3]]
            }
        );
    }
}

#[test]
fn pairs_follow_the_first_witness_then_the_second() {
    // Shuffled door offsets distinguish witness travel order (lower path
    // first, then upper) from sorting pairs by input index.
    let grid = Grid::try_from_rows([".....", ".###.", "....."]).unwrap();
    let doors = [(3, 0), (1, 2), (1, 0), (3, 2)].map(Point::from);
    let query = |cap| DoorCuts::find(&grid, Point::new(0, 1), Point::new(4, 1), &doors, cap);
    let cuts = query(4).unwrap().unwrap();
    assert_eq!(cuts.pairs, [[1, 2], [0, 1], [2, 3], [0, 3]]);
    assert_eq!(query(3), Err(DoorCutsError::PairLimit));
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
    let mut cuts = DoorCuts::find(&grid, s, t, &doors, 2).unwrap().unwrap();
    cuts.pairs.sort_unstable();
    assert_eq!(
        cuts,
        DoorCuts {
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
    let query = |a, b, list: &[Point]| DoorCuts::find(&grid, a, b, list, 0);
    for door in [s, t, wall, outside] {
        assert_eq!(query(s, t, &[d, door]), Err(DoorCutsError::InvalidDoor(1)));
    }
    assert_eq!(query(s, t, &[d, d]), Err(DoorCutsError::DuplicateDoor(1)));
    assert_eq!(
        query(wall, outside, &[]),
        Err(DoorCutsError::Endpoint(GridSearchError::InvalidStart {
            point: wall
        }))
    );
    assert_eq!(
        query(s, outside, &[]),
        Err(DoorCutsError::Endpoint(GridSearchError::InvalidGoal {
            point: outside
        }))
    );
    assert_eq!(query(s, t, &[d]), Ok(None));
    assert_eq!(
        query(s, s, &[d]),
        Ok(Some(DoorCuts {
            price: 0,
            singles: vec![],
            pairs: vec![]
        }))
    );
}
