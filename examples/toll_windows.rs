//! Find the toll range that preserves A* routes to the depot, even as fares change.

use std::num::NonZeroUsize;

use condor::{AStar, Pathfinder, SearchRequest, TollWindows};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut map = condor::grid!["12", "41"]?;
    let [home, ferry, road, depot] = [0, 1, 2, 3].map(|i| map.point_from_index(i));
    let fee = |n| NonZeroUsize::new(n).expect("positive entry toll");
    let windows = TollWindows::new(&map, depot)?;
    let slider = windows.slider(ferry).expect("open ferry");
    assert_eq!(slider.prices(), 1..=4);
    let old = slider.preview(fee(2)).unwrap().query(home)?.unwrap();
    let raised = slider.preview(fee(4)).unwrap();
    let keep = raised.query(home)?.unwrap();
    assert_eq!(keep.steps(), old.steps());
    assert_eq!((old.cost(), keep.cost()), (3, 5));
    assert_eq!(raised.price(ferry)?, Some(1)); // The starting cell is free.
    println!("Keep {:?}, raise the fare from 3 to 5.", keep.steps());

    // Each preview changes one toll relative to the grid used at preparation.
    map.set_traversal_cost(ferry, 4)?;
    let rebuilt = TollWindows::new(&map, depot)?;
    let road_tolls = rebuilt.slider(road).unwrap();
    assert_eq!(road_tolls.prices(), 4..=usize::MAX);
    let start = road_tolls.preview(fee(2)).err().expect("orders change");
    // A rejected toll identifies one affected start, not its replacement route.
    let mut trial = map.clone();
    trial.set_traversal_cost(road, 2)?;
    let order = AStar.search(&trial, SearchRequest::new(start, depot))?;
    let replacement = order.path().unwrap();
    assert_eq!(replacement.steps(), &[home, road, depot]);
    assert_eq!(replacement.cost(), old.cost());
    println!(
        "Reissue {:?} for {}.",
        replacement.steps(),
        replacement.cost()
    );
    Ok(())
}
