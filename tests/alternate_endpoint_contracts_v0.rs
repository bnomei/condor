use condor::{
    AStar, Cell, ContinuousShortestPathMap, DStarLite, Grid, GridReplanner, GridSearchError,
    InterpolatedSearchError, InterpolatedSearchRequest, InterpolatedTraversalCostModel,
    JumpPointSearch, LifelongPlanningAStar, Point, Point2, Polygon, PolygonScene,
    PolygonSearchError, PolygonSearchRequest, PolygonShortestPathMap,
    PolygonShortestPathMapBuilder, SearchRequest, TopologicalFractureSearch, WorldBounds,
    best_fallback_interpolated_path, best_partial_interpolated_path,
};

#[test]
fn replanner_initialization_rejects_blocked_and_out_of_bounds_endpoints() {
    let mut grid = Grid::new(3, 1).expect("valid grid");
    grid.set_cell(Point::new(1, 0), Cell::Blocked)
        .expect("valid blocked cell");

    for request in invalid_grid_requests() {
        let expected = expected_grid_error(request);
        assert_eq!(
            LifelongPlanningAStar::new().initialize(&grid, request),
            Err(expected)
        );
        assert_eq!(DStarLite::new().initialize(&grid, request), Err(expected));
    }
}

#[test]
fn replanner_finish_rejects_endpoints_blocked_by_updates() {
    let grid = Grid::new(3, 1).expect("valid grid");
    let request = SearchRequest::new(Point::new(0, 0), Point::new(2, 0));

    let mut lpa = LifelongPlanningAStar::new();
    lpa.initialize(&grid, request).expect("valid request");
    lpa.update_cell(request.start, Cell::Blocked);
    assert_eq!(
        lpa.replan(),
        Err(GridSearchError::InvalidStart {
            point: request.start
        })
    );

    let mut d_star = DStarLite::new();
    d_star.initialize(&grid, request).expect("valid request");
    d_star.update_cell(request.goal, Cell::Blocked);
    assert_eq!(
        d_star.replan(),
        Err(GridSearchError::InvalidGoal {
            point: request.goal
        })
    );
}

#[test]
fn uninitialized_replanner_remains_a_legitimate_no_path_outcome() {
    assert!(
        LifelongPlanningAStar::new()
            .replan()
            .expect("uninitialized state is not invalid input")
            .path()
            .is_none()
    );
    assert!(
        DStarLite::new()
            .replan()
            .expect("uninitialized state is not invalid input")
            .path()
            .is_none()
    );
}

#[test]
fn grid_inspection_entrypoints_reject_invalid_endpoints() {
    let mut grid = Grid::new(3, 1).expect("valid grid");
    grid.set_cell(Point::new(1, 0), Cell::Blocked)
        .expect("valid blocked cell");

    for request in invalid_grid_requests() {
        let expected = expected_grid_error(request);
        assert_eq!(AStar.inspect(&grid, request).result, Err(expected));
        assert_eq!(
            JumpPointSearch.inspect(&grid, request).result,
            Err(expected)
        );
    }
}

#[test]
fn interpolated_partial_and_fallback_helpers_reject_invalid_endpoints() {
    let mut grid = Grid::new(3, 1).expect("valid grid");
    grid.set_cell(Point::new(1, 0), Cell::Blocked)
        .expect("valid blocked cell");
    let model = InterpolatedTraversalCostModel::CellLengthWeightedV0;
    let valid_start = Point2::new(0.5, 0.5);
    let valid_goal = Point2::new(2.5, 0.5);

    for (request, expected) in [
        (
            InterpolatedSearchRequest::new(Point2::new(1.5, 0.5), valid_goal),
            InterpolatedSearchError::InvalidStart {
                point: Point2::new(1.5, 0.5),
            },
        ),
        (
            InterpolatedSearchRequest::new(Point2::new(9.5, 0.5), valid_goal),
            InterpolatedSearchError::InvalidStart {
                point: Point2::new(9.5, 0.5),
            },
        ),
        (
            InterpolatedSearchRequest::new(valid_start, Point2::new(1.5, 0.5)),
            InterpolatedSearchError::InvalidGoal {
                point: Point2::new(1.5, 0.5),
            },
        ),
        (
            InterpolatedSearchRequest::new(valid_start, Point2::new(9.5, 0.5)),
            InterpolatedSearchError::InvalidGoal {
                point: Point2::new(9.5, 0.5),
            },
        ),
    ] {
        assert_eq!(
            best_partial_interpolated_path(&grid, request, model),
            Err(expected)
        );
        assert_eq!(
            best_fallback_interpolated_path(&grid, request, model),
            Err(expected)
        );
    }
}

#[test]
fn polygon_map_and_inspection_entrypoints_reject_invalid_endpoints() {
    let scene = polygon_scene();
    let map = ContinuousShortestPathMap
        .preprocess(&scene, Point2::new(1.0, 1.0))
        .expect("valid source");

    for goal in [Point2::new(3.0, 3.0), Point2::new(12.0, 3.0)] {
        assert_eq!(
            map.query(goal),
            Err(PolygonSearchError::InvalidGoal { point: goal })
        );
    }

    let valid_start = Point2::new(1.0, 1.0);
    let valid_goal = Point2::new(8.0, 8.0);
    for (request, expected) in [
        (
            PolygonSearchRequest::new(Point2::new(3.0, 3.0), valid_goal),
            PolygonSearchError::InvalidStart {
                point: Point2::new(3.0, 3.0),
            },
        ),
        (
            PolygonSearchRequest::new(Point2::new(12.0, 3.0), valid_goal),
            PolygonSearchError::InvalidStart {
                point: Point2::new(12.0, 3.0),
            },
        ),
        (
            PolygonSearchRequest::new(valid_start, Point2::new(3.0, 3.0)),
            PolygonSearchError::InvalidGoal {
                point: Point2::new(3.0, 3.0),
            },
        ),
        (
            PolygonSearchRequest::new(valid_start, Point2::new(12.0, 3.0)),
            PolygonSearchError::InvalidGoal {
                point: Point2::new(12.0, 3.0),
            },
        ),
    ] {
        assert_eq!(
            TopologicalFractureSearch.inspect(&scene, request).result,
            Err(expected)
        );
    }
}

fn invalid_grid_requests() -> [SearchRequest; 4] {
    [
        SearchRequest::new(Point::new(1, 0), Point::new(2, 0)),
        SearchRequest::new(Point::new(9, 0), Point::new(2, 0)),
        SearchRequest::new(Point::new(0, 0), Point::new(1, 0)),
        SearchRequest::new(Point::new(0, 0), Point::new(9, 0)),
    ]
}

fn expected_grid_error(request: SearchRequest) -> GridSearchError {
    if request.start == Point::new(1, 0) || request.start == Point::new(9, 0) {
        GridSearchError::InvalidStart {
            point: request.start,
        }
    } else {
        GridSearchError::InvalidGoal {
            point: request.goal,
        }
    }
}

fn polygon_scene() -> PolygonScene {
    PolygonScene {
        world_bounds: WorldBounds::new(Point2::new(0.0, 0.0), Point2::new(10.0, 10.0)),
        obstacles: vec![Polygon::new(vec![
            Point2::new(2.0, 2.0),
            Point2::new(4.0, 2.0),
            Point2::new(4.0, 4.0),
            Point2::new(2.0, 4.0),
        ])],
    }
}
