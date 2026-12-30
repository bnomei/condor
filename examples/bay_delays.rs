//! `starter-wait-required` with interchangeable bays and invented inclusive dates.

use condor::{BayDelays, Grid, Point};

fn main() {
    let grid = Grid::new(3, 2).unwrap();
    let starts = [Point::new(0, 0), Point::new(1, 1)];
    let bays = [Point::new(2, 0), Point::new(1, 0)]; // east, center
    let shift = BayDelays::prepare(&grid, &starts, &bays, 3).unwrap();
    assert_eq!(shift.minimum_moves(), 3);

    // Neither courier can park in the east by tick 1. Buy tick 2 there.
    let rescue = shift.rescue(&[1, 1]).unwrap().unwrap();
    assert_eq!(rescue.delayed, [0]);
    println!(
        "[east, center] due [1, 1]: delay east one tick, {} moves.",
        rescue.moves
    );
    for (name, row) in ["alpha", "bravo"].iter().zip(rescue.plan.agent_paths) {
        println!(
            "{name} ({}), ticks 0..=3: {:?}",
            row.agent_id, row.positions
        );
    }

    // Edit only dates. One extra tick cannot rescue a tick-zero east date.
    assert!(shift.rescue(&[0, 1]).unwrap().is_none());
    assert!(shift.rescue(&[2, 1]).unwrap().unwrap().delayed.is_empty());
    println!("[0, 1]: impossible. [2, 1]: no delays.");
}
