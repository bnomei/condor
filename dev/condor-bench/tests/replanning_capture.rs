//! D* Lite initialization and repair checks on grid traces. The story capture
//! writes a temporary JSON report comparing each step with a fresh A* search.

use condor_grid::{Grid, GridReplanner, Point, SearchRequest, algorithms::d_star_lite::DStarLite};

#[path = "replanning_capture/replan_story_pack.rs"]
mod replan_story_pack;

#[test]
fn mature_replanner_returns_a_direct_result_and_stats() {
    let grid = Grid::new(3, 3).expect("small grid is valid");
    let mut replanner = DStarLite::new();
    let result = replanner
        .initialize(
            &grid,
            SearchRequest::new(Point::new(0, 0), Point::new(2, 2)),
        )
        .expect("open endpoints are valid");

    assert!(result.is_found());
    assert!(result.stats().visited_nodes > 0);
}
