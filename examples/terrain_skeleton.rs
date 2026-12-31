//! Reuse a weighted grid view for different starts and goals, matching A* steps and costs.

use condor::{AStar, Pathfinder, Point, SearchRequest, TerrainSkeleton};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut map = condor::grid![
        "................",
        "................",
        "9999999999999999",
        "................",
        "................",
    ]?;
    let p = Point::new;
    let terrain = TerrainSkeleton::new(&map);
    for (start, goal) in [(p(0, 0), p(15, 4)), (p(13, 3), p(2, 1)), (p(1, 0), p(9, 1))] {
        let walk = terrain.query(start, goal)?.unwrap();
        let fresh = AStar.search(&map, SearchRequest::new(start, goal))?;
        assert_eq!(Some(&walk), fresh.path());
        println!("Cost {} via {:?}", walk.cost(), walk.steps());
    }

    // The view borrows the grid. A toll change requires a new view.
    let crossing = p(7, 2);
    map.set_traversal_cost(crossing, 1)?;
    let walk = TerrainSkeleton::new(&map)
        .query(p(0, 0), p(15, 4))?
        .unwrap();
    assert!(walk.steps().contains(&crossing));
    assert_eq!(walk.cost(), 19);
    println!("After the discount: {} via {:?}", walk.cost(), walk.steps());
    Ok(())
}
