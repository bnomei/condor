use condor::{Cell, Grid, GridBuildError, GridEditError, Point};

#[test]
fn public_builder_accepts_tuple_coordinates_and_builds_index() {
    let grid = Grid::builder(3, 2)
        .blocked([(1, 0), (1, 1), (0, 1)])
        .open([(0, 1)])
        .costs([((2, 1), 7)])
        .index_reachability()
        .build()
        .expect("builder input is valid");

    assert_eq!(grid.cell(Point::new(1, 0)), Some(Cell::Blocked));
    assert_eq!(grid.traversal_cost(Point::new(2, 1)), Some(7));
    assert!(!grid.is_reachable(Point::new(0, 0), Point::new(2, 0)));
}

#[test]
fn public_setters_report_why_an_edit_failed() {
    let mut grid = Grid::new(2, 2).expect("dimensions are valid");

    assert_eq!(
        grid.set_cell(Point::new(2, 0), Cell::Blocked),
        Err(GridEditError::OutOfBounds {
            point: Point::new(2, 0),
            width: 2,
            height: 2,
        })
    );
    grid.set_cell(Point::new(1, 1), Cell::Blocked)
        .expect("point is in bounds");
    assert_eq!(
        grid.set_traversal_cost(Point::new(1, 1), 4),
        Err(GridEditError::BlockedCell {
            point: Point::new(1, 1),
        })
    );
    assert_eq!(
        grid.set_traversal_cost(Point::new(0, 0), 0),
        Err(GridEditError::ZeroTraversalCost {
            point: Point::new(0, 0),
        })
    );
}

#[test]
fn public_row_parser_and_macro_share_the_same_result() {
    let parsed = Grid::try_from_rows([".#.", ".39"]).expect("rows are valid");
    let expanded = condor::grid![".#.", ".39"].expect("rows are valid");

    assert_eq!(expanded, parsed);
    assert_eq!(parsed.cell(Point::new(1, 0)), Some(Cell::Blocked));
    assert_eq!(parsed.traversal_cost(Point::new(1, 1)), Some(3));
    assert_eq!(parsed.traversal_cost(Point::new(2, 1)), Some(9));
}

#[test]
fn row_parser_reports_precise_shape_and_character_errors() {
    assert_eq!(
        Grid::try_from_rows(Vec::<String>::new()),
        Err(GridBuildError::EmptyRows)
    );
    assert_eq!(Grid::try_from_rows([""]), Err(GridBuildError::ZeroWidthRow));
    assert_eq!(
        Grid::try_from_rows(["..", "."]),
        Err(GridBuildError::RaggedRow {
            row: 1,
            expected_width: 2,
            actual_width: 1,
        })
    );
    assert_eq!(
        Grid::try_from_rows([".x"]),
        Err(GridBuildError::InvalidRowCharacter {
            row: 0,
            column: 1,
            character: 'x',
        })
    );
}
