//! Departure windows versus a separate time-layered BFS per spawn. Both
//! consume the arrival tick and every path position for feasible spawns.
//! `first` covers one spawn and `session` the whole sequence. Both window
//! timings include traffic validation and preparation; `reuse` repeats the
//! sequence on prepared windows. The BFS assumes valid traffic.

use std::hint::black_box;

use condor::{DepartureWindows, Grid, MapfAgentPath, Point};
use criterion::Criterion;

use super::hops;

struct Trip<'a> {
    grid: &'a Grid,
    fixed: &'a [MapfAgentPath],
    start: Point,
    goal: Point,
    horizon: usize,
}

fn at(track: &MapfAgentPath, tick: usize) -> Point {
    track.positions[tick.min(track.positions.len() - 1)]
}

impl Trip<'_> {
    fn prepare(&self) -> DepartureWindows {
        DepartureWindows::prepare(self.grid, self.fixed, self.start, self.goal, self.horizon)
            .unwrap()
    }

    // Forward BFS from one spawn. Each layer keeps one parent per cell;
    // the same cell at a later tick is a different state, including waits.
    fn timed(&self, spawn: usize) -> Option<Vec<Point>> {
        if self.fixed.iter().any(|a| at(a, spawn) == self.start) {
            return None;
        }
        let mut nodes = vec![(self.start, 0)];
        let mut seen = vec![0; self.grid.cell_count()];
        let mut first = 0;
        for tick in spawn..=self.horizon {
            let end = nodes.len();
            for i in first..end {
                let p = nodes[i].0;
                if p == self.goal {
                    // Arrival commits the agent to stay through the horizon.
                    if self.fixed.iter().any(|a| {
                        a.positions
                            .get(tick..)
                            .is_some_and(|tail| tail.contains(&p))
                    }) {
                        continue;
                    }
                    let mut path = Vec::with_capacity(tick - spawn + 1);
                    let mut j = i;
                    while j != 0 {
                        path.push(nodes[j].0);
                        j = nodes[j].1;
                    }
                    path.push(self.start);
                    path.reverse();
                    return Some(path);
                }
                if tick == self.horizon {
                    continue;
                }
                for q in self.grid.neighbors4(p).into_iter().chain([p]) {
                    let cell = self.grid.index_of(q).unwrap();
                    if seen[cell] == tick + 1
                        || self.fixed.iter().any(|a| {
                            at(a, tick + 1) == q || (at(a, tick) == q && at(a, tick + 1) == p)
                        })
                    {
                        continue;
                    }
                    seen[cell] = tick + 1;
                    nodes.push((q, i));
                }
            }
            first = end;
        }
        None
    }

    fn check(&self) -> Vec<Option<usize>> {
        let book = self.prepare();
        let mut arrivals = vec![None; self.horizon + 1];
        let mut next = 0;
        for range in book.ranges() {
            assert!(next <= range.first && range.first <= range.last && range.last <= self.horizon);
            for (offset, arrival) in arrivals[range.first..=range.last].iter_mut().enumerate() {
                *arrival = Some(range.floor.max(range.first + offset + range.moves));
            }
            next = range.last + 1;
        }
        for (spawn, &arrival) in arrivals.iter().enumerate() {
            assert_eq!(book.arrival(spawn).unwrap(), arrival);
            for answer in [self.timed(spawn), book.path(spawn).unwrap()] {
                assert_eq!(answer.as_ref().map(|p| spawn + p.len() - 1), arrival);
                let Some(path) = answer else { continue };
                assert_eq!(path[0], self.start);
                assert_eq!(path.last(), Some(&self.goal));
                assert!(!path[..path.len() - 1].contains(&self.goal));
                let mut prev = self.start;
                for t in spawn..=self.horizon {
                    let p = path.get(t - spawn).copied().unwrap_or(self.goal);
                    assert!(self.grid.is_walkable(p) && hops(prev, p) <= 1);
                    for a in self.fixed {
                        assert_ne!(p, at(a, t));
                        if t > spawn {
                            assert_ne!((prev, p), (at(a, t), at(a, t - 1)));
                        }
                    }
                    prev = p;
                }
            }
        }
        arrivals
    }
}

fn play(path: Vec<Point>, arrival: usize) {
    black_box(arrival);
    for point in path {
        black_box(point);
    }
}

fn lookup(book: &DepartureWindows, spawn: usize) {
    let arrival = book.arrival(spawn).unwrap().unwrap();
    play(book.path(spawn).unwrap().unwrap(), arrival);
}

fn search(trip: &Trip<'_>, spawn: usize) {
    let path = trip.timed(spawn).unwrap();
    let arrival = spawn + path.len() - 1;
    play(path, arrival);
}

fn compare(c: &mut Criterion, case: &str, trip: &Trip<'_>, spawns: &[usize]) {
    let name = format!("departure-windows/{case}");
    let prepare = || black_box(trip).prepare();
    c.bench_function(&format!("{name}/windows/first"), |b| {
        b.iter(|| lookup(&prepare(), black_box(spawns[0])))
    });
    super::super::prepared(c, &format!("{name}/windows"), prepare, |book| {
        for &spawn in black_box(spawns) {
            lookup(book, spawn);
        }
    });
    for (label, choices) in [("first", &spawns[..1]), ("session", spawns)] {
        c.bench_function(&format!("{name}/timed/{label}"), |b| {
            b.iter(|| {
                for &spawn in black_box(choices) {
                    search(black_box(trip), spawn);
                }
            })
        });
    }
}

pub(super) fn run(c: &mut Criterion) {
    let [left, middle, right] = [0, 1, 2].map(|x| Point::new(x, 0));
    let ring = condor::grid!["...", ".#.", "..."].unwrap();
    let van = Trip {
        grid: &ring,
        fixed: &[MapfAgentPath::new("van", vec![left, middle, right])],
        start: middle,
        goal: left,
        horizon: 8,
    };
    assert_eq!(&van.check()[..3], &[Some(7), None, Some(3)]);
    compare(c, "van", &van, &[0, 2, 7, 2, 0]);

    // Arrival at tick 1 would conflict with the van parking at tick 3.
    let blocked = Trip {
        fixed: &[MapfAgentPath::new("van", vec![right, right, middle, left])],
        ..van
    };
    assert!(blocked.check().iter().all(Option::is_none));

    let grid = condor::grid!["...", "#.#", "#.#"].unwrap();
    let quiet = Trip {
        grid: &grid,
        fixed: &[],
        start: left,
        goal: right,
        horizon: 128,
    };
    let spawns = [0, 1, 64, 3, 125, 126, 64, 0];
    assert_eq!(quiet.check()[0], Some(2));
    compare(c, "quiet", &quiet, &spawns);
    let gate = (0..127)
        .map(|t| Point::new(1, 1 - t % 2))
        .chain([Point::new(1, 2)])
        .collect();
    let fragmented = Trip {
        fixed: &[MapfAgentPath::new("gate", gate)],
        ..quiet
    };
    assert_eq!(&fragmented.check()[..3], &[Some(3), Some(3), Some(5)]);
    compare(c, "fragmented", &fragmented, &spawns);

    // Moving the van preserves arrival times but changes the paths. The edit
    // session builds windows once per traffic snapshot, including the undo.
    let top = Trip {
        fixed: &[MapfAgentPath::new("van", vec![middle])],
        start: Point::new(0, 1),
        goal: Point::new(2, 1),
        ..van
    };
    let bottom = Trip {
        fixed: &[MapfAgentPath::new("van", vec![Point::new(1, 2)])],
        ..top
    };
    assert_eq!(top.check(), bottom.check());
    let frames = [&top, &bottom, &top];
    let choices = [0, 4, 1, 0];
    c.bench_function("departure-windows/edit/windows/session", |b| {
        b.iter(|| {
            for trip in black_box(frames) {
                let book = trip.prepare();
                for spawn in black_box(choices) {
                    lookup(&book, spawn);
                }
            }
        })
    });
    c.bench_function("departure-windows/edit/timed/session", |b| {
        b.iter(|| {
            for trip in black_box(frames) {
                for spawn in black_box(choices) {
                    search(trip, spawn);
                }
            }
        })
    });
}
