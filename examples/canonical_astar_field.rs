//! Preserve A* tie-breaking for many starts sharing one goal. Rebuild after edits.

use condor::{AStar, CanonicalAStarField, Pathfinder, Point, SearchRequest};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut town = condor::grid!["211", "1#1", "112"]?;
    let p = Point::new;
    let depot = p(2, 1);
    let west = p(0, 1);
    let field = CanonicalAStarField::new(&town, depot)?;
    for start in [west, p(1, 0), p(0, 2), depot] {
        let walk = field.query(start)?.unwrap();
        let fresh = AStar.search(&town, SearchRequest::new(start, depot))?;
        assert_eq!(Some(&walk), fresh.path());
        println!("Fare {} via {:?}", walk.cost(), walk.steps());
    }

    // Both ways around the wall cost 5. A* breaks this tie to the south.
    let original = field.query(west)?.unwrap();
    assert_eq!(original.steps()[1], p(0, 2));
    town.set_traversal_cost(p(2, 2), 3)?;
    let revised = CanonicalAStarField::new(&town, depot)?
        .query(west)?
        .unwrap();
    assert_eq!(revised.steps()[1], p(0, 0));
    assert_eq!(revised.cost(), 5);
    assert_eq!(field.query(west)?, Some(original)); // Still the original snapshot.
    println!("After the toll change, go north via {:?}", revised.steps());
    Ok(())
}
