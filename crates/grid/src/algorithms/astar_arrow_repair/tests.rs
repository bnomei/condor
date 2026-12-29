use super::*;
use crate::{AStar, Pathfinder, SearchRequest};

fn check(grid: &Grid, field: &RepairableAStarField, goal: Point) {
    check_every(1, grid, field, goal);
}

fn check_every(stride: usize, grid: &Grid, field: &RepairableAStarField, goal: Point) {
    for index in (0..=grid.cell_count()).step_by(stride) {
        let start = Point::new(index % grid.width(), index / grid.width());
        let expected = AStar.search(grid, SearchRequest::new(start, goal));
        let actual = field.query(start);
        assert_eq!(
            actual,
            expected.map(|r| r.path().cloned()),
            "{start:?} to {goal:?}, {grid:?}"
        );
        if let Ok(Some(path)) = actual {
            let steps = path.steps();
            assert_eq!(steps.first(), Some(&start));
            assert_eq!(steps.last(), Some(&goal));
            let mut cost = 0usize;
            for pair in steps.windows(2) {
                let [a, b] = [pair[0], pair[1]];
                assert_eq!(a.x.abs_diff(b.x) + a.y.abs_diff(b.y), 1);
                cost = cost.checked_add(grid.traversal_cost(b).unwrap()).unwrap();
            }
            assert_eq!(cost, path.cost());
        }
    }
}

#[test]
fn bridge_patrol_example() {
    // The patrol must trip the same switches as a fresh A* request. A cheaper
    // gate changes which rail it takes, without changing ANY start's price.
    let mut grid = Grid::try_from_rows(["1112", "14#1", "12#1", "#1#1", "#111"]).unwrap();
    let goal = Point::new(1, 0);
    let gate = Point::new(1, 1);
    let bridge = Point::new(2, 4);
    let mut field = RepairableAStarField::new(&grid, goal).unwrap();
    let prices = |field: &RepairableAStarField| {
        (0..20)
            .map(|i| {
                field
                    .query(Point::new(i % 4, i / 4))
                    .map(|p| p.map(|p| p.cost()))
            })
            .collect::<Vec<_>>()
    };
    let before = prices(&field);
    for (toll, rail) in [(4, 3), (3, 1), (4, 3)] {
        field.apply(&[(gate, NonZeroUsize::new(toll))]).unwrap();
        grid.set_traversal_cost(gate, toll).unwrap();
        check(&grid, &field, goal);
        assert_eq!(prices(&field), before);
        let path = field.query(bridge).unwrap().unwrap();
        assert_eq!(path.steps()[1], Point::new(rail, 4));
        let route: Vec<_> = path.steps().iter().map(|p| (p.x, p.y)).collect();
        println!("gate={toll} cost={} patrol={route:?}", path.cost());
    }
}

#[test]
fn gate_discount_reconsiders_ties_at_restart_price() {
    // Keeping the unfinished price level can leave the wrong first step
    // even when the trip still costs 20. Compare the whole route.
    let mut grid = Grid::new(4, 18).unwrap();
    let start = Point::new(0, 0);
    let goal = Point::new(1, 17);
    let gate = Point::new(1, 16);
    for point in [Point::new(0, 15), Point::new(1, 15), gate] {
        grid.set_traversal_cost(point, 3).unwrap();
    }
    let mut field = RepairableAStarField::new(&grid, goal).unwrap();
    field.apply(&[(gate, NonZeroUsize::new(1))]).unwrap();
    grid.set_traversal_cost(gate, 1).unwrap();
    let expected = AStar
        .search(&grid, SearchRequest::new(start, goal))
        .unwrap();
    assert_eq!(expected.cost(), Some(20));
    assert_eq!(field.query(start).unwrap().as_ref(), expected.path());
}

#[test]
fn openings_overflow_and_rejected_batches() {
    let mut grid = Grid::try_from_rows(["1##111"]).unwrap();
    let goal = Point::new(0, 0);
    let outside = Point::new(6, 0);
    assert!(matches!(
        RepairableAStarField::new(&grid, outside),
        Err(GridSearchError::InvalidGoal { .. })
    ));
    let mut field = RepairableAStarField::new(&grid, goal).unwrap();
    check(&grid, &field, goal);
    assert!(matches!(
        field.apply(&[(goal, None), (outside, None)]),
        Err(GridEditError::OutOfBounds { .. })
    ));
    check(&grid, &field, goal);
    // Exact MAX at x=4, whose own MAX toll is free. Entering it from x=5 overflows.
    let max = usize::MAX;
    for batch in [
        &[(2, 1), (1, 1), (3, max - 3), (4, max)][..],
        &[(1, 2), (3, max - 4)],
        &[(3, max)],
        &[(0, 0), (2, 0)],
        &[(1, 0), (1, 1)],
        &[(0, max), (2, 1)],
        &[(0, 1), (3, 1), (4, 1)],
    ] {
        let mut edits = Vec::new();
        for &(x, toll) in batch {
            let point = Point::new(x, 0);
            edits.push((point, NonZeroUsize::new(toll)));
            grid.set_cell(point, if toll == 0 { Cell::Blocked } else { Cell::Open })
                .unwrap();
            if toll > 0 {
                grid.set_traversal_cost(point, toll).unwrap();
            }
        }
        field.apply(&edits).unwrap();
        check(&grid, &field, goal);
    }
}

#[test]
fn mixed_edits_preserve_order_and_errors() {
    let mut seed = 0x2c15_7e01_6b04_1ce1u64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed as usize
    };
    // The larger boards also reach every limit where a repair becomes a rebuild.
    let tiny: &[usize] = &[0, 0, 1, 2, 4, usize::MAX - 2, usize::MAX];
    let large: &[usize] = &[0, 1, 1, 1, 1, 1, 1, 2];
    // The first toll above 255 or 65535 needs wider tables, without a new flood.
    let middle: &[usize] = &[0, 0, 1, 2, 255, 256, 65_535, 65_536];
    for i in 0..18 {
        let (mut grid, tolls, stride) = if i < 12 {
            let tolls = if i % 3 == 2 { middle } else { tiny };
            (Grid::new(7, 6).unwrap(), tolls, 1)
        } else {
            (Grid::new(40, 30).unwrap(), large, 31)
        };
        let goal = grid.point_from_index(i * 3);
        let mut field = RepairableAStarField::new(&grid, goal).unwrap();
        for batch in 0..30 {
            let mut edits = Vec::new();
            let count = if i < 12 {
                batch % 6
            } else {
                [[0, 3, 90, 400], [3, 3, 0, 3]][i % 2][batch % 4]
            };
            for _ in 0..=count {
                let mut point = grid.point_from_index(next() % grid.cell_count());
                if i >= 12 && count == 3 {
                    // Close to the goal, where a few edits redirect most routes.
                    point = Point::new((goal.x + next() % 3) % 40, next() % 3);
                }
                let toll = tolls[next() % tolls.len()];
                edits.push((point, NonZeroUsize::new(toll)));
                grid.set_cell(point, if toll == 0 { Cell::Blocked } else { Cell::Open })
                    .unwrap();
                if toll > 0 {
                    grid.set_traversal_cost(point, toll).unwrap();
                }
            }
            field.apply(&edits).unwrap();
            check_every(stride, &grid, &field, goal);
            let fresh = RepairableAStarField::new(&grid, goal).unwrap();
            for index in 0..grid.cell_count() {
                let start = grid.point_from_index(index);
                assert_eq!(field.query(start), fresh.query(start));
            }
        }
    }
}
