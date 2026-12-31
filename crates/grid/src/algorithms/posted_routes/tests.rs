use super::*;
use crate::Cell;

fn board(rows: &str) -> (Grid, Vec<Point>) {
    let w = rows.split('/').next().unwrap().len();
    let mut grid = Grid::new(w, rows.split('/').count()).unwrap();
    let mut doors = Vec::new();
    for (i, c) in rows.bytes().filter(|&c| c != b'/').enumerate() {
        let p = grid.point_from_index(i);
        match c {
            b'#' => grid.set_cell(p, Cell::Blocked).unwrap(),
            b'A' => doors.push(p),
            b'1'..=b'9' => grid.set_traversal_cost(p, usize::from(c - b'0')).unwrap(),
            _ => panic!("bad cell"),
        }
    }
    (grid, doors)
}

// Play each route from scratch. Charge every arrival, even on shared floor.
fn play(g: &Grid, doors: &[Point], s: Point, t: Point, plan: &BackupRoutes) -> [u128; 2] {
    let mut seen = vec![0u8; g.cell_count()];
    let mut paid = [0; 2];
    for (i, route) in plan.routes.iter().enumerate() {
        assert_eq!(route.first(), Some(&s));
        assert_eq!(route.last(), Some(&t));
        for (j, &p) in route.iter().enumerate() {
            let v = g.index_of(p).unwrap();
            let w = g.traversal_cost(p).unwrap();
            assert_eq!(seen[v] & (1 << i), 0, "not simple");
            assert!(!doors.contains(&p) || seen[v] == 0, "shared door {v}");
            seen[v] |= 1 << i;
            if j > 0 {
                let q = route[j - 1];
                assert_eq!(p.x.abs_diff(q.x) + p.y.abs_diff(q.y), 1);
                paid[i] += w as u128;
            }
        }
    }
    assert_eq!(paid, plan.fares);
    assert_eq!(paid[0] + paid[1], plan.total);
    paid
}

#[test]
fn night_shift() {
    // Before the alarm we can print exactly two maps at the depot. When a
    // door jams, the courier can pick a map but cannot reroute en route.
    for (rows, a, b, expected) in [
        ("1A2/2A1", 0, 5, 8),
        ("7A5/4A2", 0, 5, 15), // The four-coin walk would claim both doors.
        ("11A11/11111", 4, 0, 10),
        ("11A11/11111/1111A/11111", 19, 0, 14),
        (
            "111111111/111111111/111111111/1#11A1111/111111111/111111111/111111111/111111111",
            4,
            67,
            16,
        ),
        ("1A1/2A2/411", 0, 8, 10),
        ("1111111/111A111/111#111", 7, 13, 25),
    ] {
        let (mut g, doors) = board(rows);
        if a == 7 {
            g.set_traversal_cost(Point::new(3, 0), 12).unwrap();
        }
        let s = g.point_from_index(a);
        let t = g.point_from_index(b);
        let posted = BackupRoutes::find(&g, s, t, &doors).unwrap().unwrap();
        let paid = play(&g, &doors, s, t, &posted);
        assert_eq!(posted.total, expected);
        println!("depot {a} to exit {b}: print both maps for {expected} ({paid:?})");
        for route in &posted.routes {
            println!(
                "  {:?}",
                route
                    .iter()
                    .map(|&p| g.index_of(p).unwrap())
                    .collect::<Vec<_>>()
            );
        }
        for &door in &doors {
            g.set_cell(door, Cell::Blocked).unwrap();
            let safe = posted
                .routes
                .iter()
                .position(|path| g.path_is_walkable(path))
                .unwrap();
            println!("  jam {door:?}: take map {}", safe + 1);
            g.set_cell(door, Cell::Open).unwrap();
        }
    }
}

#[test]
fn ferry_tickets_minimize_the_sum_within_each_wallet() {
    let mut grid = Grid::try_from_rows(["1866", "8112", "3591"]).unwrap();
    let doors = [4, 5, 6, 7, 8, 10].map(|i| grid.point_from_index(i));
    let (s, t) = ((0, 0).into(), (3, 2).into());
    assert_eq!(
        BackupRoutes::find_capped(&grid, s, t, &doors, 22, 64),
        Ok(None)
    );
    // At 24 neither the cheapest uncapped pair nor the best-balanced pair wins.
    for (cap, expected) in [
        (23, [20, 23]),
        (24, [18, 24]),
        (25, [18, 24]),
        (26, [13, 26]),
    ] {
        let pair = BackupRoutes::find_capped(&grid, s, t, &doors, cap, 64)
            .unwrap()
            .unwrap();
        let mut paid = play(&grid, &doors, s, t, &pair);
        paid.sort_unstable();
        assert_eq!(paid, expected);
        for door in doors {
            grid.set_cell(door, Cell::Blocked).unwrap();
            assert!(pair.routes.iter().any(|route| grid.path_is_walkable(route)));
            grid.set_cell(door, Cell::Open).unwrap();
        }
    }
}

#[test]
fn capped_fares_can_exceed_a_word_and_reverse_asymmetrically() {
    let (mut grid, _) = board("711");
    let (s, t) = ((0, 0).into(), (2, 0).into());
    let max = usize::MAX as u128;
    grid.set_traversal_cost(t, usize::MAX).unwrap();
    assert_eq!(
        BackupRoutes::find_capped(&grid, s, t, &[], max, 1),
        Ok(None)
    );
    for (from, to, cap, fare) in [
        (s, t, max + 1, max + 1),
        (s, t, u128::MAX, max + 1),
        (t, s, 8, 8),
        (t, t, 0, 0),
    ] {
        let pair = BackupRoutes::find_capped(&grid, from, to, &[], cap, 1)
            .unwrap()
            .unwrap();
        assert_eq!(play(&grid, &[], from, to, &pair), [fare; 2]);
        assert_eq!(pair.routes[0], pair.routes[1]);
    }
    grid.set_traversal_cost((1, 0).into(), usize::MAX).unwrap();
    let query = |cap| BackupRoutes::find_capped(&grid, s, t, &[], cap, 1);
    assert_eq!(query(2 * max - 1), Ok(None));
    let pair = query(2 * max).unwrap().unwrap();
    assert_eq!(play(&grid, &[], s, t, &pair), [2 * max; 2]);
}

#[test]
fn an_uncertified_pair_is_not_a_capped_answer() {
    let (grid, doors) = board("111#111/1A111A1");
    let (s, t) = ((0, 1).into(), (6, 1).into());
    // Each bypass adds two. After finding 10 + 6, the search still has
    // to check the branch that puts one bypass on each card.
    for nodes in [1, 3] {
        assert_eq!(
            BackupRoutes::find_capped(&grid, s, t, &doors, 10, nodes),
            Err(BackupRoutesError::NodeLimit)
        );
    }
    let pair = BackupRoutes::find_capped(&grid, s, t, &doors, 10, 4)
        .unwrap()
        .unwrap();
    play(&grid, &doors, s, t, &pair);
    assert_eq!(pair.total, 16);
    let balanced = BackupRoutes::find_capped(&grid, s, t, &doors, 8, 4)
        .unwrap()
        .unwrap();
    assert_eq!(play(&grid, &doors, s, t, &balanced), [8, 8]);
}

#[test]
fn a_tied_walk_through_a_door_still_needs_a_split() {
    // Going right first can avoid A for the same fare. The selected root
    // walk uses A, even when the wall forces it to enter A from below.
    let (s, t) = ((0, 2).into(), (2, 0).into());
    for rows in ["1A1/111/111", "1A1/#11/111"] {
        let (grid, doors) = board(rows);
        let query = |nodes| BackupRoutes::find_capped(&grid, s, t, &doors, 4, nodes);
        assert_eq!(query(1), Err(BackupRoutesError::NodeLimit));
        let pair = query(2).unwrap().unwrap();
        assert_eq!(play(&grid, &doors, s, t, &pair), [4, 4]);
        assert!(pair.routes[1].contains(&doors[0]));
    }
}

#[test]
fn a_wall_beside_the_endpoint_still_allows_a_door_bypass() {
    let (grid, doors) = board("1#1111/111A11");
    let (s, t) = ((0, 0).into(), (5, 1).into());
    // The six-step walk needs A. The backup must leave the bottom row
    // and come back, even when the first horizontal step is blocked.
    for (from, to) in [(s, t), (t, s)] {
        let query = |cap, nodes| BackupRoutes::find_capped(&grid, from, to, &doors, cap, nodes);
        assert_eq!(query(7, 2), Ok(None));
        assert_eq!(query(8, 1), Err(BackupRoutesError::NodeLimit));
        let pair = query(8, 2).unwrap().unwrap();
        assert_eq!(play(&grid, &doors, from, to, &pair), [8, 6]);
    }
}

#[test]
fn a_detour_can_cross_exactly_at_the_fare_limit() {
    for (rows, s, t, fare) in [
        ("11111/1#111/11#11", (0, 2), (4, 2), 8),
        ("111/1#1/11#/111/111", (2, 0), (2, 4), 8),
        // The only crossing lies below both endpoints, after a forced prefix.
        ("1111#1111/###1#1111/###111###", (0, 0), (8, 1), 11),
    ] {
        let (grid, doors) = board(rows);
        for (from, to) in [(s.into(), t.into()), (t.into(), s.into())] {
            let query = |cap| BackupRoutes::find_capped(&grid, from, to, &doors, cap, 1);
            assert_eq!(query(fare - 1), Ok(None));
            let pair = query(fare).unwrap().unwrap();
            assert_eq!(play(&grid, &doors, from, to, &pair), [fare; 2]);
        }
    }
}

#[test]
fn ordinary_throat_can_be_shared_but_a_marked_one_cannot() {
    let (mut grid, mut doors) = board("##1A1/111#1/##1A1");
    let s = (0, 1).into();
    let t = (4, 1).into();
    let pair = BackupRoutes::find(&grid, s, t, &doors).unwrap().unwrap();
    assert_eq!(play(&grid, &doors, s, t, &pair), [6, 6]);
    doors.push(grid.point_from_index(6));
    assert_eq!(BackupRoutes::find(&grid, s, t, &doors), Ok(None));
    doors.pop();
    grid.set_cell((1, 1).into(), Cell::Blocked).unwrap();
    assert_eq!(BackupRoutes::find(&grid, s, t, &doors), Ok(None));
    grid.set_cell((1, 1).into(), Cell::Open).unwrap();
    grid.set_traversal_cost((1, 1).into(), 7).unwrap();
    doors.clear();
    let pair = BackupRoutes::find(&grid, s, t, &doors).unwrap().unwrap();
    assert_eq!(play(&grid, &doors, s, t, &pair), [12, 12]);
    assert_eq!(pair.routes[0], pair.routes[1]);
}

#[test]
fn wide_totals_and_exact_max_survive() {
    let (mut g, doors) = board("1A/11");
    let s = (0, 0).into();
    let t = (1, 1).into();
    g.set_traversal_cost(s, usize::MAX).unwrap();
    for toll in [usize::MAX - 3, usize::MAX - 2, usize::MAX - 1, usize::MAX] {
        g.set_traversal_cost((0, 1).into(), toll).unwrap();
        let posted = BackupRoutes::find(&g, s, t, &doors).unwrap().unwrap();
        assert_eq!(posted.total, toll as u128 + 3);
        play(&g, &doors, s, t, &posted);
    }
    g.set_traversal_cost(t, usize::MAX).unwrap();
    let posted = BackupRoutes::find(&g, s, t, &doors).unwrap().unwrap();
    assert_eq!(posted.total, 3 * usize::MAX as u128 + 1);
    play(&g, &doors, s, t, &posted);
}

#[test]
fn coincidence_and_declines_are_not_misses() {
    let (grid, doors) = board("1A#");
    let s = (0, 0).into();
    let plan = BackupRoutes::find(&grid, s, s, &doors).unwrap().unwrap();
    assert_eq!(play(&grid, &doors, s, s, &plan), [0, 0]);
    assert_eq!(BackupRoutes::find(&grid, s, s, &[]), Ok(Some(plan)));
    assert_eq!(
        BackupRoutes::find(&grid, doors[0], s, &doors),
        Err(BackupRoutesError::EndpointDoor(0))
    );
    assert_eq!(
        BackupRoutes::find(&grid, s, doors[0], &doors),
        Err(BackupRoutesError::EndpointDoor(0))
    );
    for i in [2, 3, usize::MAX] {
        let p = Point::new(i, 0);
        assert_eq!(
            BackupRoutes::find(&grid, p, s, &doors),
            Err(BackupRoutesError::Endpoint(GridSearchError::InvalidStart {
                point: p
            }))
        );
        assert_eq!(
            BackupRoutes::find(&grid, s, p, &doors),
            Err(BackupRoutesError::Endpoint(GridSearchError::InvalidGoal {
                point: p
            }))
        );
    }
}
