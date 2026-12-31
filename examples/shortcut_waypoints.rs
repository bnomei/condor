//! Shorten an any-angle route by skipping waypoints without moving the remaining stops.

use condor::{AnyAnglePath, Cell, Grid, Point, Point2, shortcut_waypoints};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut grid = Grid::new(3, 3)?;
    let center = Point::new(1, 1);
    // Waypoints are grid vertices, so (3, 3) is a valid corner of this 3×3 grid.
    let route = [(0, 0), (1, 0), (2, 0), (2, 1), (3, 1), (3, 2), (3, 3)]
        .map(|(x, y)| Point2::new(x.into(), y.into()));

    for cell in [Cell::Blocked, Cell::Open, Cell::Blocked] {
        grid.set_cell(center, cell)?;
        let shortcut = shortcut_waypoints(&grid, &route)?;
        let path: &AnyAnglePath = shortcut.path();
        println!(
            "{cell:?}: keep {:?}, walk {:?}, length {:.6}",
            shortcut.kept_indices(),
            path.points(),
            path.cost()
        );
        if cell == Cell::Blocked {
            // Stop 4 saves less on the second leg than it adds to the first.
            let greedy = shortcut_waypoints(&grid, &[route[0], route[4], route[6]])?;
            assert_eq!(shortcut.kept_indices(), [0, 3, 6]);
            assert!(path.cost() < greedy.path().cost());
            println!("Via stop 4 instead: {:.6}", greedy.path().cost());
        } else {
            assert_eq!(shortcut.kept_indices(), [0, 6]);
        }
    }
    Ok(())
}
