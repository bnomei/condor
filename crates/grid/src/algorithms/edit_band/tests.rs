use super::*;
use crate::AStar;

fn write(x: usize, y: usize, price: usize) -> Write {
    (Point::new(x, y), NonZeroUsize::new(price))
}

// Construct each physical directed edge independently, by coordinates. Relax
// both directions in wide arithmetic without a heap, fields or proxy edges.
fn reference(grid: &Grid, trip: SearchRequest) -> Option<u128> {
    let w = grid.width();
    let mut d = vec![u128::MAX; grid.cell_count()];
    d[trip.start.y * w + trip.start.x] = 0;
    let mut edges = Vec::new();
    for y in 0..grid.height() {
        for x in 0..w {
            let Some(a) = grid.traversal_cost(Point::new(x, y)) else {
                continue;
            };
            for p in [Point::new(x + 1, y), Point::new(x, y + 1)] {
                if let Some(b) = grid.traversal_cost(p) {
                    let (u, v) = (y * w + x, p.y * w + p.x);
                    edges.push((u, v, b as u128));
                    edges.push((v, u, a as u128));
                }
            }
        }
    }
    for _ in 1..d.len() {
        let mut changed = false;
        for &(u, v, toll) in &edges {
            if d[u] != u128::MAX && d[u] + toll < d[v] {
                d[v] = d[u] + toll;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    let cost = d[trip.goal.y * w + trip.goal.x];
    (cost != u128::MAX).then_some(cost)
}

fn check_steps(grid: &Grid, trip: SearchRequest, price: u128, steps: &[Point]) {
    assert_eq!(steps.first(), Some(&trip.start));
    assert_eq!(steps.last(), Some(&trip.goal));
    let mut seen = vec![false; grid.cell_count()];
    let mut total = 0;
    for (i, &p) in steps.iter().enumerate() {
        let toll = grid.traversal_cost(p).unwrap();
        assert!(!std::mem::replace(
            &mut seen[p.y * grid.width() + p.x],
            true
        ));
        if i > 0 {
            let prev = steps[i - 1];
            assert_eq!(p.x.abs_diff(prev.x) + p.y.abs_diff(prev.y), 1);
            total += toll as u128;
        }
    }
    assert_eq!(price, total);
}

fn edited(base: &Grid, batch: &[Write]) -> Grid {
    let mut grid = base.clone();
    for &(p, w) in batch {
        grid.set_cell(
            p,
            if w.is_some() {
                Cell::Open
            } else {
                Cell::Blocked
            },
        )
        .unwrap();
        if let Some(w) = w {
            grid.set_traversal_cost(p, w.get()).unwrap();
        }
    }
    grid
}

// Match the lazy goal field and progress order before checking that a preview
// left no edited tolls or search labels behind.
fn check_scratch(band: &EditBand<'_>) {
    let mut fresh = EditBand::new(band.base, band.trip.start, band.trip.goal).unwrap();
    assert_eq!(band.index.is_some(), fresh.index.is_some());
    if let (Some(used), Some(fresh)) = (&band.index, &mut fresh.index) {
        if used.nodes[used.start].cost[1] != UNMET {
            fresh.flood::<1>(fresh.goal);
        }
        if !used.order.is_empty() {
            fresh.gather(used.settled);
        }
        assert_eq!(used.order, fresh.order);
        assert_eq!(used.nodes, fresh.nodes);
        for (i, &toll) in band.base.traversal_costs().iter().enumerate() {
            let p = band.base.point_from_index(i);
            let open = band.base.is_walkable(p);
            assert_eq!(
                used.nodes[used.cell(p)].toll,
                if open { toll as i32 } else { 0 }
            );
        }
    }
}

fn check(band: &mut EditBand<'_>, batch: &[Write]) -> Option<EditBandRoute> {
    let trip = band.trip;
    let grid = edited(band.base, batch);
    let result = band.preview(batch).unwrap();
    check_scratch(band);
    let expected = reference(&grid, trip);
    assert_eq!(
        result.as_ref().map(|p| p.0),
        expected,
        "{:?} {trip:?} {batch:?}",
        band.base
    );
    if let Some((price, steps)) = &result {
        check_steps(&grid, trip, *price, steps);
    }
    if grid.max_assigned_cost() <= usize::MAX / grid.cell_count() {
        let astar = AStar.search(&grid, trip).unwrap();
        assert_eq!(astar.path().map(|p| p.cost() as u128), expected);
    }
    result
}

#[test]
fn canal_builder_example() {
    // Reopen two gangways onto an abandoned island. Neither alone suffices.
    let base = Grid::try_from_rows(["1111111", "1#####1", "1#121#1", "1#####1"]).unwrap();
    let mut band = EditBand::new(&base, (0, 2).into(), (6, 2).into()).unwrap();
    let (west, east, cut) = (write(1, 2, 1), write(5, 2, 1), write(3, 0, 0));
    assert!(band.index.is_some());
    for (name, changes, expected) in [
        ("base", vec![], Some(10)),
        ("island discount only", vec![write(3, 2, 1)], Some(10)),
        ("west only", vec![west], Some(10)),
        ("east independently", vec![east], Some(10)),
        ("both", vec![west, east], Some(7)),
        ("close old crossing", vec![cut], None),
        (
            "reroute",
            vec![cut, west, east, write(3, 2, 1), write(2, 2, 3)],
            Some(8),
        ),
        ("base again", vec![], Some(10)),
    ] {
        let path = check(&mut band, &changes);
        assert_eq!(path.as_ref().map(|p| p.0), expected);
        let steps: Vec<_> = path
            .iter()
            .flat_map(|p| p.1.iter().map(|q| (q.x, q.y)))
            .collect();
        println!("{name}: price={expected:?} route={steps:?}");
    }
}

#[test]
fn missed_bridges_retreats_and_tied_reroutes() {
    for (rows, changes, expected) in [
        (vec!["151", "194"], vec![write(1, 0, 0)], Some(15)),
        (vec!["111", "313"], vec![write(1, 0, 0)], Some(8)),
        (
            vec!["111", "393"],
            vec![write(1, 0, 0), write(1, 1, 0)],
            None,
        ),
        (vec!["1441", "1111"], vec![write(1, 0, 1)], Some(5)),
        (
            vec!["1441", "1111"],
            vec![write(1, 0, 1), write(2, 0, 1)],
            Some(3),
        ),
        (
            vec!["1211##1", "1##1##1", "1#111#1", "1#7#9#1", "1111111"],
            vec![write(1, 2, 1), write(5, 2, 1)],
            Some(10),
        ),
    ] {
        let grid = Grid::try_from_rows(rows).unwrap();
        let (a, b) = (Point::new(0, 0), Point::new(grid.width() - 1, 0));
        for (s, g) in [(a, b), (b, a)] {
            let mut band = EditBand::new(&grid, s, g).unwrap();
            assert_eq!(check(&mut band, &changes).map(|p| p.0), expected);
        }
    }
    let mut grid = Grid::try_from_rows(["1111", "4111"]).unwrap();
    for y in 0..2 {
        grid.set_traversal_cost(Point::new(1 + y, y), 10).unwrap();
    }
    for (s, g) in [((0, 0), (3, 0)), ((3, 0), (0, 0))] {
        let mut band = EditBand::new(&grid, s.into(), g.into()).unwrap();
        assert_eq!(
            check(&mut band, &[write(2, 0, 0), write(1, 0, 1)])
                .unwrap()
                .0,
            14
        );
    }
    let grid = Grid::new(3, 2).unwrap();
    let mut band = EditBand::new(&grid, (0, 0).into(), (2, 1).into()).unwrap();
    let before = check(&mut band, &[]).unwrap();
    let after = check(&mut band, &[(before.1[1], None)]).unwrap();
    assert_eq!(before.0, after.0);
    assert_ne!(before.1, after.1);

    // Closing the gate leaves two cheapest crossings. The first board has
    // one at the start; the second has a costlier crossing above the tied pair.
    for (rows, s, g, gate) in [
        (&["191", "191", "112"][..], (0, 1), (2, 0), (1, 2)),
        (&["181", "192", "182", "111"][..], (0, 3), (2, 1), (1, 3)),
    ] {
        let grid = Grid::try_from_rows(rows).unwrap();
        let mut band = EditBand::new(&grid, s.into(), g.into()).unwrap();
        check(&mut band, &[write(gate.0, gate.1, 0)]);
    }
}

#[test]
fn a_far_wall_shuts_the_goal_in_until_a_gate_opens() {
    let mut grid = Grid::new(90, 40).unwrap();
    for y in (0..40).filter(|&y| y != 15) {
        for x in [10, 80] {
            grid.set_cell(Point::new(x, y), Cell::Blocked).unwrap();
        }
    }
    // Moving the west gate leaves much ground to search before the east wall.
    let shut = [write(10, 15, 0), write(10, 38, 1), write(80, 15, 0)];
    for (s, g) in [((0, 15), (89, 15)), ((89, 15), (0, 15))] {
        let mut band = EditBand::new(&grid, s.into(), g.into()).unwrap();
        assert_eq!(check(&mut band, &shut), None);
        let mut open = shut.to_vec();
        open.push(write(80, 2, 1));
        assert_eq!(check(&mut band, &open).unwrap().0, 89 + 23 + 36 + 13);
        assert_eq!(check(&mut band, &[]).unwrap().0, 89);
    }
}

#[test]
fn rejected_and_repeated_shortcuts_do_not_change_an_indexed_base() {
    let mut grid = Grid::try_from_rows(["79991", "14561"]).unwrap();
    let (s, t) = ((0, 0).into(), (4, 0).into());
    grid.set_cell((2, 0).into(), Cell::Blocked).unwrap();
    grid.index_reachability();
    let original = grid.clone();
    let mut band = EditBand::new(&grid, s, t).unwrap();
    let shortcut = [write(1, 0, 1), write(2, 0, 1), write(3, 0, 1)];
    for _ in 0..3 {
        assert_eq!(check(&mut band, &shortcut).unwrap().0, 4);
        let mut rejected = shortcut.to_vec();
        rejected.extend([write(2, 0, usize::MAX), (t, None)]);
        assert_eq!(
            band.preview(&rejected),
            Err(EditBandError::Endpoint(GridSearchError::InvalidGoal {
                point: t
            }))
        );
        check_scratch(&band);
        rejected.push(write(5, 1, 1));
        assert_eq!(
            band.preview(&rejected),
            Err(EditBandError::Edit(GridEditError::OutOfBounds {
                point: (5, 1).into(),
                width: 5,
                height: 2
            }))
        );
        assert_eq!(check(&mut band, &[]).unwrap().0, 18);
        let mut last = shortcut.to_vec();
        last.extend([(t, None), write(4, 0, 3), write(2, 0, 2)]);
        assert_eq!(check(&mut band, &last).unwrap().0, 7);
        assert_eq!(check(&mut band, &[(Point::new(2, 1), None)]), None);
    }
    assert_eq!(grid, original);
}

#[test]
fn resets_rejections_and_wide_routes() {
    let grid = Grid::try_from_rows(["8#3"]).unwrap();
    let (s, t) = (Point::new(0, 0), Point::new(2, 0));
    let mut band = EditBand::new(&grid, s, t).unwrap();
    let open = write(1, 0, 4);
    assert_eq!(check(&mut band, &[open]).unwrap().0, 7);
    assert_eq!(check(&mut band, &[]), None);
    assert!(matches!(
        band.preview(&[open, write(3, 0, 1)]),
        Err(EditBandError::Edit(GridEditError::OutOfBounds { .. }))
    ));
    assert_eq!(
        band.preview(&[open, (t, None), (s, None)]),
        Err(EditBandError::Endpoint(GridSearchError::InvalidStart {
            point: s
        }))
    );
    assert_eq!(
        band.preview(&[(t, None)]),
        Err(EditBandError::Endpoint(GridSearchError::InvalidGoal {
            point: t
        }))
    );
    assert_eq!(check(&mut band, &[]), None);
    assert!(matches!(
        EditBand::new(&grid, s, (1, 0).into()),
        Err(GridSearchError::InvalidGoal { .. })
    ));
    let grid = Grid::new(3, 1).unwrap();
    let mut same = EditBand::new(&grid, s, s).unwrap();
    assert_eq!(check(&mut same, &[write(0, 0, 9)]).unwrap().0, 0);
    let mut band = EditBand::new(&grid, s, t).unwrap();
    for toll in [
        LIMIT / 3,
        LIMIT / 3 + 1,
        usize::MAX - 2,
        usize::MAX - 1,
        usize::MAX,
    ] {
        assert_eq!(
            check(&mut band, &[write(1, 0, toll)]).unwrap().0,
            toll as u128 + 1
        );
    }
    let changes = [write(1, 0, 0), open, write(2, 0, 9), write(0, 0, 7)];
    assert_eq!(check(&mut band, &changes).unwrap().0, 13);
    assert_eq!(check(&mut band, &[open; 17]).unwrap().0, 5);
    assert_eq!(check(&mut band, &[]).unwrap().0, 2);
    let wide = [write(1, 0, usize::MAX), write(2, 0, usize::MAX)];
    let price = check(&mut band, &wide).unwrap().0;
    assert_eq!(price, 2 * usize::MAX as u128);
    let expensive = edited(&grid, &wide);
    let mut band = EditBand::new(&expensive, s, t).unwrap();
    assert_eq!(check(&mut band, &[(Point::new(1, 0), None)]), None);
    assert_eq!(check(&mut band, &[]).unwrap().0, price);
    assert_eq!(check(&mut band, &changes).unwrap().0, 13);
}

#[test]
fn all_small_snapshots_and_seeded_sessions() {
    let small = |mut code: usize| {
        let mut edits = vec![write(0, 0, 2), write(2, 1, 9)];
        for i in 1..5 {
            edits.push(write(i % 3, i / 3, [0, 1, 5][code % 3]));
            code /= 3;
        }
        edits
    };
    for code in 0..81 {
        let grid = edited(&Grid::new(3, 2).unwrap(), &small(code));
        for (s, t) in [((0, 0), (2, 1)), ((2, 1), (0, 0))] {
            let mut band = EditBand::new(&grid, s.into(), t.into()).unwrap();
            for next in 0..81 {
                check(&mut band, &small(next));
            }
        }
    }
    let mut seed = 0x216e_2ed1_19ce_4d31u64;
    let mut draw = |n: usize| {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (seed >> 32) as usize % n
    };
    for _ in 0..160 {
        let (w, h) = (3 + draw(7), 2 + draw(6));
        let mut grid = Grid::new(w, h).unwrap();
        let random = |draw: &mut dyn FnMut(usize) -> usize, n| -> Vec<_> {
            (0..n)
                .map(|_| write(draw(w), draw(h), [0, 0, 1, 1, 2, 5, 11, 35][draw(8)]))
                .collect()
        };
        grid = edited(&grid, &random(&mut draw, w * h * 2));
        let (s, t) = (Point::new(draw(w), draw(h)), Point::new(draw(w), draw(h)));
        for p in [s, t] {
            grid.set_cell(p, Cell::Open).unwrap();
        }
        let mut band = EditBand::new(&grid, s, t).unwrap();
        for _ in 0..64 {
            let n = 1 + draw(15);
            let mut edits = random(&mut draw, n);
            edits.retain(|&(p, toll)| toll.is_some() || (p != s && p != t));
            check(&mut band, &edits);
        }
    }
}
