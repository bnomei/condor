//! Plan two routes that share no listed gate, then close `north` (default) or `south`.
//! Pass `ferry` to compare inclusive fare limits applied to each route separately.

use condor::{BackupRoutes, Cell, Point};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let jam = std::env::args().nth(1).unwrap_or_else(|| "north".into());
    if jam == "ferry" {
        let ferry = condor::grid!["1866", "8112", "3591"]?;
        let doors = [4, 5, 6, 7, 8, 10].map(|i| ferry.point_from_index(i));
        let (start, goal) = (Point::new(0, 0), Point::new(3, 2));
        // Six doors need at most 2^6 search nodes. Only Ok(None) rules out
        // an affordable pair; a node-limit error leaves the question open.
        for ceiling in [22, 23, 24, 26] {
            let pair = BackupRoutes::find_capped(&ferry, start, goal, &doors, ceiling, 64)?;
            let Some(pair) = pair else {
                println!("Ferry at {ceiling} per card: no affordable pair");
                continue;
            };
            println!("Ferry at {ceiling} per card: {} total", pair.total);
            for (route, fare) in pair.routes.iter().zip(pair.fares) {
                let cells: Vec<_> = route.iter().map(|&p| ferry.index_of(p).unwrap()).collect();
                println!("  Fare {fare}: {cells:?}");
            }
        }
        return Ok(());
    }

    // The cheapest trip enters both gates and leaves no backup.
    let mut yard = condor::grid!["715", "412"]?;
    let gates = [Point::new(1, 0), Point::new(1, 1)];
    let pair = BackupRoutes::find(&yard, Point::new(0, 0), Point::new(2, 1), &gates)?
        .expect("one route through each gate");
    println!("Print both cards for {} coins", pair.total);
    for (i, route) in pair.routes.iter().enumerate() {
        let cells: Vec<_> = route.iter().map(|p| (p.x, p.y)).collect();
        println!("Card {}: {cells:?}, fare {}", i + 1, pair.fares[i]);
    }

    let closed = match jam.as_str() {
        "north" => gates[0],
        "south" => gates[1],
        _ => return Err("choose north, south or ferry".into()),
    };
    yard.set_cell(closed, Cell::Blocked)?;
    let safe = pair
        .routes
        .iter()
        .position(|route| yard.path_is_walkable(route))
        .expect("a single jam leaves a playable card");
    println!("The {jam} gate jammed. Take card {}", safe + 1);
    Ok(())
}
