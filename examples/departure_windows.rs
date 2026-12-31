//! Compare earliest arrivals by spawn tick around a van on a fixed route.

use condor::{DepartureError, DepartureWindows, Grid, MapfAgentPath, Point};

fn main() -> Result<(), DepartureError> {
    let grid = Grid::try_from_rows(["...", ".#.", "..."]).unwrap();
    let start = Point::new(1, 0);
    let goal = Point::new(0, 0);
    let van = MapfAgentPath::new("van", vec![goal, start, Point::new(2, 0)]);
    let windows = DepartureWindows::prepare(&grid, &[van], start, goal, 8)?;

    for range in windows.ranges() {
        println!("{range:?}");
        for t in range.first..=range.last {
            assert_eq!(windows.arrival(t)?, Some(range.floor.max(t + range.moves)));
        }
    }
    for (spawn, expected) in [(0, Some(7)), (1, None), (2, Some(3))] {
        assert_eq!(windows.arrival(spawn)?, expected);
        let Some(path) = windows.path(spawn)? else {
            println!("Spawn {spawn}: impossible, the van occupies the start.");
            continue;
        };
        // Positions include waits from spawn to arrival. Parking through tick 8 is implicit.
        let arrival = spawn + path.len() - 1;
        println!("Spawn {spawn}: arrive at {arrival}, hold through 8.");
        for (tick, point) in (spawn..).zip(path) {
            println!("  {tick}: ({}, {})", point.x, point.y);
        }
    }
    Ok(())
}
