//! Grid routing, editing and dispatch for `just bench-grid-lab specialists`.
//! Fixture setup (including saved pins and issued orders) and expected-result
//! checks run outside the timed loops. `--test` runs the checks without
//! collecting timings.

use std::{collections::BTreeMap, hint::black_box, num::NonZeroUsize};

use condor::{
    AStar, AllOptimalPaths, BackupRoutes, BackupRoutesError, CanonicalAStarField, Cell, DetourRank,
    Dijkstra, DoorAtlas, DoorCuts, DoorCutsError, DoorVisits, EditBand, FareCount, FareError,
    FareLimits, FareMenu, Grid, LoadSplit, LoadSplitError, Path, Pathfinder, Point,
    RepairableAStarField, RouteClasses, RoutePin, RoutePinError, RoutePins, RoutePost,
    SearchBudget, SearchOutcome, SearchRequest, SearchResult, ShortestPathCount, TerrainSkeleton,
    TollWindows, TurnBudget, TurnBudgetError, TwoStepDetours, YenKShortest,
};
use criterion::Criterion;

#[path = "clearance.rs"]
mod clearance;
#[path = "mapf.rs"]
mod mapf;
#[path = "shortcuts.rs"]
mod shortcuts;

pub(super) fn run(c: &mut Criterion) {
    patrol(c);
    turn_budget(c);
    backup_routes(c);
    crossings(c);
    terrain_skeleton(c);
    pins(c);
    tolls(c);
    depot(c);
    repairs(c);
    door_visits(c);
    cheapest_walks(c);
    exact_fares(c);
    route_classes(c);
    two_step_detours(c);
    mapf::run(c);
    shortcuts::run(c);
    clearance::run(c);
}

// `session` builds and drops state once per timed batch. `reuse` builds once
// outside the loop and preserves mutations, including caches, across batches.
fn prepared<T>(c: &mut Criterion, name: &str, build: impl Fn() -> T, batch: impl Fn(&mut T)) {
    c.bench_function(&format!("{name}/session"), |b| {
        b.iter(|| batch(&mut build()))
    });
    let mut state = build();
    c.bench_function(&format!("{name}/reuse"), |b| b.iter(|| batch(&mut state)));
}

// Route playback includes reading the price and every segment, not rendering.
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
    edit(&mut grid, writes);
    grid
}

fn edit(grid: &mut Grid, writes: impl IntoIterator<Item = (Point, Option<NonZeroUsize>)>) {
    for (cell, toll) in writes {
        if let Some(price) = toll {
            grid.set_cell(cell, Cell::Open).unwrap();
            grid.set_traversal_cost(cell, price.get()).unwrap();
        } else {
            grid.set_cell(cell, Cell::Blocked).unwrap();
        }
    }
}

fn patrol(c: &mut Criterion) {
    // Three loopless routes: two tied detours and a shorter, costlier road.
    let mut grid = condor::grid!["#.....#", "#.###.#", ".......", "#.###.#", "#.....#"].unwrap();
    let [start, toll, goal] = [0, 3, 6].map(|x| Point::new(x, 2));
    grid.set_traversal_cost(toll, 7).unwrap();
    let request = SearchRequest::new(start, goal);
    let first = || {
        Dijkstra
            .search(black_box(&grid), black_box(request))
            .unwrap()
    };
    let ranked = |k| {
        YenKShortest { k }
            .k_shortest(black_box(&grid), black_box(request))
            .unwrap()
    };
    let reference = first();
    let mut visits = 0;
    for k in 1..=3 {
        let result = ranked(k);
        let paths = result.path().unwrap();
        assert_eq!(paths.first(), reference.path());
        assert_eq!(paths.len(), k);
        assert!(result.visited_nodes() > visits);
        visits = result.visited_nodes();
        for (i, path) in paths.iter().enumerate() {
            let steps = path.steps();
            assert_eq!((path.start(), path.goal()), (start, goal));
            assert!(grid.path_is_walkable(steps));
            assert!(
                steps
                    .iter()
                    .enumerate()
                    .all(|(j, p)| !steps[..j].contains(p))
            );
            assert!(!paths[..i].contains(path));
            let paid: usize = steps[1..]
                .iter()
                .map(|&p| grid.traversal_cost(p).unwrap())
                .sum();
            assert_eq!(path.cost(), paid);
            assert_eq!(paid, [10, 10, 12][i]);
        }
    }

    // Closing the junction disconnects the trip. Closing one door on each
    // detour raises its price. The toll itself belongs to no minimal cut.
    let doors = [(2, 0), (4, 4), (1, 2), (3, 2), (4, 0), (2, 4)].map(|(x, y)| Point::new(x, y));
    let find = |limit| {
        DoorCuts::find(black_box(&grid), start, goal, black_box(&doors), limit).map(Option::unwrap)
    };
    let previews = |limit| {
        let mut band = EditBand::new(black_box(&grid), start, goal).unwrap();
        let doors = black_box(&doors);
        let price = band.preview(&[]).unwrap().unwrap().0;
        let mut cuts = DoorCuts {
            price,
            singles: Vec::new(),
            pairs: Vec::new(),
        };
        let mut cuts_trip =
            |writes: &[_]| band.preview(writes).unwrap().is_none_or(|(p, _)| p > price);
        let mut remaining = Vec::new();
        for (i, &door) in doors.iter().enumerate() {
            if cuts_trip(&[(door, None)]) {
                cuts.singles.push(i);
                continue;
            }
            for &j in &remaining {
                if cuts_trip(&[(doors[j], None), (door, None)]) {
                    if cuts.pairs.len() == limit {
                        return Err(DoorCutsError::PairLimit);
                    }
                    cuts.pairs.push([j, i]);
                }
            }
            remaining.push(i);
        }
        Ok(cuts)
    };
    let expected = DoorCuts {
        price: 10,
        singles: vec![2],
        pairs: vec![[0, 1], [0, 5], [1, 4], [4, 5]],
    };
    let limit = expected.pairs.len();
    let solvers = [
        ("find", &find as &dyn Fn(usize) -> _),
        ("edit-band", &previews),
    ];
    for (_, solve) in solvers {
        assert_eq!(solve(limit - 1), Err(DoorCutsError::PairLimit));
        let mut result = solve(limit).unwrap();
        result.pairs.sort_unstable(); // Sweep order isn't part of the answer.
        assert_eq!(result, expected);
    }

    // Dijkstra returns one route. Each Yen timing covers a fresh search for
    // all k routes, the visit count and playback of every returned segment.
    c.bench_function("yen/dijkstra", |b| {
        b.iter(|| {
            let result = first();
            black_box(result.visited_nodes());
            show(result.path());
        })
    });
    for k in 1..=3 {
        c.bench_function(&format!("yen/k{k}"), |b| {
            b.iter(|| {
                let result = ranked(k);
                black_box(result.visited_nodes());
                for path in result.path().unwrap() {
                    show(Some(path));
                }
            })
        });
    }
    // Both methods include setup and owned output. `limit-retry` includes
    // the failed call and a fresh search with the larger limit.
    for (name, solve) in solvers {
        c.bench_function(&format!("door-cuts/{name}/session"), |b| {
            b.iter(|| solve(limit).unwrap())
        });
        c.bench_function(&format!("door-cuts/{name}/limit-retry"), |b| {
            b.iter(|| {
                black_box(solve(limit - 1).unwrap_err());
                solve(limit).unwrap()
            })
        });
    }
}

fn checked_fare(grid: &Grid, start: Point, goal: Point, steps: &[Point]) -> u128 {
    assert_eq!((steps[0], steps[steps.len() - 1]), (start, goal));
    assert!(grid.path_is_walkable(steps));
    assert!(steps.windows(2).all(|w| w[0] != w[1]));
    steps[1..]
        .iter()
        .map(|&p| grid.traversal_cost(p).unwrap() as u128)
        .sum()
}

fn turn_budget(c: &mut Criterion) {
    let grid = condor::grid!["1161", "2112"].unwrap();
    let (start, goal) = (Point::new(0, 0), Point::new(3, 0));
    let discount = [(Point::new(2, 0), NonZeroUsize::new(5))];
    let build = |cap| TurnBudget::build(black_box(&grid), start, goal, black_box(cap));
    let menu = || build(64).unwrap();
    let cheapest = || search(black_box(&grid), start, goal).unwrap();
    let score = |map: &Grid, path: Path| {
        let steps = path.steps();
        assert_eq!(checked_fare(map, start, goal, steps), path.cost() as u128);
        let heading = |a: Point, b: Point| (b.x.cmp(&a.x), b.y.cmp(&a.y));
        let bends = steps
            .windows(3)
            .filter(|w| heading(w[0], w[1]) != heading(w[1], w[2]))
            .count();
        (path.cost(), bends)
    };

    // DRRRU cannot minimize fare plus a fixed fee per bend: it needs a fee
    // of at least 1 to match or beat RDRRU and at most 1/2 to match or beat RRR.
    assert_eq!(score(&grid, cheapest()), (6, 3));
    assert_eq!(build(1).unwrap_err(), TurnBudgetError::LabelLimit);
    let trip = menu();
    let choices = [(6, 3), (7, 2), (8, 0)];
    assert!(trip.breakpoints().eq(choices));
    let wallets = [5, 6, 7, 8, 7, 6, 9];
    for wallet in wallets {
        let expected = choices.into_iter().rfind(|&(price, _)| price <= wallet);
        assert_eq!(
            trip.route(wallet).unwrap().map(|p| score(&grid, p)),
            expected
        );
    }
    let edited = trial(&grid, discount);
    let rebuilt = TurnBudget::build(&edited, start, goal, 64).unwrap();
    assert!(rebuilt.breakpoints().eq([(6, 3), (7, 0)]));
    assert_eq!(score(&edited, rebuilt.route(7).unwrap().unwrap()), (7, 0));

    // A* minimizes fare alone. The sweep queries all budgets, including
    // repeats and one below the minimum, and traverses each returned path.
    let play =
        |trip: &TurnBudget<'_>, wallet| show(trip.route(black_box(wallet)).unwrap().as_ref());
    c.bench_function("turn-budget/astar-cheapest", |b| {
        b.iter(|| show(Some(&cheapest())))
    });
    c.bench_function("turn-budget/build", |b| b.iter(menu));
    c.bench_function("turn-budget/one", |b| b.iter(|| play(&menu(), 7)));
    prepared(c, "turn-budget/sweep", menu, |trip| {
        for wallet in wallets {
            play(trip, wallet);
        }
    });
    c.bench_function("turn-budget/rebuild-per-wallet", |b| {
        b.iter(|| {
            for wallet in wallets {
                play(&menu(), wallet);
            }
        })
    });
    c.bench_function("turn-budget/limit-retry", |b| {
        b.iter(|| {
            black_box(build(1).unwrap_err());
            play(&menu(), 7);
        })
    });
    c.bench_function("turn-budget/reprice", |b| {
        b.iter(|| {
            let edited = trial(black_box(&grid), discount);
            play(&TurnBudget::build(&edited, start, goal, 64).unwrap(), 7);
        })
    });
}

fn backup_routes(c: &mut Criterion) {
    let grid = condor::grid!["715", "412"].unwrap();
    let (start, goal) = (Point::new(0, 0), Point::new(2, 1));
    let doors = [Point::new(1, 0), Point::new(1, 1)];
    let duplicate = [doors[0]; 2];
    let find = |map: &Grid, marked: &[Point]| {
        BackupRoutes::find(black_box(map), start, goal, black_box(marked))
    };
    let cheapest = || search(black_box(&grid), start, goal).unwrap();
    let ranked = || {
        YenKShortest { k: 2 }
            .k_shortest(black_box(&grid), SearchRequest::new(start, goal))
            .unwrap()
    };
    let cuts = || {
        DoorCuts::find(black_box(&grid), start, goal, black_box(&doors), 1)
            .unwrap()
            .unwrap()
    };

    // The cost-4 walk uses both doors. Yen's next walk shares the south door.
    // Closing either alone raises the minimum without disconnecting the grid.
    let one = cheapest();
    assert_eq!(one.cost(), 4);
    assert_eq!(checked_fare(&grid, start, goal, one.steps()), 4);
    assert!(doors.iter().all(|p| one.steps().contains(p)));
    assert!(search(&trial(&grid, doors.map(|p| (p, None))), start, goal).is_none());
    let two = ranked();
    let paths = two.path().unwrap();
    assert_eq!(paths.len(), 2);
    for (path, price) in paths.iter().zip([4, 7]) {
        assert_eq!(path.cost(), price);
        assert_eq!(
            checked_fare(&grid, start, goal, path.steps()),
            price as u128
        );
        assert!(path.steps().contains(&doors[1]));
    }
    assert_eq!(
        cuts(),
        DoorCuts {
            price: 4,
            singles: vec![0, 1],
            pairs: vec![]
        }
    );

    let show_pair = |pair: Option<BackupRoutes>| {
        if let Some(pair) = black_box(pair) {
            black_box(pair.total);
            for (fare, route) in pair.fares.into_iter().zip(&pair.routes) {
                draw(fare, route);
            }
        }
    };
    let blocked = trial(&grid, [(Point::new(0, 1), None)]); // north is unavoidable
    let high = [(goal, NonZeroUsize::new(usize::MAX))];
    let edited = trial(&grid, high);
    let max = usize::MAX as u128;
    assert_eq!(
        find(&grid, &duplicate),
        Err(BackupRoutesError::DuplicateDoor(1))
    );
    for (case, map, marked, expected) in [
        ("both", &grid, &doors[..], Some([7, 8])),
        ("shared-south", &grid, &doors[..1], Some([4, 7])),
        ("identical", &grid, &doors[..0], Some([4, 4])),
        ("no-pair", &blocked, &doors[..], None),
        ("wide", &edited, &doors[..], Some([max + 5, max + 6])),
    ] {
        let solve = || find(map, marked).unwrap();
        let pair = solve();
        assert_eq!(pair.is_some(), expected.is_some());
        if let (Some(pair), Some(fares)) = (pair, expected) {
            for (fare, route) in pair.fares.into_iter().zip(&pair.routes) {
                assert_eq!(checked_fare(map, start, goal, route), fare);
            }
            let mut actual = pair.fares;
            actual.sort_unstable();
            assert_eq!(actual, fares);
            assert_eq!(pair.total, fares[0] + fares[1]);
            if marked.is_empty() {
                assert_eq!(pair.routes[0], pair.routes[1]); // unique cheapest walk
            } else if marked.len() == 1 {
                assert!(pair.routes.iter().all(|r| r.contains(&doors[1])));
            }
            for &door in marked {
                let closed = trial(map, [(door, None)]);
                assert!(pair.routes.iter().any(|r| closed.path_is_walkable(r)));
            }
        }
        c.bench_function(&format!("backup-routes/{case}"), |b| {
            b.iter(|| show_pair(solve()))
        });
    }
    c.bench_function("backup-routes/duplicate-retry", |b| {
        b.iter(|| {
            black_box(find(&grid, &duplicate).unwrap_err());
            show_pair(find(&grid, &doors).unwrap());
        })
    });
    c.bench_function("backup-routes/reprice", |b| {
        b.iter(|| {
            show_pair(find(&trial(black_box(&grid), high), &doors).unwrap());
        })
    });
    c.bench_function("backup-routes/astar-cheapest", |b| {
        b.iter(|| show(Some(&cheapest())))
    });
    c.bench_function("backup-routes/yen-two", |b| {
        b.iter(|| {
            for path in ranked().path().unwrap() {
                show(Some(path));
            }
        })
    });
    c.bench_function("backup-routes/door-cuts", |b| b.iter(cuts));

    let ferry = condor::grid!["1866", "8112", "3591"].unwrap();
    let gates = [4, 5, 6, 7, 8, 10].map(|i| ferry.point_from_index(i));
    let port = Point::new(3, 2);
    // The uncapped minimum includes a fare of 26. A per-route cap of 24
    // permits a total of 42; lowering the cap to 23 raises the minimum to 43.
    let uncapped = BackupRoutes::find(&ferry, start, port, &gates)
        .unwrap()
        .unwrap();
    assert_eq!(uncapped.total, 39);
    assert!(uncapped.fares.contains(&26));
    let retry =
        |nodes| BackupRoutes::find_capped(black_box(&ferry), start, port, &gates, 24, nodes);
    for nodes in [0, 1] {
        assert_eq!(retry(nodes), Err(BackupRoutesError::NodeLimit));
    }
    c.bench_function("backup-routes/capped/limit-retry", |b| {
        b.iter(|| {
            black_box(retry(1).unwrap_err());
            show_pair(retry(64).unwrap());
        })
    });

    let square = Grid::new(3, 3).unwrap();
    let exits = [Point::new(1, 0), Point::new(0, 1)];
    let unused = [Point::new(2, 0)];
    for (case, map, end, marked, cap, total) in [
        ("ferry-22", &ferry, port, &gates[..], 22, None),
        ("ferry-23", &ferry, port, &gates, 23, Some(43)),
        ("ferry-24", &ferry, port, &gates, 24, Some(42)),
        ("ferry-26", &ferry, port, &gates, 26, Some(39)),
        ("ties", &square, Point::new(2, 2), &exits, 4, Some(8)),
        ("identical", &grid, goal, &unused, 4, Some(8)),
        ("no-pair", &blocked, goal, &doors, 8, None),
        ("stationary", &grid, start, &doors, 0, Some(0)),
    ] {
        let capped = || {
            BackupRoutes::find_capped(
                black_box(map),
                start,
                end,
                black_box(marked),
                black_box(cap as u128),
                64,
            )
            .unwrap()
        };
        // Positive tolls make cycles unnecessary. The baseline enumerates
        // affordable simple walks and permits self-pairs without marked doors.
        let exhaustive = || {
            let mut cards = Vec::new();
            let cap = black_box(cap);
            walks_within(
                black_box(map),
                end,
                cap,
                &mut vec![start],
                &mut |steps, left| {
                    cards.push(((cap - left) as u128, steps.to_vec()));
                    false
                },
            );
            let marked = black_box(marked);
            let mut best: Option<BackupRoutes> = None;
            for (i, (a, first)) in cards.iter().enumerate() {
                for (b, second) in &cards[i..] {
                    if best.as_ref().is_none_or(|p| a + b < p.total)
                        && marked
                            .iter()
                            .all(|p| !first.contains(p) || !second.contains(p))
                    {
                        best = Some(BackupRoutes {
                            routes: [first.clone(), second.clone()],
                            fares: [*a, *b],
                            total: a + b,
                        });
                    }
                }
            }
            best
        };
        // Tied minima need not use the same walks or return them in the same order.
        for (name, solve) in [
            ("find", &capped as &dyn Fn() -> _),
            ("all-pairs", &exhaustive),
        ] {
            let answer = solve();
            assert_eq!(answer.as_ref().map(|p| p.total), total, "{case}/{name}");
            if let Some(pair) = answer {
                assert_eq!(pair.total, pair.fares[0] + pair.fares[1]);
                for (fare, route) in pair.fares.into_iter().zip(&pair.routes) {
                    assert_eq!(checked_fare(map, start, end, route), fare);
                    assert!(fare <= cap as u128);
                }
                for &door in marked {
                    let closed = trial(map, [(door, None)]);
                    assert!(pair.routes.iter().any(|r| closed.path_is_walkable(r)));
                }
            }
            c.bench_function(&format!("backup-routes/capped/{case}/{name}"), |b| {
                b.iter(|| show_pair(solve()))
            });
        }
    }
}

fn crossings(c: &mut Criterion) {
    // DoorAtlas varies only the two gates. EditBand can open a third crossing.
    // Fresh A* includes a grid clone and the requested edits for each query.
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

fn terrain_skeleton(c: &mut Criterion) {
    // The same wall and crossing, with the endpoints either near the opening
    // or a long detour away. Scattered tolls break up the otherwise long runs.
    let mut grid = Grid::new(128, 64).unwrap();
    for y in 0..64 {
        if y != 2 {
            grid.set_cell(Point::new(16, y), Cell::Blocked).unwrap();
        }
    }
    for layout in ["plain", "scattered"] {
        if layout == "scattered" {
            for y in 0..64 {
                for x in 0..128 {
                    if x != 16 && (x + 17 * y) % 53 == 0 {
                        grid.set_traversal_cost(Point::new(x, y), 7).unwrap();
                    }
                }
            }
        }
        for (distance, y) in [("near", 3), ("far", 60)] {
            let name = format!("terrain-skeleton/{layout}/{distance}");
            let [a, b] = [15, 17].map(|x| Point::new(x, y));
            let trips = [(a, b), (b, a)];
            let build = || TerrainSkeleton::new(black_box(&grid));
            let view = build();
            for (start, goal) in trips {
                let expected = search(&grid, start, goal).unwrap();
                assert_eq!(view.query(start, goal).unwrap(), Some(expected));
            }
            prepared(c, &name, build, |view| {
                for &(start, goal) in black_box(&trips) {
                    show(view.query(start, goal).unwrap().as_ref());
                }
            });
            c.bench_function(&format!("{name}/fresh-astar"), |b| {
                b.iter(|| {
                    for &(start, goal) in black_box(&trips) {
                        show(search(black_box(&grid), start, goal).as_ref());
                    }
                })
            });
        }
    }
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
    // The A* baseline scans all open starts even after finding a changed
    // route. A price change alone does not invalidate the issued steps.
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

fn depot(c: &mut Criterion) {
    // The middle crossing costs two extra units, exactly the price of either
    // detour. Seven orders from four origins must cross this column.
    let grid = condor::grid![".........#.", "....3....##", ".........##"].unwrap();
    let goal = Point::new(8, 1);
    let gates = [0, 1, 2].map(|y| Point::new(4, y));
    let orders = BTreeMap::from(
        [(9, 0), (4, 1), (7, 2), (2, 3), (5, 0), (1, 3), (8, 1)]
            .map(|(id, x)| (id, Point::new(x, 1))),
    );
    let field = || CanonicalAStarField::new(black_box(&grid), goal).unwrap();
    let split = || LoadSplit::new(black_box(&grid), goal, black_box(&gates)).unwrap();
    let snapshot = field();
    let planner = split();
    let island = Point::new(10, 0);
    let mut refused = orders.clone();
    refused.insert(6, island);
    assert_eq!(snapshot.query(island), Ok(None));
    assert_eq!(
        planner.dispatch(&refused),
        Err(LoadSplitError::NoRepresentableRoute(6))
    );

    let plan = planner.dispatch(&orders).unwrap();
    assert_eq!(plan.routes.len(), orders.len());
    for ((&id, &start), (assigned, path)) in orders.iter().zip(&plan.routes) {
        let fresh = search(&grid, start, goal).unwrap();
        assert!(fresh.steps().contains(&gates[1]));
        assert_eq!(snapshot.query(start).unwrap().as_ref(), Some(&fresh));
        assert_eq!((*assigned, path.start(), path.goal()), (id, start, goal));
        assert!(grid.path_is_walkable(path.steps()));
        let paid: usize = path.steps()[1..]
            .iter()
            .map(|&p| grid.traversal_cost(p).unwrap())
            .sum();
        assert_eq!(paid, path.cost());
        assert_eq!(paid, fresh.cost());
    }
    // Independent A* routes all use the middle gate. Seven orders across
    // three gates require a peak load of at least three.
    let loads = gates.map(|p| {
        plan.routes
            .iter()
            .filter(|(_, path)| path.steps().contains(&p))
            .count()
    });
    assert_eq!(loads.into_iter().max(), Some(plan.peak));
    assert_eq!(plan.peak, 3);
    assert_eq!(plan.cut.len(), gates.len());
    assert!(gates.iter().all(|p| plan.cut.contains(p)));

    // All cases traverse seven routes. Only dispatch optimizes peak load
    // and returns the cut and order IDs along with the paths.
    c.bench_function("depot/fresh-astar", |b| {
        b.iter(|| {
            for &start in black_box(&orders).values() {
                show(search(&grid, start, goal).as_ref());
            }
        })
    });
    prepared(c, "depot/canonical-astar-field", field, |snapshot| {
        for &start in black_box(&orders).values() {
            show(snapshot.query(start).unwrap().as_ref());
        }
    });
    prepared(c, "depot/load-split", split, |planner| {
        let plan = planner.dispatch(black_box(&orders)).unwrap();
        black_box((plan.peak, &plan.cut));
        for (id, path) in &plan.routes {
            black_box(id);
            show(Some(path));
        }
    });
}

fn repairs(c: &mut Criterion) {
    // The discount changes the first step without changing the fare. The
    // timed sequence closes both exits and restores the initial grid so
    // `reuse` starts each iteration with the same cells and costs.
    let base = condor::grid!["1112", "14#1", "12#1", "#1#1", "#111"].unwrap();
    let p = Point::new;
    let (goal, gate) = (p(1, 0), p(1, 1));
    let (left, bridge, right) = (p(1, 4), p(2, 4), p(3, 4));
    let starts = [bridge, p(0, 2), p(3, 1)];
    let [open, discount, full] = [1, 3, 4].map(NonZeroUsize::new);
    let batches: &[&[_]] = &[
        &[],
        &[(gate, None), (gate, discount)],
        &[(left, None), (right, None)],
        &[(left, open), (right, open), (gate, full)],
    ];
    let build = || RepairableAStarField::new(black_box(&base), goal).unwrap();
    let mut field = build();
    let mut grid = base.clone();
    for (&batch, first) in batches
        .iter()
        .zip([Some(right), Some(left), None, Some(right)])
    {
        field.apply(batch).unwrap();
        edit(&mut grid, batch.iter().copied());
        let rebuilt = CanonicalAStarField::new(&grid, goal).unwrap();
        for start in starts {
            let fresh = search(&grid, start, goal);
            assert_eq!(field.query(start).unwrap(), fresh);
            assert_eq!(rebuilt.query(start).unwrap(), fresh);
            if start == bridge {
                assert_eq!(
                    fresh.map(|path| (path.cost(), path.steps()[1])),
                    first.map(|p| (8, p))
                );
            }
        }
    }

    prepared(c, "repairs/repairable-astar-field", build, |field| {
        for &batch in black_box(batches) {
            field.apply(batch).unwrap();
            for start in starts {
                show(field.query(start).unwrap().as_ref());
            }
        }
    });
    let copy = || black_box(&base).clone();
    prepared(c, "repairs/rebuild", copy, |grid| {
        for &batch in black_box(batches) {
            edit(grid, batch.iter().copied());
            let field = CanonicalAStarField::new(grid, goal).unwrap();
            for start in starts {
                show(field.query(start).unwrap().as_ref());
            }
        }
    });
    prepared(c, "repairs/fresh-astar", copy, |grid| {
        for &batch in black_box(batches) {
            edit(grid, batch.iter().copied());
            for start in starts {
                show(search(grid, start, goal).as_ref());
            }
        }
    });
}

fn door_visits(c: &mut Criterion) {
    // East wins the tie, but the toll in the middle makes A* visit south too.
    let base = condor::grid!["11#", "121"].unwrap();
    let (start, goal) = (Point::new(0, 0), Point::new(2, 1));
    let gates = [Point::new(1, 0), Point::new(0, 1)];
    let open = NonZeroUsize::new(1);
    let high = [usize::MAX - 2, usize::MAX - 3].map(NonZeroUsize::new);
    let requests = [
        ([open, open], 5),
        ([open, open], 0),
        ([None, open], 4),
        ([None, None], 4),
        (high, 3),
        (high, 4),
        ([open, open], 5),
    ];
    let copy = || black_box(&base).clone();
    let build = || DoorVisits::new(copy(), start, goal, &gates).unwrap();
    let trip = SearchRequest::new(start, goal);
    let fresh =
        |grid: &Grid, cap| AStar.search(grid, trip.with_budget(SearchBudget::max_expansions(cap)));
    let capped = |session: &DoorVisits, cap| match session.quote() {
        Some(quote) => quote.result(Some(cap)),
        None => fresh(session.grid(), cap),
    };
    let mut session = build();
    for (state, cap) in requests {
        session.edit(&state).unwrap();
        let grid = trial(&base, gates.into_iter().zip(state));
        let expected = fresh(&grid, cap);
        assert_eq!(capped(&session, cap), expected);
        if state == high {
            assert!(session.quote().is_none());
            if cap == 4 {
                assert_eq!(expected.unwrap().cost(), Some(usize::MAX));
            } else {
                assert!(expected.is_err());
            }
        } else {
            let quote = session.quote().unwrap();
            let unlimited = AStar.search(&grid, trip).unwrap();
            assert_eq!(quote.visits(), unlimited.visited_nodes());
            assert_eq!(quote.cost(), unlimited.cost());
            assert_eq!(quote.exhausted(cap), expected.is_err());
        }
    }

    // Each variant applies the edits and consumes the capped result, including
    // errors. Cached A* borrows hits by (state, cap) and searches on misses.
    let display = |result: &SearchResult| match result {
        Ok(outcome) => {
            black_box(outcome.visited_nodes());
            show(outcome.path());
        }
        Err(error) => {
            black_box(error);
        }
    };
    prepared(c, "door-visits/quote-or-astar", build, |session| {
        for &(state, cap) in black_box(&requests) {
            session.edit(&state).unwrap();
            display(&capped(session, cap));
        }
    });
    prepared(c, "door-visits/fresh-astar", copy, |grid| {
        for &(state, cap) in black_box(&requests) {
            edit(grid, gates.into_iter().zip(state));
            display(&fresh(grid, cap));
        }
    });
    prepared(
        c,
        "door-visits/cached-astar",
        || (copy(), BTreeMap::new()),
        |(grid, cache)| {
            for &(state, cap) in black_box(&requests) {
                edit(grid, gates.into_iter().zip(state));
                display(
                    cache
                        .entry((state, cap))
                        .or_insert_with(|| fresh(grid, cap)),
                );
            }
        },
    );

    // Visit rank is not path position. Selection excludes edits and quote creation.
    let quote = session.quote().unwrap();
    assert_eq!(quote.select(3), Some(gates[1]));
    assert!(
        !quote
            .result(None)
            .unwrap()
            .path()
            .unwrap()
            .steps()
            .contains(&gates[1])
    );
    c.bench_function("door-visits/select-on-quote", |b| {
        b.iter(|| quote.select(black_box(3)))
    });
}

// Exact-price callers only accept walks that spent the entire allowance.
fn walks(
    grid: &Grid,
    goal: Point,
    left: usize,
    steps: &mut Vec<Point>,
    stop: &mut impl FnMut(&[Point]) -> bool,
) -> bool {
    walks_within(grid, goal, left, steps, &mut |route, spare| {
        spare == 0 && stop(route)
    })
}

// The reference enumerates simple walks in LRUD order within the remaining
// fare. A true callback result ends the search, including on a clipped count.
fn walks_within(
    grid: &Grid,
    goal: Point,
    left: usize,
    steps: &mut Vec<Point>,
    stop: &mut impl FnMut(&[Point], usize) -> bool,
) -> bool {
    let at = *steps.last().unwrap();
    if at == goal {
        return stop(steps, left);
    }
    if at.x.abs_diff(goal.x) + at.y.abs_diff(goal.y) > left {
        return false;
    }
    for next in grid.neighbors4(at) {
        let toll = grid.traversal_cost(next).unwrap();
        if toll <= left && !steps.contains(&next) {
            steps.push(next);
            let done = walks_within(grid, goal, left - toll, steps, stop);
            steps.pop();
            if done {
                return true;
            }
        }
    }
    false
}

fn cheapest_walks(c: &mut Criterion) {
    let post = condor::grid!["....", ".#..", "....", "...."].unwrap();
    let bridge = condor::grid!["932", "..."].unwrap();
    let yard = Grid::new(6, 6).unwrap();
    let origin = Point::new(0, 0);
    let gate = Point::new(2, 0);
    // Crossing the bridge or going around costs the same. Reversing the
    // trip replaces the final toll of 2 with 9, preserving both walks.
    for (case, grid, start, goal, price, total, groups) in [
        ("post", &post, origin, Point::new(3, 3), 6, 8, 2),
        ("bridge", &bridge, origin, gate, 5, 2, 2),
        ("return", &bridge, gate, origin, 12, 2, 2),
        ("yard", &yard, origin, Point::new(5, 5), 10, 252, 1),
    ] {
        let request = SearchRequest::new(start, goal);
        let one = || {
            Dijkstra
                .search(black_box(grid), black_box(request))
                .unwrap()
        };
        let count = || {
            ShortestPathCount
                .count(black_box(grid), black_box(request))
                .unwrap()
        };
        let classes = || {
            RouteClasses::build(black_box(grid), goal)
                .unwrap()
                .count(start)
                .unwrap()
                .unwrap()
        };
        let list = |max_paths| {
            AllOptimalPaths { max_paths }
                .enumerate(black_box(grid), black_box(request))
                .unwrap()
        };
        let ranked = |k| {
            YenKShortest { k }
                .k_shortest(black_box(grid), black_box(request))
                .unwrap()
        };

        // Exhaust the tiny map independently at the authored price. Reversing
        // LRUD DFS leaf order gives +y, -y, +x, -x at every backward fork.
        let reverse =
            price - grid.traversal_cost(goal).unwrap() + grid.traversal_cost(start).unwrap();
        let mut expected = Vec::new();
        walks(grid, start, reverse, &mut vec![goal], &mut |steps| {
            expected.push(
                Path::from_steps_with_cost(steps.iter().rev().copied().collect(), price).unwrap(),
            );
            false
        });
        expected.reverse();
        assert_eq!(expected.len(), total);
        let first = one();
        assert!(expected.contains(first.path().unwrap()));
        let summary = count();
        let raw = summary.path().unwrap();
        assert_eq!((raw.cost, raw.paths), (price, total as u64));
        let grouped = classes();
        assert_eq!((grouped.cost, grouped.classes), (price, groups));
        for cap in [1, 2, total, total + 1] {
            let menu = list(cap);
            assert_eq!(menu.path().unwrap(), &expected[..cap.min(total)]);
            assert_eq!(menu.visited_nodes(), summary.visited_nodes());
        }

        // Each iteration starts a new search or index build. At total + 1,
        // only Yen returns a costlier route; its tie order may differ from the list.
        let id = format!("cheapest-walks/{case}");
        c.bench_function(&format!("{id}/dijkstra-one"), |b| {
            b.iter(|| {
                let result = one();
                black_box(result.visited_nodes());
                show(result.path());
            })
        });
        c.bench_function(&format!("{id}/count-walks"), |b| b.iter(count));
        c.bench_function(&format!("{id}/build-count-classes"), |b| b.iter(classes));
        for cap in [1, 2, total + 1] {
            let result = ranked(cap);
            let paths = result.path().unwrap();
            assert_eq!(paths.len(), cap);
            assert_eq!(paths.first(), first.path());
            for (i, path) in paths.iter().enumerate() {
                assert!(!paths[..i].contains(path));
                if i < total {
                    assert!(expected.contains(path));
                } else {
                    assert_eq!(path.cost(), price + 2);
                    assert!(walks(
                        grid,
                        goal,
                        price + 2,
                        &mut vec![start],
                        &mut |steps| steps == path.steps()
                    ));
                }
            }
            for (name, solve) in [("list", &list as &dyn Fn(usize) -> _), ("yen", &ranked)] {
                c.bench_function(&format!("{id}/{name}-{cap}"), |b| {
                    b.iter(|| {
                        let result = solve(black_box(cap));
                        black_box(result.visited_nodes());
                        for path in result.path().unwrap() {
                            show(Some(path));
                        }
                    })
                });
            }
        }
    }
}

// On these tiny grids all fares fit in usize. Include a fresh A* for the
// minimum, then stop each independent walk search only on the first excess.
fn walk_fares(grid: &Grid, start: Point, goal: Point, cap: u128) -> Option<FareMenu> {
    let cheapest = search(grid, start, goal)?.cost();
    let mut steps = vec![start];
    let routes = std::array::from_fn(|extra| {
        let mut count = 0;
        let clipped = walks(grid, goal, cheapest + extra, &mut steps, &mut |_| {
            count += 1;
            count > cap
        });
        if clipped {
            FareCount::AboveCap
        } else {
            FareCount::Exact(count)
        }
    });
    Some(FareMenu {
        cheapest: cheapest as u128,
        routes,
    })
}

fn exact_fares(c: &mut Criterion) {
    let limits = FareLimits {
        scratch_bytes: 1 << 20,
        work: 100_000,
    };
    let start = Point::new(0, 0);
    let goal = Point::new(2, 2);
    let before = condor::grid!["112", "212", "231"].unwrap();
    let mut after = before.clone();
    after.set_traversal_cost(Point::new(0, 2), 3).unwrap();

    // The edit changes higher fare counts but not the cheapest count.
    // Work and storage refusals are untimed; no retry is part of the query.
    for grid in [&before, &after] {
        let result = ShortestPathCount
            .count(grid, SearchRequest::new(start, goal))
            .unwrap();
        let best = result.path().unwrap();
        assert_eq!((best.cost, best.paths), (5, 1));
    }
    for (budget, error) in [
        (FareLimits { work: 1, ..limits }, FareError::Work),
        (
            FareLimits {
                scratch_bytes: 0,
                ..limits
            },
            FareError::Storage,
        ),
    ] {
        assert_eq!(FareMenu::count(&after, start, goal, 0, budget), Err(error));
    }
    let exit = Point::new(2, 0);
    let split = condor::grid![".#."].unwrap();
    assert_eq!(walk_fares(&split, start, exit, 0), None);
    assert_eq!(FareMenu::count(&split, start, exit, 0, limits), Ok(None));

    // On the ring RLRR would pay 4 but revisits the start. The only
    // alternative to RR costs exactly 10, the last fare in the window.
    let ring = condor::grid!["...", ".#.", ".5."].unwrap();
    for (case, grid, end, cheapest, counts) in [
        ("before", &before, goal, 5, [1, 3, 1, 1, 1, 2, 1, 0, 0]),
        ("after", &after, goal, 5, [1, 3, 1, 0, 2, 1, 1, 1, 0]),
        ("ring", &ring, exit, 2, [1, 0, 0, 0, 0, 0, 0, 0, 1]),
    ] {
        for cap in [0, 2, 3] {
            let expected = FareMenu {
                cheapest,
                routes: counts.map(|n| {
                    if n > cap {
                        FareCount::AboveCap
                    } else {
                        FareCount::Exact(n)
                    }
                }),
            };
            let menu = || {
                FareMenu::count(black_box(grid), start, end, black_box(cap), limits)
                    .unwrap()
                    .unwrap()
            };
            let enumerate = || walk_fares(black_box(grid), start, end, black_box(cap)).unwrap();
            assert_eq!(menu(), expected);
            assert_eq!(enumerate(), expected);
            let id = format!("exact-fares/{case}/cap-{cap}");
            c.bench_function(&format!("{id}/menu"), |b| b.iter(menu));
            c.bench_function(&format!("{id}/astar-walks"), |b| b.iter(enumerate));
        }
    }
}

fn route_classes(c: &mut Criterion) {
    let warehouse = condor::grid![".........", "...###..3", "........."].unwrap();
    let goal = Point::new(8, 1);
    let carts = [0, 1, 2].map(|x| Point::new(x, 1));
    // For one start adjacent to the goal, `session` builds the all-starts
    // index or enumerates class representatives for that start alone.
    let yard = Grid::new(64, 64).unwrap();
    let nearby = [Point::new(7, 1)];
    for (case, grid, starts, choices) in [
        ("warehouse", &warehouse, carts.as_slice(), 2),
        ("nearby", &yard, nearby.as_slice(), 1),
    ] {
        let build = || RouteClasses::build(black_box(grid), goal).unwrap();
        let list = || {
            black_box(starts)
                .iter()
                .map(|&start| {
                    let price = search(grid, start, goal).unwrap().cost();
                    let mut menu = Vec::new();
                    walks(grid, goal, price, &mut vec![start], &mut |steps| {
                        // A positive cross product turns clockwise in screen coordinates.
                        let swappable = steps.windows(3).any(|turn| {
                            let (a, b, c) = (turn[0], turn[1], turn[2]);
                            let dx = b.x as isize - a.x as isize;
                            let dy = b.y as isize - a.y as isize;
                            let cross = dx * (c.y as isize - b.y as isize)
                                - dy * (c.x as isize - b.x as isize);
                            let other = Point::new(a.x + c.x - b.x, a.y + c.y - b.y);
                            cross > 0 && grid.traversal_cost(other) == grid.traversal_cost(b)
                        });
                        if !swappable {
                            menu.push(steps.to_vec());
                        }
                        false
                    });
                    menu.sort_unstable(); // Point order differs from LRUD.
                    (price, menu)
                })
                .collect::<Vec<_>>()
        };
        let index = build();
        for (&start, (price, menu)) in starts.iter().zip(list()) {
            assert_eq!(menu.len(), choices);
            let count = index.count(start).unwrap().unwrap();
            assert_eq!((count.cost, count.classes), (price, choices as u64));
            for (rank, steps) in menu.iter().enumerate() {
                let path = index.select(start, rank as u64).unwrap().unwrap();
                assert_eq!((path.cost(), path.steps()), (price, steps.as_slice()));
            }
            assert!(index.select(start, count.classes).unwrap().is_none());
        }
        prepared(c, &format!("route-classes/{case}/index"), build, |index| {
            for &start in black_box(starts) {
                let count = black_box(index.count(start).unwrap().unwrap());
                for rank in 0..count.classes {
                    show(index.select(start, rank).unwrap().as_ref());
                }
            }
        });
        prepared(c, &format!("route-classes/{case}/list"), list, |orders| {
            for (price, menu) in orders {
                black_box((*price, menu.len() as u64));
                for steps in menu {
                    draw(*price as u128, steps);
                }
            }
        });
    }
}

fn two_step_detours(c: &mut Criterion) {
    // Each detour changes rows at two distinct columns. `first` caps the
    // list at one route but still checks for a second to detect clipping.
    for (case, width, cap) in [
        ("ferry", 3, None),
        ("canal", 12, None),
        ("first", 12, Some(1)),
    ] {
        let grid = Grid::new(width, 2).unwrap();
        let (start, goal) = (Point::new(0, 0), Point::new(width - 1, 0));
        let build = || {
            TwoStepDetours::build(black_box(&grid), start, goal, cap)
                .unwrap()
                .unwrap()
        };
        let list = || {
            let optimum = search(black_box(&grid), start, goal).unwrap().cost();
            let mut menu = Vec::new();
            let clipped = walks(&grid, goal, optimum + 2, &mut vec![start], &mut |steps| {
                if cap == Some(menu.len() as u64) {
                    return true; // One extra walk proves strict excess.
                }
                menu.push(steps.to_vec());
                false
            });
            (optimum, menu, clipped)
        };
        let index = build();
        let (optimum, menu, clipped) = list();
        let total = (width * (width - 1) / 2) as u64;
        let count = index.count();
        assert_eq!(optimum, width - 1);
        assert_eq!(index.optimum(), optimum);
        assert_eq!(menu.len() as u64, cap.unwrap_or(total).min(total));
        assert_eq!(clipped, total > menu.len() as u64);
        assert_eq!((count.value, count.clipped), (menu.len() as u64, clipped));
        for (rank, steps) in menu.iter().enumerate() {
            let path = index.select(rank as u64).unwrap().unwrap();
            assert_eq!((path.cost(), path.steps()), (optimum + 2, steps.as_slice()));
            assert_eq!(index.rank(steps), DetourRank::At(rank as u64));
        }
        assert!(index.select(count.value).unwrap().is_none());

        // Selection traverses the first and last retained routes (one if
        // clipped). The list borrows its routes and scans for the supplied walk.
        let ranks = if clipped { vec![0] } else { vec![0, total - 1] };
        let played = menu.last().unwrap();
        prepared(
            c,
            &format!("two-step-detours/{case}/index"),
            build,
            |index| {
                black_box((index.optimum(), index.count()));
                for &rank in black_box(&ranks) {
                    show(index.select(rank).unwrap().as_ref());
                }
                black_box(index.rank(black_box(played)));
            },
        );
        prepared(
            c,
            &format!("two-step-detours/{case}/list"),
            list,
            |(best, menu, clipped)| {
                black_box((*best, menu.len() as u64, *clipped));
                for &rank in black_box(&ranks) {
                    draw((*best + 2) as u128, &menu[rank as usize]);
                }
                let steps = black_box(played);
                black_box(menu.iter().position(|p| p == steps).unwrap() as u64);
            },
        );
    }
}
