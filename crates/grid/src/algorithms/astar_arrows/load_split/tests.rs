use super::*;
use std::collections::BTreeSet;

type Orders = BTreeMap<u64, Point>;

// Independent wide Dijkstra, keyed by the free-start price, with ordinary
// repeated relaxations. Closing the proof tiles must increase enough fares.
fn distances(grid: &Grid, depot: Point, closed: &[Point]) -> Vec<u128> {
    let mut d = vec![u128::MAX; grid.cell_count()];
    let mut blocked = vec![false; d.len()];
    for &p in closed {
        blocked[grid.index_of(p).unwrap()] = true;
    }
    d[grid.index_of(depot).unwrap()] = 0;
    let mut open = BinaryHeap::from([Reverse((0, depot))]);
    while let Some(Reverse((price, p))) = open.pop() {
        if price != d[grid.index_of(p).unwrap()] {
            continue;
        }
        let offer = price + grid.traversal_cost(p).unwrap() as u128;
        for q in grid.neighbors4(p) {
            let i = grid.index_of(q).unwrap();
            if !blocked[i] && offer < d[i] {
                d[i] = offer;
                open.push(Reverse((offer, q)));
            }
        }
    }
    d
}

fn check(
    grid: &Grid,
    depot: Point,
    monitors: &[Point],
    orders: &Orders,
    plan: &LoadSplitPlan,
) -> usize {
    let before = distances(grid, depot, &[]);
    let mut load = vec![0; grid.cell_count()];
    let mut seen = vec![0; grid.cell_count()];
    assert_eq!(orders.len(), plan.routes.len());
    for (k, ((&id, &start), (name, path))) in orders.iter().zip(&plan.routes).enumerate() {
        assert_eq!((id, start, depot), (*name, path.start(), path.goal()));
        let mut sum = 0u128;
        for (j, &p) in path.steps().iter().enumerate() {
            let toll = grid.traversal_cost(p).unwrap();
            let i = grid.index_of(p).unwrap();
            assert_ne!(seen[i], k + 1);
            seen[i] = k + 1;
            load[i] += 1;
            if j != 0 {
                let q = path.steps()[j - 1];
                assert_eq!(p.x.abs_diff(q.x) + p.y.abs_diff(q.y), 1);
                sum += toll as u128;
            }
        }
        assert_eq!(sum, before[grid.index_of(start).unwrap()]);
        assert_eq!(sum, path.cost() as u128);
    }
    load[grid.index_of(depot).unwrap()] = 0;
    let peak = monitors
        .iter()
        .map(|&p| load[grid.index_of(p).unwrap()])
        .max()
        .unwrap_or(0);
    assert_eq!(peak, plan.peak);
    assert_eq!(peak == 0, plan.cut.is_empty());
    let mut distinct = BTreeSet::new();
    for &p in &plan.cut {
        assert!(distinct.insert(p) && monitors.contains(&p) && p != depot);
    }
    if peak == 0 {
        return 0;
    }
    let after = distances(grid, depot, &plan.cut);
    let forced = orders
        .values()
        .filter(|&&p| {
            let i = grid.index_of(p).unwrap();
            before[i] < after[i]
        })
        .count();
    assert!(forced as u128 > (peak - 1) as u128 * plan.cut.len() as u128);
    forced
}

#[test]
fn three_ferries() {
    // Seven parcel IDs at the pier plus one already at the depot. Walking
    // around costs two extra steps; boarding the middle ferry costs 3.
    let board = Grid::try_from_rows(["...##", ".3...", "...##"]).unwrap();
    let p = Point::new;
    let depot = p(4, 1);
    let mut orders: Orders = (41..48).map(|id| (id, p(0, 1))).collect();
    orders.insert(80, depot);
    let mut monitors = vec![p(1, 0), p(1, 1), p(1, 2)];
    for expected in [3, 7] {
        let planner = LoadSplit::new(&board, depot, &monitors).unwrap();
        let plan = planner.dispatch(&orders).unwrap();
        let forced = check(&board, depot, &monitors, &orders, &plan);
        assert_eq!((plan.peak, forced), (expected, 7));
        println!("\n...##\n.3...\n...##   Depot 9, cells numbered from zero by row.");
        let cells = |points: &[Point]| {
            points
                .iter()
                .map(|&q| board.index_of(q).unwrap())
                .collect::<Vec<_>>()
        };
        println!("Monitor {:?}", cells(&monitors));
        for (id, path) in &plan.routes {
            println!(
                "Parcel {id}: fare {} via {:?}",
                path.cost(),
                cells(path.steps())
            );
        }
        println!(
            "Minimum peak {}. Every cheapest route for {forced} orders touches {:?}; limit {} fits only {}.",
            plan.peak,
            cells(&plan.cut),
            plan.peak - 1,
            (plan.peak - 1) * plan.cut.len()
        );
        monitors.push(p(3, 1));
    }
}

#[test]
fn starts_count_once_and_a_miss_declines_everything() {
    let grid = Grid::try_from_rows(["..#.", "..#."]).unwrap();
    let p = Point::new;
    let depot = p(1, 1);
    let a = p(0, 0);
    let monitors = [depot, a, a];
    let planner = LoadSplit::new(&grid, depot, &monitors).unwrap();
    for orders in [
        Orders::new(),
        Orders::from([(10, depot)]),
        Orders::from([(2, a), (7, a), (10, depot)]),
    ] {
        let plan = planner.dispatch(&orders).unwrap();
        check(&grid, depot, &monitors, &orders, &plan);
        assert_eq!(plan.peak, if orders.len() > 1 { 2 } else { 0 });
    }
    let mut orders = Orders::from([(2, a), (7, p(3, 0))]);
    assert_eq!(
        planner.dispatch(&orders),
        Err(LoadSplitError::NoRepresentableRoute(7))
    );
    for bad in [p(2, 0), p(4, 0)] {
        orders.insert(7, bad);
        assert_eq!(
            planner.dispatch(&orders),
            Err(LoadSplitError::InvalidStart(7))
        );
        assert!(matches!(
            LoadSplit::new(&grid, bad, &[]),
            Err(LoadSplitError::InvalidDepot)
        ));
        assert!(matches!(
            LoadSplit::new(&grid, depot, &[bad]),
            Err(LoadSplitError::InvalidMonitor(_))
        ));
    }
}

#[test]
fn inclusive_overflow_does_not_erase_a_start_or_an_exit() {
    let mut grid = Grid::try_from_rows(["...", ".3.", "..."]).unwrap();
    let p = Point::new;
    let depot = p(2, 1);
    let orders = Orders::from([(7, p(0, 1)), (10, p(0, 1)), (20, p(0, 1))]);
    let monitors = [p(1, 0), p(1, 1), p(1, 2)];
    grid.set_traversal_cost(depot, usize::MAX - 3).unwrap();
    let plan = LoadSplit::new(&grid, depot, &monitors)
        .unwrap()
        .dispatch(&orders)
        .unwrap();
    check(&grid, depot, &monitors, &orders, &plan);
    assert_eq!(plan.peak, 1);
    assert!(
        plan.routes
            .iter()
            .all(|(_, path)| path.cost() == usize::MAX)
    );
    grid.set_traversal_cost(depot, usize::MAX - 2).unwrap();
    assert_eq!(
        LoadSplit::new(&grid, depot, &monitors)
            .unwrap()
            .dispatch(&orders),
        Err(LoadSplitError::NoRepresentableRoute(7))
    );
}

#[test]
fn tied_assignments_stay_put() {
    // Which optimal assignment comes back is part of the answer. The first
    // verified solver gave these. A fully monitored yard with three gaps in
    // its wall needs several limits and many detours.
    let p = Point::new;
    let mut yard = Grid::new(37, 19).unwrap();
    for y in (0..19).filter(|y| ![4, 8, 12].contains(y)) {
        yard.set_cell(p(16, y), crate::Cell::Blocked).unwrap();
    }
    let depot = p(36, 8);
    let tiles = (0..yard.cell_count()).map(|i| yard.point_from_index(i));
    let monitors: Vec<_> = tiles.filter(|&q| yard.is_walkable(q)).collect();
    let planner = LoadSplit::new(&yard, depot, &monitors).unwrap();
    for (shift, want) in [
        (0, (33, 0x3b20_2bda_0d17_f6ec)),
        (3, (27, 0x9b11_97f5_23c3_d9a5)),
        (7, (30, 0xfcbd_18b0_32f8_562d)),
    ] {
        let row = |i: usize| match i + 5 * shift {
            0..55 => 4,
            55..65 => 8,
            _ => 12,
        };
        let orders = (0..80)
            .map(|i| (i as u64, p((i * 11 + shift) % 15, row(i))))
            .collect();
        let plan = planner.dispatch(&orders).unwrap();
        check(&yard, depot, &monitors, &orders, &plan);
        let steps = plan.routes.iter().flat_map(|(_, path)| path.steps());
        let print = steps.chain(&plan.cut).fold(0, |hash: u64, &q| {
            (hash ^ yard.index_of(q).unwrap() as u64).wrapping_mul(0x100_0000_01b3)
        });
        assert_eq!((plan.peak, print), want);
    }
}
