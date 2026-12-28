use super::*;

#[test]
fn a_floor_is_not_an_instruction_to_follow_the_tree() {
    let grid = Grid::try_from_rows(["11", "11"]).unwrap();
    let [root, right, start, goal] = [0, 1, 2, 3].map(|i| grid.point_from_index(i));
    let index = FloorLandmark::new(&grid, root).unwrap();
    // The tree goes through root and right, paying three. The grid needs one.
    let path = index.query(start, goal).unwrap().unwrap();
    assert_eq!(path.steps(), &[start, goal]);
    assert_eq!(path.cost(), 1);
    assert_eq!(index.query(goal, right).unwrap().unwrap().cost(), 1);
}

#[test]
fn a_remote_or_expensive_root_does_not_erase_a_real_walk() {
    let mut grid = Grid::try_from_rows(["1111#23"]).unwrap();
    let [root, mid, left, right, wall, a, b] =
        [0, 1, 2, 3, 4, 5, 6].map(|i| grid.point_from_index(i));
    grid.set_traversal_cost(root, usize::MAX).unwrap();
    assert!(FloorLandmark::new(&grid, wall).is_none());
    let index = FloorLandmark::new(&grid, root).unwrap();
    assert_eq!(index.query(mid, root).unwrap().unwrap().cost(), usize::MAX);
    assert_eq!(index.query(left, root), Ok(None));
    assert_eq!(index.query(left, right).unwrap().unwrap().cost(), 1);
    assert_eq!(index.query(a, b).unwrap().unwrap().cost(), 3);
    assert_eq!(index.query(b, a).unwrap().unwrap().cost(), 2);
    assert_eq!(index.query(a, right), Ok(None));
    assert_eq!(index.query(b, b).unwrap().unwrap().steps(), &[b]);
    assert_eq!(
        index.query(wall, wall),
        Err(GridSearchError::InvalidStart { point: wall })
    );
    let outside = Point::new(7, 0);
    assert_eq!(
        index.query(a, outside),
        Err(GridSearchError::InvalidGoal { point: outside })
    );
}

#[test]
fn every_storage_limit_keeps_the_cheapest_price() {
    let narrow = u32::MAX as usize / (2 * 35);
    let word = usize::MAX / 35;
    for top in [63, 64, 1023, 1024, narrow, narrow + 1, word / 35, word] {
        let mut grid =
            Grid::try_from_rows([".......", ".#.#.#.", "...#...", ".#...#.", "......."]).unwrap();
        let open: Vec<_> = (0..grid.cell_count())
            .map(|i| grid.point_from_index(i))
            .filter(|&p| grid.is_walkable(p))
            .collect();
        for (i, &p) in open.iter().enumerate() {
            let toll = top - i * 11 % 35 * (top / 35);
            grid.set_traversal_cost(p, toll).unwrap();
        }
        let index = FloorLandmark::new(&grid, open[13]).unwrap();
        for (&a, &b) in open.iter().flat_map(|a| open.iter().map(move |b| (a, b))) {
            let path = index.query(a, b).unwrap().unwrap();
            let fresh = crate::AStar
                .search(&grid, SearchRequest::new(a, b))
                .unwrap();
            assert_eq!(Some(path.cost()), fresh.path().map(Path::cost));
            assert!(grid.path_is_walkable(path.steps()));
        }
    }
}

#[test]
fn a_walk_may_outgrow_the_stack() {
    let grid = Grid::new(600, 2).unwrap();
    let index = FloorLandmark::new(&grid, Point::new(300, 0)).unwrap();
    // The tree follows the upper row. Along the lower one it needs a search.
    for (hops, y) in [255, 256, 257, 599].map(|n| [(n, 0), (n, 1)]).concat() {
        let mut row: Vec<_> = (0..=hops).map(|x| Point::new(x, y)).collect();
        for _ in 0..2 {
            let path = index.query(row[0], row[hops]).unwrap().unwrap();
            assert_eq!((path.steps(), path.cost()), (&row[..], hops));
            row.reverse();
        }
    }
}

#[test]
fn a_restored_toll_leaves_no_trace() {
    let mut grid = Grid::try_from_rows(["12#", "345"]).unwrap();
    let root = grid.point_from_index(0);
    grid.set_traversal_cost(root, usize::MAX).unwrap();
    let index = FloorLandmark::new(&grid, root).unwrap().index;
    assert!(!matches!(index, Index::Narrow(_)));
    grid.set_traversal_cost(root, 1).unwrap();
    let index = FloorLandmark::new(&grid, root).unwrap().index;
    assert!(matches!(index, Index::Narrow(_)));
}
