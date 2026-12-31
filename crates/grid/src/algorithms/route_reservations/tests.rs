use super::BookingBlock::{Cell, Step};
use super::*;

const ROOM: RouteEditLimits = RouteEditLimits {
    ranks: usize::MAX,
    edits: usize::MAX,
    bookings: usize::MAX,
};

fn route(start: Point, word: &str) -> Vec<Point> {
    let mut p = start;
    let mut path = vec![p];
    for dir in word.bytes() {
        match dir {
            b'R' => p.x += 1,
            b'L' => p.x -= 1,
            b'D' => p.y += 1,
            b'U' => p.y -= 1,
            _ => panic!("invalid move"),
        }
        path.push(p);
    }
    path
}

fn book(ticket: usize, tick: usize, block: BookingBlock) -> Booking {
    Booking {
        ticket,
        tick,
        block,
    }
}

// Verify swaps from adjacency and tolls without using the solver's prefix counts.
fn alternate(grid: &Grid, path: &[Point], rank: usize) -> Option<Point> {
    if rank == 0 || rank >= path.len() - 1 {
        return None;
    }
    grid.neighbors4(path[rank - 1]).into_iter().find(|&p| {
        !path.contains(&p)
            && grid.neighbors4(path[rank + 1]).contains(&p)
            && grid.traversal_cost(p) == grid.traversal_cost(path[rank])
    })
}

#[test]
fn market_delivery() {
    let g = Grid::new(3, 3).unwrap();
    let at = |i| g.point_from_index(i);
    let p = route(at(0), "DDRR");
    let q = route(at(0), "RRDD");
    let pair = RouteEdit::prepare(&g, &p, &q, ROOM).unwrap();
    let tickets = [
        book(30, 2, Cell(at(4))),
        book(10, 1, Step(at(3), at(4))),
        book(10, 2, Step(at(4), at(7))),
        book(20, 1, Step(at(1), at(4))),
        book(20, 2, Step(at(4), at(5))),
        book(30, 2, Cell(at(4))),
        book(40, 1, Step(at(4), at(3))), // same physical edge, opposite orientation
        book(40, 5, Cell(at(4))),
    ];
    let result = pair.clearance(&tickets).unwrap();
    assert_eq!(
        result,
        Clearance {
            required: vec![10, 20, 30],
            edits: 4,
            ..Clearance::default()
        }
    );
    let script = pair.script().unwrap();
    // Either middle order is shortest, but playback visits the right flank first.
    assert_eq!(script, [2, 3, 1, 2]);
    let mut path = p.clone();
    let mut touched = Vec::new();
    for t in std::iter::once(0).chain(script) {
        if t != 0 {
            path[t] = alternate(&g, &path, t).unwrap();
        }
        touched.extend(tickets.iter().filter(|b| b.hits(&path)).map(|b| b.ticket));
    }
    assert_eq!(path, q);
    touched.sort_unstable();
    touched.dedup();
    assert_eq!(touched, result.required);
}

#[test]
fn separate_endpoints_swaps_and_parking() {
    let g = Grid::new(3, 3).unwrap();
    let at = |i| g.point_from_index(i);
    let p = route(at(0), "DDRR");
    let q = route(at(0), "RRDD");
    let pair = RouteEdit::prepare(&g, &p, &q, ROOM).unwrap();
    let tickets = [
        book(5, 0, Cell(at(0))),
        book(2, 2, Cell(at(6))),
        book(8, 2, Cell(at(2))),
        book(7, 1, Step(at(3), at(4))), // another actor goes 4 -> 3
        book(1, 1, Step(at(4), at(3))),
        book(2, 2, Step(at(4), at(5))),
        book(8, 2, Step(at(4), at(7))),
        book(9, usize::MAX, Cell(at(8))),
        book(6, 4, Cell(at(8))),
        book(9, usize::MAX, Cell(at(8))),
        book(1, usize::MAX, Step(at(8), at(7))),
        book(usize::MAX, 3, Step(at(5), at(8))),
    ];
    let answer = pair.clearance(&tickets).unwrap();
    assert_eq!(answer.original, [2, 5, 6, 9]);
    assert_eq!(answer.replacement, [5, 6, 8, 9, usize::MAX]);
    assert_eq!(answer.required, [2, 5, 6, 7, 8, 9, usize::MAX]);
    let park = RouteEdit::prepare(&g, &q[4..], &q[4..], ROOM).unwrap();
    let answer = park.clearance(&tickets).unwrap();
    assert_eq!(answer.required, [6, 9]);
    assert_eq!(answer.original, answer.required);
    assert_eq!(answer.original, answer.replacement);
    assert_eq!(answer.edits, 0);
    assert!(park.script().unwrap().is_empty());
}

#[test]
fn signed_tracks_and_different_classes() {
    let o = Point::new(0, 0);
    let g = Grid::new(3, 5).unwrap();
    // Both walks use column zero at tick three, but an intermediate walk
    // must use column one at that tick.
    let p = route(o, "RDLDDD");
    let q = route(o, "DDDRDL");
    // Keep the down-step between R and L, including when the right flank
    // takes priority across that separator on the return trip.
    for (a, b, ranks) in [(&p, &q, [3, 4, 5, 1, 2, 3]), (&q, &p, [3, 5, 2, 4, 1, 3])] {
        let pair = RouteEdit::prepare(&g, a, b, ROOM).unwrap();
        assert_eq!(pair.script().unwrap(), ranks);
        let c = Point::new(1, 2);
        let out = pair
            .clearance(&[
                book(7, 3, Cell(c)),
                book(3, 3, Cell(Point::new(0, 2))),
                book(4, 3, Step(c, Point::new(0, 2))),
                book(6, 3, Step(c, Point::new(2, 2))),
            ])
            .unwrap();
        assert_eq!((out.required, out.edits), (vec![4, 7], 6));
    }
    let start = Point::new(1, 0);
    let (a, b) = (route(start, "LDRDRU"), route(start, "LDDRRU"));
    assert_eq!(
        RouteEdit::prepare(&g, &a, &b, ROOM)
            .unwrap()
            .script()
            .unwrap(),
        [3]
    );
    let reject = |grid: &Grid, a: &str, b: &str| {
        assert!(matches!(
            RouteEdit::prepare(grid, &route(o, a), &route(o, b), ROOM),
            Err(RouteEditError::DifferentClass)
        ));
    };
    reject(&g, "RRDDLU", "DDRRUL"); // same signed words, open unit map
    reject(&g, "DRRUL", "DDRUU"); // same endpoints and length, different signed words
    reject(&g, "DDRR", "DR");
    for rows in [
        ["111", "1#1", "111"],
        ["111", "191", "111"],
        ["122", "311", "111"],
    ] {
        reject(&Grid::try_from_rows(rows).unwrap(), "DDRR", "RRDD");
    }
    let g = Grid::builder(2, 2)
        .costs([((1, 0), usize::MAX), ((0, 1), usize::MAX)])
        .build()
        .unwrap();
    // No aggregate toll is needed, even when the sum would overflow.
    let (a, b) = (route(o, "DR"), route(o, "RD"));
    assert_eq!(
        RouteEdit::prepare(&g, &a, &b, ROOM)
            .unwrap()
            .script()
            .unwrap(),
        [1]
    );
}

#[test]
fn errors_are_not_impossibility() {
    let g = Grid::new(3, 3).unwrap();
    let o = Point::new(0, 0);
    let p = route(o, "DDRR");
    let q = route(o, "RRDD");
    let limits = RouteEditLimits {
        ranks: 5,
        edits: 4,
        bookings: 1,
    };
    for less in [
        RouteEditLimits { ranks: 4, ..limits },
        RouteEditLimits { edits: 3, ..limits },
    ] {
        assert!(matches!(
            RouteEdit::prepare(&g, &p, &q, less),
            Err(RouteEditError::Limit)
        ));
    }
    for bad in [
        vec![],
        vec![o, o],
        route(o, "RL"),
        route(o, "RDLU"),
        vec![o, p[2]],
        vec![Point::new(3, 0)],
    ] {
        assert!(matches!(
            RouteEdit::prepare(&g, &p, &bad, ROOM),
            Err(RouteEditError::InvalidRoute)
        ));
    }
    let pair = RouteEdit::prepare(&g, &p, &q, limits).unwrap();
    let good = book(0, 0, Cell(o));
    assert_eq!(pair.clearance(&[good, good]), Err(RouteEditError::Limit));
    for bad in [
        Step(o, o),
        Step(o, p[2]),
        Step(o, Point::new(1 << (usize::BITS - 1), 0)),
        Cell(Point::new(0, 3)),
    ] {
        assert_eq!(
            pair.clearance(&[book(0, 0, bad)]),
            Err(RouteEditError::InvalidBooking)
        );
    }
    assert_eq!(pair.clearance(&[good]).unwrap().required, [0]);
    assert_eq!(pair.clearance(&[]).unwrap().edits, 4);
}

#[test]
fn compact_serpentine_crosses_the_32_bit_distance_boundary() {
    let o = Point::new(0, 0);
    for (turns, shift) in [(65535, 65537), (65536, 65536)] {
        let g = Grid::new(turns + shift + 1, 2).unwrap();
        let run = "R".repeat(shift);
        let snake = &"DRUR".repeat(turns.div_ceil(2))[..2 * turns];
        let p = route(o, &format!("{snake}{run}"));
        let q = route(o, &format!("{run}{snake}"));
        let d = turns as u64 * shift as u64;
        let result = RouteEdit::prepare(&g, &p, &q, ROOM);
        if let Ok(exact) = usize::try_from(d) {
            let pair = result.unwrap();
            assert_eq!(pair.clearance(&[]).unwrap().edits, exact);
            if exact == usize::MAX {
                assert_eq!(pair.script(), Err(RouteEditError::Capacity));
            }
        } else {
            assert!(matches!(result, Err(RouteEditError::DistanceOverflow)));
        }
    }
}
