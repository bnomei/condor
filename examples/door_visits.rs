//! Inspect live A* expansion ranks and apply a visit cap as gate tolls change.

use std::num::NonZeroUsize;

use condor::{AStar, DoorVisits, GridSearchError, Pathfinder, Point, SearchBudget, SearchRequest};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let yard = condor::grid!["11#", "111"]?;
    let p = Point::new;
    let (start, goal) = (p(0, 0), p(2, 1));
    let mut gates = DoorVisits::new(yard, start, goal, &[p(1, 0), p(0, 1)])?;
    let cap = 4;
    let trip = SearchRequest::new(start, goal).with_budget(SearchBudget::max_expansions(cap));
    // Each edit replaces both gates in order: east, south. Zero closes a gate.
    for prices in [[1, 1], [0, 0], [usize::MAX - 1, usize::MAX - 2]] {
        gates.edit(&prices.map(NonZeroUsize::new))?;
        let answer = match gates.quote() {
            Some(quote) => {
                println!(
                    "Uncapped: {} visits, fourth {:?}, price {:?}",
                    quote.visits(),
                    quote.select(4),
                    quote.cost()
                );
                quote.result(Some(cap))
            }
            None => {
                // High tolls can prevent a quote without ruling out a route.
                println!("No quote. Running A* on the edited yard.");
                AStar.search(gates.grid(), trip)
            }
        };
        match answer {
            Ok(outcome) => match outcome.path() {
                Some(path) => println!("Dispatch via {:?}", path.steps()),
                None => println!("No route"),
            },
            Err(GridSearchError::BudgetExhausted(reason)) => println!("Wait: {reason}"),
            Err(error) => return Err(error.into()),
        }
    }
    Ok(())
}
