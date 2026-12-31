//! Group cheapest walks by equal-cost corner swaps. This warehouse has one class per aisle.

use condor::{Cell, Point, RouteClasses};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut warehouse = condor::grid![".........", "...###..3", "........."]?;
    let cart = Point::new(0, 1);
    let dock = Point::new(8, 1);
    let menu = RouteClasses::build(&warehouse, dock)?;
    let Some(count) = menu.count(cart)? else {
        println!("No route within the price limit");
        return Ok(());
    };
    // Three departure columns × three return columns × two sides.
    println!(
        "18 cheapest walks, {} choices at cost {}",
        count.classes, count.cost
    );
    for rank in 0..count.classes {
        if let Some(walk) = menu.select(cart, rank)? {
            let moves: String = walk
                .steps()
                .windows(2)
                .map(|step| {
                    let (a, b) = (step[0], step[1]);
                    if b.x < a.x {
                        'L'
                    } else if b.x > a.x {
                        'R'
                    } else if b.y < a.y {
                        'U'
                    } else {
                        'D'
                    }
                })
                .collect();
            println!("Rank {rank}: {moves}");
        }
    }

    // A rank identifies a route only on the map used to build the index.
    warehouse.set_cell(Point::new(4, 2), Cell::Blocked)?;
    let revised = RouteClasses::build(&warehouse, dock)?;
    if let Some(walk) = revised.select(cart, 0)? {
        println!("After closure, rank 0 starts toward {:?}", walk.steps()[1]);
    }
    Ok(())
}
