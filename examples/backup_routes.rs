//! Print two courier cards, then choose which gate jams: `north` (default) or `south`.

use condor::{BackupRoutes, Cell, Point};

fn main() -> Result<(), Box<dyn std::error::Error>> {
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

    let jam = std::env::args().nth(1).unwrap_or_else(|| "north".into());
    let closed = match jam.as_str() {
        "north" => gates[0],
        "south" => gates[1],
        _ => return Err("choose north or south".into()),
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
