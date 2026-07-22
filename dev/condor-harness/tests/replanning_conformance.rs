use condor_grid::{Grid, GridReplanner, Point, SearchRequest, algorithms::d_star_lite::DStarLite};

#[path = "replanning_conformance/dynamic_replanning.rs"]
mod dynamic_replanning;
#[path = "replanning_conformance/fallback_foundation.rs"]
mod fallback_foundation;
#[path = "replanning_conformance/field_d_star.rs"]
mod field_d_star;
#[path = "replanning_conformance/field_d_star_fallback.rs"]
mod field_d_star_fallback;
#[path = "replanning_conformance/field_d_star_moving_goal.rs"]
mod field_d_star_moving_goal;
#[path = "replanning_conformance/field_d_star_partial_path.rs"]
mod field_d_star_partial_path;
#[path = "replanning_conformance/interpolated_foundation.rs"]
mod interpolated_foundation;
#[path = "replanning_conformance/moving_goal_foundation.rs"]
mod moving_goal_foundation;
#[path = "replanning_conformance/partial_path_foundation.rs"]
mod partial_path_foundation;
#[path = "replanning_conformance/replan_story_pack.rs"]
mod replan_story_pack;

#[test]
fn d_star_lite_initializes_and_replans_an_open_grid() {
    let grid = Grid::new(3, 3).expect("small grid is valid");
    let request = SearchRequest::new(Point::new(0, 0), Point::new(2, 2));
    let mut replanner = DStarLite::new();

    let initial = replanner
        .initialize(&grid, request)
        .expect("open endpoints are valid");
    let replanned = replanner.replan().expect("initialized replanner is valid");

    assert!(initial.is_found());
    assert!(replanned.is_found());
    assert_eq!(replanned.path().map(|path| path.cost()), Some(4));
}
