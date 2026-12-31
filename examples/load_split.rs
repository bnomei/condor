//! Minimize peak traffic across three crossings without raising any parcel's fare.

use std::collections::BTreeMap;

use condor::{CanonicalAStarField, LoadSplit, LoadSplitError, Point};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // The middle crossing costs 3. Going around adds two unit steps instead.
    let town = condor::grid!["...", ".3.", "..."]?;
    let pier = Point::new(0, 1);
    let depot = Point::new(2, 1);
    let crossings = [0, 1, 2].map(|y| Point::new(1, y));
    let mut orders: BTreeMap<_, _> = (41..48).map(|id| (id, pier)).collect();
    let usual = CanonicalAStarField::new(&town, depot)?
        .query(pier)?
        .unwrap();
    println!("Following A* sends all seven via {:?}.", usual.steps());

    let planner = LoadSplit::new(&town, depot, &crossings)?;
    let plan = planner.dispatch(&orders)?;
    for (id, walk) in &plan.routes {
        assert_eq!(walk.cost(), usual.cost());
        println!("Parcel {id}: fare {} via {:?}", walk.cost(), walk.steps());
    }

    // Every walk must cross column 1. A limit of two per crossing fits only six.
    assert_eq!(plan.peak, 3);
    assert!(crossings.iter().all(|tile| plan.cut.contains(tile)));
    let capacity = (plan.peak - 1) * plan.cut.len();
    println!("Best peak: {}. Cut: {:?}.", plan.peak, plan.cut);
    println!(
        "One fewer per crossing would serve only {capacity} of {} orders.",
        orders.len()
    );

    // An invalid start rejects the whole batch, but the planner remains reusable.
    orders.insert(48, Point::new(3, 1));
    assert_eq!(
        planner.dispatch(&orders),
        Err(LoadSplitError::InvalidStart(48))
    );
    orders.insert(48, depot);
    let retry = planner.dispatch(&orders)?;
    assert_eq!(retry.peak, 3);
    assert_eq!(retry.routes.last().unwrap().1.cost(), 0);
    Ok(())
}
