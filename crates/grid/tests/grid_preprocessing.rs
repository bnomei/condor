//! Fixture-free direct prepared-grid integration smoke.

use condor_grid::{
    Cell, FlowDirection, FlowFieldBuildError, FlowFieldBuilder, Grid, GridSearchError, Point,
    PreparedGridSearch, PreprocessedGridBuilder, SearchRequest, StaticPreparedGrid,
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
fn cuts_use_current_door_offsets_and_only_refuse_excess_pairs() {
    use condor_grid::{DoorCuts, DoorCutsError};

    let mut grid = Grid::try_from_rows(["#..#", "....", "#..#"]).unwrap();
    let [start, left, right, goal] = [0, 1, 2, 3].map(|x| Point::new(x, 1));
    let [upper, lower] = [0, 2].map(|y| Point::new(1, y));
    let doors = [lower, right, upper, left];
    let cuts = DoorCuts::find(&grid, start, goal, &doors, 0)
        .unwrap()
        .unwrap();
    assert_eq!(cuts.singles, [1, 3]);
    assert!(cuts.pairs.is_empty());

    // Open both detours at the start, then close the direct road.
    grid.set_cell(Point::new(0, 0), Cell::Open).unwrap();
    grid.set_cell(Point::new(0, 2), Cell::Open).unwrap();
    grid.set_cell(left, Cell::Blocked).unwrap();
    let doors = &doors[..3];
    assert_eq!(
        DoorCuts::find(&grid, start, goal, doors, 0),
        Err(DoorCutsError::PairLimit)
    );
    let changed = DoorCuts::find(&grid, start, goal, doors, 1)
        .unwrap()
        .unwrap();
    assert_eq!(changed.price, 5);
    assert_eq!(changed.singles, [1]);
    assert_eq!(changed.pairs, [[0, 2]]);
}

#[test]
fn flow_field_reports_the_first_visible_weight_in_row_order() {
    let mut grid = Grid::try_from_rows(["9..3", "2..."]).unwrap();
    grid.set_cell(Point::new(0, 0), Cell::Blocked).unwrap();
    assert_eq!(
        FlowFieldBuilder
            .preprocess(&grid, Point::new(1, 0))
            .unwrap_err(),
        FlowFieldBuildError::NonUniformCost {
            point: Point::new(3, 0),
            cost: 3,
        }
    );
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
