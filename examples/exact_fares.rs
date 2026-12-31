//! Count loopless routes at nine exact fares: the minimum and the next eight prices.

use condor::{FareCount, FareLimits, FareMenu, Grid, Point};

fn show_fares(grid: &Grid, label: &str) -> Result<(), condor::FareError> {
    let limits = FareLimits {
        scratch_bytes: 1 << 20,
        work: 100_000,
    };
    let cap = 10;
    let Some(menu) = FareMenu::count(grid, Point::new(0, 0), Point::new(2, 2), cap, limits)? else {
        println!("{label}: no crossing");
        return Ok(());
    };
    println!("{label} (fare: routes)");
    for (extra, count) in menu.routes.into_iter().enumerate() {
        let fare = menu.cheapest + extra as u128;
        match count {
            FareCount::Exact(0) => println!("{fare}: unavailable"),
            FareCount::Exact(n) => println!("{fare}: {n}"),
            FareCount::AboveCap => println!("{fare}: more than {cap}"),
        }
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut grid = condor::grid!["112", "212", "231"]?;
    show_fares(&grid, "Before")?;
    grid.set_traversal_cost(Point::new(0, 2), 3)?;
    show_fares(&grid, "After raising the bottom-left toll")?;
    Ok(())
}
