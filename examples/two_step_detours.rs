//! Select and rank loopless crossings exactly two moves longer than the shortest route.

use condor::{DetourRank, Grid, Point, TwoStepDetours};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let ice = Grid::new(3, 2)?;
    let start = Point::new(0, 0);
    let ferry = Point::new(2, 0);
    let Some(crossings) = TwoStepDetours::build(&ice, start, ferry, None)? else {
        println!("The ferry is unreachable");
        return Ok(());
    };
    println!(
        "{} crossings for turn {}",
        crossings.count().value,
        crossings.optimum() + 2
    );
    // Ranks start at zero and compare moves in left, right, up, down order.
    if let Some(walk) = crossings.select(1)? {
        for (turn, p) in walk.steps().iter().enumerate() {
            println!("Turn {turn}: ({}, {})", p.x, p.y);
        }
    }
    let played = [
        start,
        Point::new(0, 1),
        Point::new(1, 1),
        Point::new(1, 0),
        ferry,
    ];
    match crossings.rank(&played) {
        DetourRank::At(rank) => println!("Aboard! DRUR is rank {rank}"),
        DetourRank::OutsideCap => println!("Valid crossing outside the menu"),
        DetourRank::Invalid => println!("Missed the ferry or reused a floe"),
    }
    Ok(())
}
