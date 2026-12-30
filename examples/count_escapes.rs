//! Does raising the bridge toll force every escape through the tunnel?

use condor::{Point, SearchRequest, ShortestPathCount};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut map = condor::grid!["93.", "..."]?;
    let escape = SearchRequest::new(Point::new(0, 0), Point::new(2, 0));
    for toll in [3, 4] {
        map.set_traversal_cost(Point::new(1, 0), toll)?;
        let result = ShortestPathCount.count(&map, escape)?;
        match result.path() {
            Some(count) => {
                let qualifier = if count.paths == u64::MAX {
                    "at least "
                } else {
                    ""
                };
                println!(
                    "Bridge toll {toll}: {qualifier}{} escape(s) at cost {}",
                    count.paths, count.cost
                );
            }
            None => println!("No escape at a representable price"),
        }
    }
    Ok(())
}
