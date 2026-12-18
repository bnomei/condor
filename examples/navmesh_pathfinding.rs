//! Exact online routing on a caller-owned navmesh with Polyanya.

use condor::{
    Navmesh, NavmeshCell, NavmeshPathfinder, NavmeshPortal, NavmeshQuery, Point2, Polyanya,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (navmesh, query) = two_cell_navmesh();
    navmesh.validate()?;
    let result = Polyanya.search(&navmesh, query)?;
    println!("navmesh cost: {:?}", result.cost());
    Ok(())
}

fn two_cell_navmesh() -> (Navmesh, NavmeshQuery) {
    let navmesh = Navmesh::new(
        vec![
            NavmeshCell::new(
                "left",
                vec![
                    Point2::new(0.0, 0.0),
                    Point2::new(2.0, 0.0),
                    Point2::new(2.0, 2.0),
                    Point2::new(0.0, 2.0),
                ],
            ),
            NavmeshCell::new(
                "right",
                vec![
                    Point2::new(2.0, 0.0),
                    Point2::new(4.0, 0.0),
                    Point2::new(4.0, 2.0),
                    Point2::new(2.0, 2.0),
                ],
            ),
        ],
        vec![NavmeshPortal {
            left_cell: 0,
            right_cell: 1,
            start: Point2::new(2.0, 0.0),
            end: Point2::new(2.0, 2.0),
        }],
    );
    (
        navmesh,
        NavmeshQuery::new(Point2::new(0.5, 1.0), Point2::new(3.5, 1.0)),
    )
}
