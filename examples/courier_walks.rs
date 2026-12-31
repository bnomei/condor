//! Preview up to two cheapest walks and check whether more tie at that cost.

use condor::{AllOptimalPaths, Point, SearchRequest, ShortestPathCount};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let town = condor::grid!["...", ".#.", "...", "..2"]?;
    let trip = SearchRequest::new(Point::new(0, 0), Point::new(2, 3));
    let preview = AllOptimalPaths { max_paths: 2 };
    let result = preview.enumerate(&town, trip)?;
    let Some(walks) = result.path() else {
        println!("No affordable delivery");
        return Ok(());
    };
    for walk in walks {
        print!("Cost {}:", walk.cost());
        for point in walk.steps() {
            print!(" ({},{})", point.x, point.y);
        }
        println!();
    }
    if walks.len() == preview.max_paths {
        let total = ShortestPathCount.count(&town, trip)?;
        if total
            .path()
            .is_some_and(|count| count.paths > walks.len() as u64)
        {
            println!("More walks available at the same price");
        }
    }
    Ok(())
}
