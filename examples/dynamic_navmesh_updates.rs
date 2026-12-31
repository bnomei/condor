//! Close a portal and rebuild navmesh connectivity without changing the base geometry.

use condor::{
    DynamicNavmeshState, DynamicNavmeshUpdate, DynamicPreparedNavmeshQuery, Navmesh, NavmeshCell,
    NavmeshPortal, NavmeshQuery, Point2, StaticPreparedNavmeshBuilder,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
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
    let mut state = DynamicNavmeshState::new(navmesh)?;
    let result = DynamicPreparedNavmeshQuery::run(
        &mut state,
        [DynamicNavmeshUpdate::set_portal_enabled(
            "left", "right", false,
        )],
        NavmeshQuery::new(Point2::new(0.5, 1.0), Point2::new(3.5, 1.0)),
        &StaticPreparedNavmeshBuilder,
    )?;
    println!(
        "updates={} stale={}",
        result.metadata.applied_update_count,
        state.prepared_stale()
    );
    Ok(())
}
