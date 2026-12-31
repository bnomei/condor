//! Find the tickets to pause during corner edits, even when both routes are clear.

use condor::BookingBlock::{Cell, Step};
use condor::{Booking, Grid, Point, RouteEdit, RouteEditLimits};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Market stalls, by row: 0 1 2 / 3 4 5 / 6 7 8.
    let grid = Grid::new(3, 3)?;
    let at = |i: usize| Point::new(i % 3, i / 3);
    let original = [0, 3, 6, 7, 8].map(at); // DDRR
    let replacement = [0, 1, 2, 5, 8].map(at); // RRDD
    let limits = RouteEditLimits {
        ranks: 5,
        edits: 4,
        bookings: 8,
    };
    let pair = RouteEdit::prepare(&grid, &original, &replacement, limits)?;
    let book = |ticket, tick, block| Booking {
        ticket,
        tick,
        block,
    };
    let bookings = [
        book(10, 1, Step(at(3), at(4))),
        book(10, 2, Step(at(4), at(7))),
        book(20, 1, Step(at(1), at(4))),
        book(20, 2, Step(at(4), at(5))),
        book(30, 2, Cell(at(4))),
        book(30, 2, Cell(at(4))),        // Duplicate record, one pause.
        book(40, 1, Step(at(4), at(3))), // Wrong direction.
        book(40, 5, Cell(at(4))),        // Already parked at 8.
    ];
    let plan = pair.clearance(&bookings)?;
    assert!(plan.original.is_empty() && plan.replacement.is_empty());
    assert_eq!(plan.required, [10, 20, 30]);
    assert_eq!(plan.edits, 4);
    println!(
        "Market: DDRR and RRDD are clear. Pause {:?} for {} edits.",
        plan.required, plan.edits
    );

    // Clearance does not pause tickets. Request the script before changing bookings.
    let script = pair.script()?;
    let mut walk = original;
    for t in script {
        let (a, b, c) = (walk[t - 1], walk[t], walk[t + 1]);
        walk[t] = if a.x == b.x {
            Point::new(c.x, a.y)
        } else {
            Point::new(a.x, c.y)
        };
        println!("Edit index {t}: {:?}", walk.map(|p| 3 * p.y + p.x));
    }
    assert_eq!(walk, replacement);
    println!("Restore all three tickets. Leave ticket 40 active throughout.");

    // Each batch stands alone. Both walks occupy the goal after arrival.
    let later = pair.clearance(&[book(50, 5, Cell(at(8)))])?;
    assert_eq!(later.original, [50]);
    assert_eq!(later.replacement, [50]);
    assert_eq!(later.required, [50]);
    println!(
        "With the new goal booking, keep {:?} paused after the edit.",
        later.replacement
    );
    Ok(())
}
