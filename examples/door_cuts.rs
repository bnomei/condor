//! Schedule gate repairs without increasing a courier's fare.

use condor::{Cell, Dijkstra, DoorCuts, DoorCutsError, Pathfinder, Point, SearchRequest};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut town = condor::grid!["#...#", "..5..", "#...#"]?;
    let (start, goal) = (Point::new(0, 1), Point::new(4, 1));
    let doors = [(2, 2), (1, 1), (2, 0)].map(Point::from); // south, entrance, north

    // Zero refuses even one pair. It doesn't request a singles-only answer.
    assert_eq!(
        DoorCuts::find(&town, start, goal, &doors, 0),
        Err(DoorCutsError::PairLimit)
    );
    let cuts = DoorCuts::find(&town, start, goal, &doors, 1)?.expect("open trip");
    assert_eq!(cuts.price, 6);
    assert_eq!(cuts.singles, [1]);
    assert_eq!(cuts.pairs, [[0, 2]]);
    println!(
        "Keep {:?} open and stagger the other repairs",
        doors[cuts.singles[0]]
    );

    // Closing both gates leaves a more expensive crossing. Price it separately.
    let [south, north] = cuts.pairs[0];
    town.set_cell(doors[south], Cell::Blocked)?;
    town.set_cell(doors[north], Cell::Blocked)?;
    let detour = Dijkstra.search(&town, SearchRequest::new(start, goal))?;
    assert_eq!(detour.cost(), Some(8));

    // Recompute with just the doors still open. The entrance is now offset 0.
    let revised = DoorCuts::find(&town, start, goal, &[doors[1]], 0)?.unwrap();
    assert_eq!(revised.price, 8);
    assert_eq!(revised.singles, [0]);
    println!(
        "Simultaneous repairs raise the fare from {} to {}",
        cuts.price, revised.price
    );
    Ok(())
}
