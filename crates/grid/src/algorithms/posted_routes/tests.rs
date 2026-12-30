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
