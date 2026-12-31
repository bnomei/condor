//! Booking clearance for a pair of five-point walks. `session` prepares a
//! `RouteEdit` or finds a shortest edit chain by BFS, then checks one booking
//! batch. `reuse` times only the clearance query or chain scan. Script playback
//! and the per-ticket necessity checks run outside both timings.

use std::hint::black_box;

use condor::BookingBlock::{Cell, Step};
use condor::{Booking, Clearance, Grid, Point, RouteEdit, RouteEditError, RouteEditLimits};
use criterion::Criterion;

use super::prepared;

type Walk = [Point; 5];

fn swap(grid: &Grid, mut walk: Walk, t: usize) -> Option<Walk> {
    let (a, b, c) = (walk[t - 1], walk[t], walk[t + 1]);
    if a.x == c.x || a.y == c.y {
        return None;
    }
    let corner = Point::new(a.x + c.x - b.x, a.y + c.y - b.y);
    if walk.contains(&corner) || grid.traversal_cost(corner) != grid.traversal_cost(b) {
        return None;
    }
    walk[t] = corner;
    Some(walk)
}

fn hit(walk: &Walk, booking: &Booking) -> bool {
    match booking.block {
        Cell(p) => walk.get(booking.tick).unwrap_or(walk.last().unwrap()) == &p,
        Step(p, q) => walk.windows(2).nth(booking.tick) == Some(&[p, q]),
    }
}

// A BFS state is a complete walk. An active ticket excludes every walk it
// hits, including the original and replacement walks.
fn search(grid: &Grid, start: Walk, goal: Walk, active: &[Booking]) -> Option<Vec<Walk>> {
    let blocked = |walk: &Walk| active.iter().any(|b| hit(walk, b));
    if blocked(&start) {
        return None;
    }
    let mut queue = vec![(start, 0)];
    let mut i = 0;
    while i < queue.len() {
        let walk = queue[i].0;
        if walk == goal {
            let mut chain = vec![goal];
            while i != 0 {
                i = queue[i].1;
                chain.push(queue[i].0);
            }
            chain.reverse();
            return Some(chain);
        }
        for t in 1..walk.len() - 1 {
            if let Some(next) = swap(grid, walk, t)
                && !blocked(&next)
                && !queue.iter().any(|&(seen, _)| seen == next)
            {
                queue.push((next, i));
            }
        }
        i += 1;
    }
    None
}

fn scan(chain: &[Walk], bookings: &[Booking]) -> Clearance {
    let tickets = |walks: &[Walk]| {
        let mut ids: Vec<_> = bookings
            .iter()
            .filter(|b| walks.iter().any(|w| hit(w, b)))
            .map(|b| b.ticket)
            .collect();
        ids.sort_unstable();
        ids.dedup();
        ids
    };
    Clearance {
        edits: chain.len() - 1,
        original: tickets(&chain[..1]),
        replacement: tickets(&chain[chain.len() - 1..]),
        required: tickets(chain),
    }
}

pub(super) fn run(c: &mut Criterion) {
    let at = |i: usize| Point::new(i % 3, i / 3);
    let book = |ticket, tick, block| Booking {
        ticket,
        tick,
        block,
    };
    let down = [0, 3, 6, 7, 8].map(at);
    let right = [0, 1, 2, 5, 8].map(at);
    let limits = RouteEditLimits {
        ranks: 5,
        edits: 4,
        bookings: 8,
    };
    for grid in [
        condor::grid!["...", ".#.", "..."],
        condor::grid!["...", ".2.", "..."],
    ] {
        let grid = grid.unwrap();
        assert!(search(&grid, down, right, &[]).is_none());
        assert!(matches!(
            RouteEdit::prepare(&grid, &down, &right, limits),
            Err(RouteEditError::DifferentClass)
        ));
    }

    let market = [
        book(10, 1, Step(at(3), at(4))),
        book(10, 2, Step(at(4), at(7))),
        book(20, 1, Step(at(1), at(4))),
        book(20, 2, Step(at(4), at(5))),
        book(30, 2, Cell(at(4))),
        book(30, 2, Cell(at(4))),
        book(40, 1, Step(at(4), at(3))),
        book(40, 5, Cell(at(4))),
    ];
    let stalls = [
        book(60, 2, Cell(at(6))),
        book(50, 7, Cell(at(8))),        // parked on both walks
        book(40, 1, Step(at(3), at(4))), // interior only
        book(30, 2, Step(at(4), at(5))),
        book(20, 1, Step(at(4), at(3))), // reversed
        book(10, 2, Cell(at(2))),        // only on a longer script
        book(70, 1, Cell(at(1))),
        book(70, 1, Cell(at(3))),
    ];
    for (case, grid, start, goal, bookings, expected) in [
        (
            "market",
            Grid::new(3, 3).unwrap(),
            down,
            right,
            market,
            Clearance {
                edits: 4,
                original: vec![],
                replacement: vec![],
                required: vec![10, 20, 30],
            },
        ),
        (
            "stalls",
            condor::grid!["123", "234", "345"].unwrap(),
            [0, 1, 4, 5, 8].map(at),
            down,
            stalls,
            Clearance {
                edits: 3,
                original: vec![30, 50, 70],
                replacement: vec![50, 60, 70],
                required: vec![30, 40, 50, 60, 70],
            },
        ),
    ] {
        let build = || {
            RouteEdit::prepare(
                black_box(&grid),
                black_box(&start),
                black_box(&goal),
                limits,
            )
            .unwrap()
        };
        let bfs = || search(black_box(&grid), black_box(start), black_box(goal), &[]).unwrap();
        let pair = build();
        assert_eq!(pair.clearance(&bookings).unwrap(), expected);
        assert_eq!(scan(&bfs(), &bookings), expected);
        // Scanning one chain is sufficient here because no edit sequence
        // can avoid any of its tickets, even with extra swaps.
        for &id in &expected.required {
            let active: Vec<_> = bookings
                .iter()
                .copied()
                .filter(|b| b.ticket == id)
                .collect();
            assert!(search(&grid, start, goal, &active).is_none());
        }
        let mut played = vec![start];
        for t in pair.script().unwrap() {
            played.push(swap(&grid, *played.last().unwrap(), t).unwrap());
        }
        assert_eq!(played.last(), Some(&goal));
        assert_eq!(scan(&played, &bookings), expected);

        prepared(c, &format!("clearance/{case}/index"), build, |pair| {
            black_box(pair.clearance(black_box(&bookings)).unwrap());
        });
        prepared(c, &format!("clearance/{case}/bfs"), bfs, |chain| {
            black_box(scan(chain, black_box(&bookings)));
        });
    }
}
