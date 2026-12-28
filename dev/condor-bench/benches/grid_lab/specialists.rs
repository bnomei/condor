//! `just bench-grid-lab specialists`: one iteration is a batch of proposals.
//! Authored inputs (including saved pins) exist before the editor session.
//! All assertions run before timing, including in the lane's `--test` mode.

use std::{hint::black_box, num::NonZeroUsize};

use condor::{
    AStar, Cell, DoorAtlas, EditBand, Grid, Path, Pathfinder, Point, RoutePin, RoutePinError,
    RoutePins, RoutePost, SearchOutcome, SearchRequest, TollWindows,
};
use criterion::Criterion;

pub(super) fn run(c: &mut Criterion) {
    crossings(c);
    pins(c);
    tolls(c);
}

fn prepared<T>(c: &mut Criterion, name: &str, build: impl Fn() -> T, batch: impl Fn(&mut T)) {
    c.bench_function(&format!("{name}/session"), |b| {
        b.iter(|| batch(&mut build()))
    });
    let mut state = build();
    c.bench_function(&format!("{name}/reuse"), |b| b.iter(|| batch(&mut state)));
}

// Consume the price and walk the route as a caller drawing each segment would.
fn draw(price: u128, steps: &[Point]) {
    black_box(price);
    for segment in steps.windows(2) {
        black_box(segment);
    }
}

fn show(path: Option<&Path>) {
    if let Some(path) = black_box(path) {
        draw(path.cost() as u128, path.steps());
    }
}

fn search(grid: &Grid, start: Point, goal: Point) -> Option<Path> {
    match AStar.search(grid, SearchRequest::new(start, goal)).unwrap() {
        SearchOutcome::Found { path, .. } => Some(path),
        SearchOutcome::NoPath { .. } => None,
        _ => unreachable!(),
    }
}

fn trial(base: &Grid, writes: impl IntoIterator<Item = (Point, Option<NonZeroUsize>)>) -> Grid {
    let mut grid = base.clone();
    for (cell, toll) in writes {
        if let Some(price) = toll {
            grid.set_cell(cell, Cell::Open).unwrap();
            grid.set_traversal_cost(cell, price.get()).unwrap();
        } else {
            grid.set_cell(cell, Cell::Blocked).unwrap();
        }
    }
    grid
}

fn crossings(c: &mut Criterion) {
    // Two gates in a canal wall. A road stroke can also open a new crossing.
    let base = condor::grid![
        "....#....",
        ".........",
        "....#....",
        ".........",
        "....#...."
    ]
    .unwrap();
    let [start, goal] = [0, 8].map(|x| Point::new(x, 2));
    let [north, wall, south] = [1, 2, 3].map(|y| Point::new(4, y));
    let gates = [north, south];
    let [open, toll] = [1, 4].map(NonZeroUsize::new);
    let states = [
        [open, open],
        [None, toll],
        [toll, open],
        [None, None],
        [open, None],
    ];
    let atlas = || DoorAtlas::new(black_box(&base), start, goal, &gates).unwrap();
    let fresh = |state| search(&trial(&base, gates.into_iter().zip(state)), start, goal);
    let doors = atlas();
    for state in states {
        assert_eq!(doors.query(&state).unwrap(), fresh(state)); // includes A* tie order
    }
    prepared(c, "door-atlas", atlas, |doors| {
        for state in black_box(&states) {
            show(doors.query(state).unwrap().as_ref());
        }
    });
    c.bench_function("door-atlas/fresh-astar", |b| {
        b.iter(|| {
            for &state in black_box(&states) {
                show(fresh(state).as_ref());
            }
        })
    });

    let strokes: &[&[_]] = &[
        &[(wall, toll), (wall, open)],
        &[(north, None), (south, toll)],
        &[(north, None), (south, None)],
        &[(north, None), (wall, open), (south, None)],
        &[],
    ];
    let band = || EditBand::new(black_box(&base), start, goal).unwrap();
    let mut editor = band();
    for &stroke in strokes {
        let grid = trial(&base, stroke.iter().copied());
        let expected = search(&grid, start, goal);
        let route = editor.preview(stroke).unwrap();
        // All authored fares fit usize. Tied steps need not match A*.
        assert_eq!(
            route.as_ref().map(|r| r.0),
            expected.map(|p| p.cost() as u128)
        );
        if let Some((price, steps)) = route {
            assert_eq!((steps[0], steps[steps.len() - 1]), (start, goal));
            assert!(grid.path_is_walkable(&steps));
            let paid: u128 = steps[1..]
                .iter()
                .map(|&p| grid.traversal_cost(p).unwrap() as u128)
                .sum();
            assert_eq!(paid, price);
        }
    }
    prepared(c, "edit-band", band, |editor| {
        for &stroke in black_box(strokes) {
            if let Some((price, steps)) = black_box(editor.preview(stroke).unwrap()) {
                draw(price, &steps);
            }
        }
    });
    c.bench_function("edit-band/fresh-astar", |b| {
        b.iter(|| {
            for &stroke in black_box(strokes) {
                let grid = trial(&base, stroke.iter().copied());
                show(search(&grid, start, goal).as_ref());
            }
        })
    });
}

fn pins(c: &mut Criterion) {
    let grid = condor::grid![".....", ".#.#.", "....."].unwrap();
    let [start, goal] = [0, 4].map(|x| Point::new(x, 1));
    let towers = [1, 3].map(|x| RoutePost {
        key: x as u64,
        generation: 1,
        cell: Point::new(x, 1),
    });
    let live = |key| towers.iter().copied().find(|t| t.key == key);
    // The only six-step walks go entirely north or entirely south. Changing
    // sides between the towers needs two more steps, so mixed picks conflict.
    let walks = [0, 2].map(|y| {
        Path::from_steps(vec![
            start,
            Point::new(0, y),
            Point::new(1, y),
            Point::new(2, y),
            Point::new(3, y),
            Point::new(4, y),
            goal,
        ])
        .unwrap()
    });
    let [n, s] = walks
        .each_ref()
        .map(|path| towers.map(|t| RoutePin::pick(&grid, t, path).unwrap()));
    let choices = [n, s, [n[0], s[1]], [s[0], n[1]]];
    let build = || RoutePins::new(black_box(&grid), start, goal).unwrap();
    let trip = build();
    for (i, choice) in choices.iter().enumerate() {
        let answer = trip.query(choice, live);
        assert_eq!(answer, build().query(choice, live));
        if let Some(walk) = walks.get(i) {
            assert_eq!(answer.as_ref(), Ok(walk));
        } else {
            assert!(matches!(
                answer,
                Err(RoutePinError::Conflict { price: 6, .. })
            ));
        }
    }
    let query = |trip: &RoutePins<'_>, choice: &[RoutePin]| match trip.query(choice, live) {
        Ok(path) => show(Some(&path)),
        Err(reason) => {
            black_box(reason);
        }
    };
    prepared(c, "route-pins", build, |trip| {
        for choice in black_box(&choices) {
            query(trip, choice);
        }
    });
    c.bench_function("route-pins/rebuild-per-choice", |b| {
        b.iter(|| {
            for choice in black_box(&choices) {
                query(&build(), choice);
            }
        })
    });
}

fn tolls(c: &mut Criterion) {
    let grid = condor::grid![".....", ".###.", "....."].unwrap();
    let [depot, goal] = [0, 4].map(|x| Point::new(x, 1));
    let [north, south] = [0, 2].map(|y| Point::new(2, y));
    let proposals = [(south, 2), (north, 2), (goal, 3), (south, 4)]
        .map(|(cell, price)| (cell, NonZeroUsize::new(price).unwrap()));
    let windows = || TollWindows::new(black_box(&grid), goal).unwrap();
    let orders = || {
        (0..grid.cell_count())
            .map(|i| grid.point_from_index(i))
            .filter(|&p| grid.is_walkable(p))
            .map(|p| search(&grid, p, goal).unwrap())
            .collect::<Vec<_>>()
    };
    // Return one affected start or the repriced depot route. Compare steps,
    // not fares: an unchanged order can still cost more. Scan every open start.
    let check = |old: &[Path], cell, price| {
        let edited = trial(&grid, [(cell, Some(price))]);
        let mut warning = None;
        let mut route = None;
        for order in old {
            let start = order.start();
            let new = search(&edited, start, goal).unwrap();
            if new.steps() != order.steps() {
                warning.get_or_insert(start);
            }
            if start == depot {
                route = Some(new);
            }
        }
        warning.map_or_else(|| Ok(route.unwrap()), Err)
    };
    let index = windows();
    let old = orders();
    for ((cell, price), safe) in proposals.into_iter().zip([true, false, true, false]) {
        let slider = index.slider(cell).unwrap();
        let expected = check(&old, cell, price);
        assert_eq!(expected.is_ok(), safe);
        assert_eq!(slider.prices().contains(&price.get()), safe);
        let edited = trial(&grid, [(cell, Some(price))]);
        match slider.preview(price) {
            Ok(preview) => {
                assert_eq!(preview.query(depot).unwrap(), Some(expected.unwrap()));
                for order in &old {
                    let p = order.start();
                    assert_eq!(preview.query(p).unwrap(), search(&edited, p, goal));
                }
            }
            Err(p) => {
                assert!(!safe);
                assert_ne!(
                    search(&grid, p, goal).unwrap().steps(),
                    search(&edited, p, goal).unwrap().steps()
                );
            }
        }
    }
    let display = |result: Result<Path, Point>| match result {
        Ok(path) => show(Some(&path)),
        Err(start) => {
            black_box(start);
        }
    };
    prepared(c, "toll-windows", windows, |index| {
        for &(cell, price) in black_box(&proposals) {
            display(
                index
                    .slider(cell)
                    .unwrap()
                    .preview(price)
                    .map(|preview| preview.query(depot).unwrap().unwrap()),
            );
        }
    });
    prepared(c, "toll-windows/all-starts-astar", orders, |old| {
        for &(cell, price) in black_box(&proposals) {
            display(check(old, cell, price));
        }
    });
}
