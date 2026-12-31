//! Snapshot isolation, edit batches, tie order and cost limits for prepared grid queries.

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
fn shared_goal_keeps_the_old_tie_after_edits_and_a_move() {
    use condor_grid::{AStar, CanonicalAStarField, Pathfinder};

    let p = Point::new;
    let mut grid = Grid::try_from_rows(["211#.", "1#1##", "112##"]).unwrap();
    let start = p(0, 1);
    let goal = p(2, 1);
    let original = CanonicalAStarField::new(&grid, goal).unwrap();
    let tied = AStar
        .search(&grid, SearchRequest::new(start, goal))
        .unwrap();
    assert_eq!(original.query(start).unwrap().as_ref(), tied.path());
    assert_eq!(original.query(p(4, 0)), Ok(None));
    for point in [p(1, 1), p(5, 0)] {
        assert_eq!(
            original.query(point),
            Err(GridSearchError::InvalidStart { point })
        );
        assert_eq!(
            CanonicalAStarField::new(&grid, point).err(),
            Some(GridSearchError::InvalidGoal { point })
        );
    }

    grid.set_cell(p(1, 2), Cell::Blocked).unwrap();
    let changed = CanonicalAStarField::new(&grid, goal).unwrap();
    let detour = changed.query(start).unwrap().unwrap();
    assert_eq!(detour.cost(), 5);
    assert_ne!(Some(&detour), tied.path());
    let moved = CanonicalAStarField::new(&grid, p(1, 0)).unwrap();
    drop(grid);
    assert_eq!(
        moved.query(start).unwrap().unwrap().steps(),
        &[start, p(0, 0), p(1, 0)]
    );
    assert_eq!(original.query(start).unwrap().as_ref(), tied.path());
}

#[test]
fn repair_accepts_a_closed_goal_and_applies_only_complete_batches() {
    use condor_grid::{GridEditError, RepairableAStarField};
    use std::num::NonZeroUsize;

    let [far, start, goal, outside] = [0, 1, 2, 3].map(|x| Point::new(x, 0));
    let mut grid = Grid::try_from_rows(["..#"]).unwrap();
    let mut field = RepairableAStarField::new(&grid, goal).unwrap();
    grid.set_cell(goal, Cell::Open).unwrap();
    assert_eq!(
        field.query(goal),
        Err(GridSearchError::InvalidStart { point: goal })
    );
    assert_eq!(
        field.query(start),
        Err(GridSearchError::InvalidGoal { point: goal })
    );

    field
        .apply(&[(goal, None), (goal, Some(NonZeroUsize::MAX))])
        .unwrap();
    assert!(matches!(
        field.apply(&[(start, None), (goal, None), (outside, None)]),
        Err(GridEditError::OutOfBounds { point, .. }) if point == outside
    ));
    assert_eq!(field.query(far), Ok(None));
    assert_eq!(field.query(start).unwrap().unwrap().cost(), usize::MAX);
    assert_eq!(field.query(goal).unwrap().unwrap().cost(), 0);
}

#[test]
fn eight_doors_keep_registration_order_and_reject_partial_edits() {
    use condor_grid::{DoorVisits, DoorVisitsError};
    use std::num::NonZeroUsize;

    let p = |x| Point::new(x, 0);
    let grid = Grid::new(10, 1).unwrap();
    let doors = [4, 3, 8, 7, 6, 5, 2, 1].map(p);
    for invalid in [&[][..], &[p(1); 9]] {
        assert_eq!(
            DoorVisits::new(grid.clone(), p(0), p(9), invalid).err(),
            Some(DoorVisitsError::InvalidDoorCount)
        );
    }
    for bad in [p(0), p(9), p(10), p(4)] {
        assert_eq!(
            DoorVisits::new(grid.clone(), p(0), p(9), &[p(4), bad]).err(),
            Some(DoorVisitsError::InvalidDoor(bad))
        );
    }
    let mut gates = DoorVisits::new(grid, p(0), p(9), &doors).unwrap();
    let open = NonZeroUsize::new(1);
    gates
        .edit(&[4, 0, 1, 1, 1, 1, 1, 1].map(NonZeroUsize::new))
        .unwrap();
    assert_eq!(gates.edit(&[open; 7]), Err(DoorVisitsError::WrongDoorCount));
    assert_eq!(gates.grid().traversal_cost(p(4)), Some(4));
    let blocked = gates.quote().unwrap();
    assert_eq!((blocked.cost(), blocked.visits()), (None, 3));
    assert_eq!(blocked.select(0), None);
    assert_eq!(blocked.select(3), Some(p(2)));
    assert_eq!(blocked.select(4), None);
    assert!(blocked.exhausted(3));
    assert!(!blocked.result(Some(4)).unwrap().is_found());

    gates.edit(&[open; 8]).unwrap();
    let reopened = gates.quote().unwrap();
    assert_eq!(reopened.select(10), Some(p(9)));
    assert_eq!(reopened.result(Some(10)).unwrap().cost(), Some(9));
}

#[test]
fn shared_goal_accepts_the_last_representable_order_and_retries_the_batch() {
    use condor_grid::{CanonicalAStarField, LoadSplit, LoadSplitError};
    use std::collections::BTreeMap;

    let mut grid = Grid::new(4, 1).unwrap();
    let [far, start, gate, depot] = [0, 1, 2, 3].map(|x| Point::new(x, 0));
    grid.set_traversal_cost(gate, usize::MAX - 1).unwrap();
    let field = CanonicalAStarField::new(&grid, depot).unwrap();
    assert_eq!(field.query(far), Ok(None));
    let exact = field.query(start).unwrap().unwrap();
    assert_eq!(exact.cost(), usize::MAX);

    let planner = LoadSplit::new(&grid, depot, &[depot, start, start]).unwrap();
    let mut orders = BTreeMap::from([(12, far), (3, start), (50, Point::new(4, 0))]);
    assert_eq!(
        planner.dispatch(&orders),
        Err(LoadSplitError::NoRepresentableRoute(12))
    );
    orders.insert(12, start);
    assert_eq!(
        planner.dispatch(&orders),
        Err(LoadSplitError::InvalidStart(50))
    );
    orders.insert(50, depot);
    let plan = planner.dispatch(&orders).unwrap();
    assert_eq!(plan.peak, 2);
    assert_eq!(plan.cut, [start]);
    assert_eq!(
        plan.routes,
        [
            (3, exact.clone()),
            (12, exact),
            (50, field.query(depot).unwrap().unwrap())
        ]
    );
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
