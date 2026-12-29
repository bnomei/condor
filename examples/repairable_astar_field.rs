//! Dispatch several patrols to a depot after a gate discount changes a tie.

use std::num::NonZeroUsize;

use condor::{AStar, CanonicalAStarField, Pathfinder, Point, RepairableAStarField, SearchRequest};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut town = condor::grid!["1112", "14#1", "12#1", "#1#1", "#111"]?;
    let p = Point::new;
    let (depot, gate, bridge) = (p(1, 0), p(1, 1), p(2, 4));
    let mut patrols = RepairableAStarField::new(&town, depot)?;
    let before = patrols.query(bridge)?.unwrap();

    // The field owns its snapshot. Send it the changes, in order.
    town.set_traversal_cost(gate, 3)?;
    patrols.apply(&[(gate, None), (gate, NonZeroUsize::new(3))])?;
    let after = patrols.query(bridge)?.unwrap();
    assert_eq!(before.cost(), after.cost());
    assert_eq!(before.steps()[1], p(3, 4));
    assert_eq!(after.steps()[1], p(1, 4));
    println!("Same fare {}, now take the left rail", after.cost());

    // Compare with rebuilding once for all starts and searching once per start.
    let rebuilt = CanonicalAStarField::new(&town, depot)?;
    for start in [bridge, p(0, 2), p(3, 1)] {
        let walk = patrols.query(start)?;
        let fresh = AStar.search(&town, SearchRequest::new(start, depot))?;
        assert_eq!(walk.as_ref(), fresh.path());
        assert_eq!(walk, rebuilt.query(start)?);
        println!("From {start:?}: {:?}", walk.unwrap().steps());
    }
    Ok(())
}
