//! Choose the fewest bends within a fare budget, breaking ties by lower cost.
//! Pass the budget in coins as the first argument (default 7).

use condor::{Point, TurnBudget};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let wallet = std::env::args()
        .nth(1)
        .map_or(Ok(7), |s| s.parse::<usize>())?;
    let market = condor::grid!["1161", "2112"]?;
    let menu = TurnBudget::build(&market, Point::new(0, 0), Point::new(3, 0), 64)?;
    println!(
        "Cart fares (coins, bends): {:?}",
        menu.breakpoints().collect::<Vec<_>>()
    );
    let Some(path) = menu.route(wallet)? else {
        println!("Wallet {wallet}: wait at the dock");
        return Ok(());
    };
    let moves: String = path
        .steps()
        .windows(2)
        .map(|pair| {
            let (a, b) = (pair[0], pair[1]);
            if b.x > a.x {
                'R'
            } else if b.x < a.x {
                'L'
            } else if b.y > a.y {
                'D'
            } else {
                'U'
            }
        })
        .collect();
    let bends = moves.as_bytes().windows(2).filter(|w| w[0] != w[1]).count();
    println!(
        "Wallet {wallet}: drive {moves}, pay {}, {bends} bends",
        path.cost()
    );
    Ok(())
}
