//! Fixture-free direct prepared-grid integration smoke.

use condor_grid::{
    FlowDirection, FlowFieldBuilder, Grid, GridSearchError, Point, PreparedGridSearch,
    PreprocessedGridBuilder, SearchRequest, StaticPreparedGrid,
};

#[test]
fn static_prepared_grid_answers_a_direct_query() {
    let grid = Grid::new(3, 3).expect("small grid is valid");
    let prepared = StaticPreparedGrid::builder()
        .preprocess(&grid)
        .expect("open grid preprocesses");
    let result = prepared
        .search(SearchRequest::new(Point::new(0, 0), Point::new(2, 2)))
        .expect("direct query is valid");

    assert!(result.is_found());
    assert_eq!(result.path().map(|path| path.cost()), Some(4));
}

#[test]
fn flow_field_breaks_ties_from_the_start_not_from_the_goal() {
    let start = Point::new(0, 0);
    let goal = Point::new(2, 1);
    for rows in [["...", "...", "..."], ["...", "...", "..#"]] {
        let grid = Grid::try_from_rows(rows).unwrap();
        let field = FlowFieldBuilder.preprocess(&grid, goal).unwrap();
        assert_eq!(field.direction_at(start), FlowDirection::Right);
        assert_eq!(
            field.sample_path_limited(start, 1),
            Err(GridSearchError::StepLimitReached {
                max_steps: 1,
                reached: Point::new(1, 0),
            })
        );
        let result = field.sample_path_limited(start, 3).unwrap();
        assert_eq!(result.visited_nodes(), 4);
        assert_eq!(
            result.path().unwrap().steps(),
            &[start, Point::new(1, 0), Point::new(2, 0), goal]
        );
    }
}
