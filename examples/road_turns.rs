//! The city owns the bus gate. Condor returns the precise connector to drive.
use condor::{RoadDijkstra, RoadError, RoadGraph, RoadRequest, RoadTurn, SearchBudget};

struct Street {
    bus: bool,
}

impl RoadGraph for Street {
    fn lane_count(&self) -> usize {
        3
    }

    fn turns_from(&self, arrival: usize) -> impl Iterator<Item = RoadTurn> {
        // Both turns from lane 0 reach lane 2, but only buses can use gate 43.
        let turns: &[(usize, u64)] = match arrival {
            0 => &[(42, 8), (43, 2)],
            1 => &[(44, 4)],
            _ => &[],
        };
        turns.iter().filter_map(|&(connector, cost)| {
            (self.bus || connector != 43).then_some(RoadTurn {
                connector,
                arrival: 2,
                cost,
            })
        })
    }
}

fn main() -> Result<(), RoadError> {
    for (bus, expected, price) in [(false, 44, 6), (true, 43, 3)] {
        let result = RoadDijkstra.search(
            &Street { bus },
            RoadRequest {
                starts: &[(0, 1), (1, 2)],
                goals: &[2],
                budget: SearchBudget::max_expansions(3),
            },
        )?;
        let path = result
            .path()
            .expect("both vehicles can reach the destination");
        assert_eq!(path.connectors, [expected]);
        assert_eq!(result.cost(), Some(price));
        println!("{}: {path:?}", if bus { "bus" } else { "car" });
    }
    Ok(())
}
