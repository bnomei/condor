use super::{
    Grid, GridSearchError, Index, Point, RouteClassCount as Summary, RouteClassError, RouteClasses,
    SearchRequest, Storage,
};
use crate::{Cell, algorithms::shortest_path_count::ShortestPathCount};

/// Compare the default narrow labels with forced wide labels on the same grid.
fn widths(grid: &Grid, goal: Point) -> [RouteClasses<'_>; 2] {
    let chosen = RouteClasses::build(grid, goal).unwrap();
    assert!(matches!(chosen.0, Storage::Narrow(_)));
    [
        chosen,
        RouteClasses(Storage::Wide(Index::build(grid, goal).unwrap())),
    ]
}

#[test]
fn wide_labels_can_exceed_the_platform_limit_before_the_grid_does() {
    // 16,384 × 8,192 cells on i686. Reject the layout without allocating a grid.
    type Label = (u64, u64);
    let cells = isize::MAX as usize / size_of::<Label>() + 1;
    assert_eq!(
        super::reserved::<Label>(cells),
        Err(RouteClassError::Capacity)
    );
}

#[test]
fn warehouse_aisles() {
    let grid = Grid::try_from_rows([".........", "...###..3", "........."]).unwrap();
    let (start, dock) = (Point::new(0, 1), Point::new(8, 1));
    let raw = ShortestPathCount
        .count(&grid, SearchRequest::new(start, dock))
        .unwrap();
    let choices = RouteClasses::build(&grid, dock).unwrap();
    let summary = choices.count(start).unwrap().unwrap();
    assert_eq!(raw.path().unwrap().paths, 18);
    assert_eq!(
        summary,
        Summary {
            cost: 12,
            classes: 2
        }
    );
    println!(
        "Cart (0,1) to dock (8,1): {} cheapest paths, {} aisles, cost {}",
        raw.path().unwrap().paths,
        summary.classes,
        summary.cost
    );
    for rank in 0..summary.classes {
        let route = choices.select(start, rank).unwrap().unwrap();
        let moves: String = route
            .steps()
            .windows(2)
            .map(|p| match p {
                [a, b] if b.x == a.x + 1 => 'R',
                [a, b] if b.y == a.y + 1 => 'D',
                [a, b] if b.y + 1 == a.y => 'U',
                _ => panic!("unexpected move"),
            })
            .collect();
        // The lower representative moves down immediately; the upper one
        // goes right first. Lexicographic point order therefore starts below.
        assert_eq!(route.cost(), summary.cost);
        assert_eq!(moves, ["DRRRRRRRRU", "RRURRRRDRR"][rank as usize]);
        println!("rank {rank}: {moves}");
    }
}

#[test]
fn weights_split_open_floor_and_can_tie_different_lengths() {
    let mut grid = Grid::new(3, 3).unwrap();
    let (start, goal) = (Point::new(0, 0), Point::new(2, 2));
    let before = RouteClasses::build(&grid, goal).unwrap();
    assert_eq!(
        before.count(start).unwrap(),
        Some(Summary {
            cost: 4,
            classes: 1
        })
    );
    grid.set_traversal_cost(Point::new(1, 1), 3).unwrap();
    let after = RouteClasses::build(&grid, goal).unwrap();
    assert_eq!(
        after.count(start).unwrap(),
        Some(Summary {
            cost: 4,
            classes: 2
        })
    );
    let across = RouteClasses::build(&grid, Point::new(2, 1)).unwrap();
    let left = Point::new(0, 1);
    assert_eq!(
        across.count(left).unwrap(),
        Some(Summary {
            cost: 4,
            classes: 3
        })
    );
    assert_eq!(
        [0, 1, 2].map(|r| across.select(left, r).unwrap().unwrap().len()),
        [5, 5, 3]
    );
}

#[test]
fn invalid_endpoints_unreachable_and_maximum_price() {
    let mut grid = Grid::try_from_rows(["...#."]).unwrap();
    let goal = Point::new(2, 0);
    grid.set_traversal_cost(goal, usize::MAX).unwrap();
    let choices = RouteClasses::build(&grid, goal).unwrap();
    for point in [Point::new(3, 0), Point::new(0, usize::MAX)] {
        assert_eq!(
            RouteClasses::build(&grid, point).err(),
            Some(RouteClassError::Endpoint(GridSearchError::InvalidGoal {
                point
            }))
        );
        let error = RouteClassError::Endpoint(GridSearchError::InvalidStart { point });
        assert_eq!(choices.count(point), Err(error));
        assert_eq!(choices.select(point, u64::MAX), Err(error));
    }
    for start in [Point::new(0, 0), Point::new(4, 0)] {
        assert_eq!(choices.count(start), Ok(None));
        assert_eq!(choices.select(start, 0), Ok(None));
    }
    assert_eq!(
        choices.select(Point::new(1, 0), 0).unwrap().unwrap().cost(),
        usize::MAX
    );
    assert_eq!(choices.select(goal, 0).unwrap().unwrap().steps(), &[goal]);
    assert_eq!(choices.select(goal, 1), Ok(None));
}

// Two ways around each shelf, forced back to the middle at each gate. The
// first gate is at `x = left`; cells before it stay open.
fn shelves(left: usize, n: usize) -> (Grid, Point) {
    let mut grid = Grid::new(left + 4 * n + 1, 3).unwrap();
    for x in 0..=4 * n {
        for y in 0..3 {
            if (x % 4 == 0 && y != 1) || (x % 4 == 2 && y == 1) {
                grid.set_cell(Point::new(left + x, y), Cell::Blocked)
                    .unwrap();
            }
        }
    }
    (grid, Point::new(left + 4 * n, 1))
}

#[test]
fn independent_shelves_clip_counts_without_corrupting_ranks() {
    // Both sides of 2^23 and 2^55, where labels stop holding whole counts,
    // and of the 2^64 limit.
    for n in [22, 23, 24, 54, 55, 56, 63, 64, 65] {
        let (grid, goal) = shelves(0, n);
        let start = Point::new(0, 1);
        for choices in widths(&grid, goal) {
            let classes = u64::try_from(1_u128 << n).unwrap_or(u64::MAX);
            assert_eq!(
                choices.count(start).unwrap(),
                Some(Summary {
                    cost: 6 * n,
                    classes
                })
            );
            assert_eq!(choices.select(start, classes), Ok(None));
            for rank in [0, classes / 2, classes - 1] {
                let route = choices.select(start, rank).unwrap().unwrap();
                for i in 0..n {
                    let bit = ((u128::from(rank) >> (n - 1 - i)) & 1) as usize;
                    assert_eq!(route.steps()[6 * i + 3], Point::new(4 * i + 2, 2 * bit));
                }
            }
        }
    }
}

// Enumerate simple paths independently of distance labels or turn pruning.
fn enumerate(
    grid: &Grid,
    goal: Point,
    path: &mut Vec<Point>,
    cost: usize,
    best: &mut usize,
    paths: &mut Vec<Vec<Point>>,
) {
    let at = *path.last().unwrap();
    if at == goal {
        if cost < *best {
            paths.clear();
            *best = cost;
        }
        if cost == *best {
            paths.push(path.clone());
        }
    } else if cost < *best {
        for to in grid.neighbors4(at) {
            if !path.contains(&to) {
                path.push(to);
                enumerate(
                    grid,
                    goal,
                    path,
                    cost + grid.traversal_cost(to).unwrap(),
                    best,
                    paths,
                );
                path.pop();
            }
        }
    }
}

fn components(mut paths: Vec<Vec<Point>>) -> Vec<Vec<Point>> {
    let mut representatives = vec![];
    while let Some(p) = paths.pop() {
        let mut group = vec![p];
        let mut j = 0;
        while j < group.len() {
            // Equal-length simple optima differing at just one position
            // use opposite corners of one square with identical entry tolls.
            let mut i = 0;
            while i < paths.len() {
                if group[j].len() == paths[i].len()
                    && group[j]
                        .iter()
                        .zip(&paths[i])
                        .filter(|(a, b)| a != b)
                        .count()
                        == 1
                {
                    group.push(paths.swap_remove(i));
                } else {
                    i += 1;
                }
            }
            j += 1;
        }
        // Minimize signed area within the whole connected component, without
        // consulting the solver's orientation predicate.
        representatives.push(
            group
                .into_iter()
                .min_by_key(|p| {
                    p.windows(2)
                        .map(|w| w[0].x as i32 * (w[1].y as i32 - w[0].y as i32))
                        .sum::<i32>()
                })
                .unwrap(),
        );
    }
    representatives.sort();
    representatives
}

/// Every way to block 3x3 cells, with an ordinary or an expensive centre.
fn small_boards() -> impl Iterator<Item = Grid> {
    (0..512).flat_map(|mask| {
        [1, 3].into_iter().filter_map(move |center| {
            if center == 3 && mask & 16 != 0 {
                return None;
            }
            let mut grid = Grid::new(3, 3).unwrap();
            grid.set_traversal_cost(Point::new(1, 1), center).unwrap();
            for i in 0..9 {
                if mask & (1 << i) != 0 {
                    grid.set_cell(grid.point_from_index(i), Cell::Blocked)
                        .unwrap();
                }
            }
            Some(grid)
        })
    })
}

fn open_cells(grid: &Grid) -> Vec<Point> {
    (0..grid.cell_count())
        .map(|i| grid.point_from_index(i))
        .filter(|&p| grid.is_walkable(p))
        .collect()
}

/// Cheapest price and one representative per swap component, in rank order.
fn oracle(grid: &Grid, start: Point, goal: Point) -> (usize, Vec<Vec<Point>>, usize) {
    let mut cost = usize::MAX;
    let mut paths = vec![];
    enumerate(grid, goal, &mut vec![start], 0, &mut cost, &mut paths);
    let optima = paths.len();
    (cost, components(paths), optima)
}

#[test]
fn exhaustive_swap_graph() {
    let mut totals = [0; 4];
    for grid in small_boards() {
        let open = open_cells(&grid);
        for &goal in &open {
            let indexes = widths(&grid, goal);
            for &start in &open {
                let (cost, expected, optima) = oracle(&grid, start, goal);
                totals[0] += 1;
                totals[1] += usize::from(optima == 0);
                totals[2] += optima;
                totals[3] += expected.len();
                let classes = expected.len() as u64;
                for choices in &indexes {
                    assert_eq!(
                        choices.count(start).unwrap(),
                        (classes > 0).then_some(Summary { cost, classes })
                    );
                    for (rank, path) in expected.iter().enumerate() {
                        let selected = choices.select(start, rank as u64).unwrap().unwrap();
                        assert_eq!(selected.steps(), path);
                        assert_eq!(selected.cost(), cost);
                    }
                    assert_eq!(choices.select(start, classes), Ok(None));
                }
            }
        }
    }
    println!("queries, unreachable, optima, components = {totals:?}");
}

#[test]
fn oversized_counts_still_give_back_forbidden_turns() {
    // Put each small board in front of 2^n shelf choices. Every class of the
    // board then owns one block of 2^n consecutive ranks, up to the limit.
    let gate = Point::new(2, 1);
    let mut later_blocks = 0;
    for board in small_boards().filter(|board| board.is_walkable(gate)) {
        for n in [60, 63, 64] {
            let (mut grid, goal) = shelves(3, n);
            for i in 0..9 {
                let p = board.point_from_index(i);
                match board.traversal_cost(p) {
                    Some(toll) => grid.set_traversal_cost(p, toll).unwrap(),
                    None => grid.set_cell(p, Cell::Blocked).unwrap(),
                }
            }
            for choices in widths(&grid, goal) {
                for start in open_cells(&board) {
                    let (cost, expected, _) = oracle(&board, start, gate);
                    let classes = u64::try_from((expected.len() as u128) << n).unwrap_or(u64::MAX);
                    assert_eq!(
                        choices.count(start).unwrap(),
                        (classes > 0).then(|| Summary {
                            cost: cost + 1 + 6 * n,
                            classes
                        })
                    );
                    for (block, path) in expected.iter().enumerate() {
                        let first = (block as u128) << n;
                        for rank in [first, first + (1 << n) - 1] {
                            let Some(rank) = u64::try_from(rank).ok().filter(|&r| r < classes)
                            else {
                                continue;
                            };
                            let route = choices.select(start, rank).unwrap().unwrap();
                            assert_eq!(&route.steps()[..path.len()], path);
                            later_blocks += usize::from(block > 0);
                        }
                    }
                    assert_eq!(choices.select(start, classes), Ok(None));
                }
            }
        }
    }
    assert!(later_blocks > 0);
}

#[test]
fn varied_tolls_match_an_independent_search() {
    // Wrap the price ring, then cross the boundary to the radix queue.
    let slots = usize::BITS as usize;
    for tolls in [
        [1, 2, 3, 7, 11, slots - 1],
        [1, 2, 3, 7, 11, slots],
        [1, 2, 3, 70, 141, 1000],
    ] {
        let mut grid = Grid::new(16, 16).unwrap();
        for i in 0..256 {
            let toll = tolls[i * i % 251 % 6];
            grid.set_traversal_cost(grid.point_from_index(i), toll)
                .unwrap();
        }
        let goal = Point::new(9, 5);
        for choices in widths(&grid, goal) {
            for start in open_cells(&grid) {
                let raw = ShortestPathCount
                    .count(&grid, SearchRequest::new(start, goal))
                    .unwrap();
                let summary = choices.count(start).unwrap().unwrap();
                assert_eq!(summary.cost, raw.path().unwrap().cost);
                assert!((1..=raw.path().unwrap().paths).contains(&summary.classes));
                let route = choices.select(start, summary.classes - 1).unwrap().unwrap();
                assert!(grid.path_is_walkable(route.steps()));
                let paid = route.steps()[1..]
                    .iter()
                    .map(|&p| grid.traversal_cost(p).unwrap());
                assert_eq!(paid.sum::<usize>(), summary.cost);
            }
        }
    }
}
