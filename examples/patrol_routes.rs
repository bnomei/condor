//! Rotate patrols between two cheap streets and a shorter, pricier crossing.

use condor::{Dijkstra, Path, Pathfinder, Point, SearchBudget, SearchRequest, YenKShortest};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut town = condor::grid!["...", ".5.", "..."]?;
    let [start, crossing, goal] = [0, 1, 2].map(|x| Point::new(x, 1));
    let trip = SearchRequest::new(start, goal);
    let request = trip.with_budget(SearchBudget::max_expansions(500));
    let patrol = YenKShortest { k: 3 };
    let ranked = patrol.k_shortest(&town, request)?;
    let routes = ranked.path().expect("both streets are open");
    assert_eq!(routes.first(), Dijkstra.search(&town, trip)?.path());
    assert_eq!(routes.iter().map(Path::cost).collect::<Vec<_>>(), [4, 4, 6]);
    for (rank, route) in routes.iter().enumerate() {
        println!(
            "Patrol {}: {} coins via {:?}",
            rank + 1,
            route.cost(),
            route.steps()
        );
    }

    // The old routes still describe yesterday's prices. Rank again after an edit.
    town.set_traversal_cost(crossing, 1)?;
    let today = patrol.k_shortest(&town, request)?;
    let first = &today.path().unwrap()[0];
    assert_eq!(first.steps(), [start, crossing, goal]);
    println!("Today the crossing wins at {} coins", first.cost());
    Ok(())
}
